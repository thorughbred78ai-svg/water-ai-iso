//! Taiwan wastewater mass-balance MIT model `tw-wastewater-mass-balance-mit` v0.1.0.
//!
//! Original implementation (HHHuang, MIT). Concepts referenced from public
//! literature only: IWA ASM/BSM1/BSM2 benchmark layouts and EQI/OCI index
//! ideas, textbook yield/oxygen stoichiometry. No third-party code, data,
//! parameters files or plant records are copied or bundled.
//!
//! Purpose: plant-wide mass balance per treatment unit (influent -> primary
//! clarifier -> biological reactor -> secondary clarifier -> disinfection,
//! plus the sludge line) so operators can see where BOD/COD/SS/TN/NH3-N/TP
//! mass goes (effluent / sludge / transformed), check effluent against
//! user-supplied limits, and estimate aeration energy and carbon so
//! operating points (DO, SRT, anoxic fraction) can be tuned for energy and
//! carbon saving without breaking water-quality targets.
//!
//! Honest limits: steady-state simplified kinetics with disclosed synthetic
//! default coefficients; not ASM1/ASM2d dynamic simulation, not a design
//! calculation, not a discharge-permit judgment. Missing critical inputs
//! return `cannot_judge`; that never means compliant or safe. Real-plant
//! accuracy is `cannot_judge` until calibrated with that plant's records.

use axum::{http::StatusCode, response::{IntoResponse, Json, Response}};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const MODEL_ID: &str = "tw-wastewater-mass-balance-mit";
pub const MODEL_VERSION: &str = "0.1.0";
const POLLUTANTS: [&str; 6] = ["bod", "cod", "ss", "tn", "nh3n", "tp"];

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Limits {
    pub bod: Option<f64>,
    pub cod: Option<f64>,
    pub ss: Option<f64>,
    pub tn: Option<f64>,
    pub nh3n: Option<f64>,
    pub tp: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct SimInput {
    /// Influent flow, m3/d (required).
    pub flow_m3d: Option<f64>,
    /// Influent concentrations, mg/L (bod/cod/ss required; tn/nh3n/tp optional
    /// but then those balances are cannot_judge).
    pub bod_mg_l: Option<f64>,
    pub cod_mg_l: Option<f64>,
    pub ss_mg_l: Option<f64>,
    pub tn_mg_l: Option<f64>,
    pub nh3n_mg_l: Option<f64>,
    pub tp_mg_l: Option<f64>,
    pub temperature_c: Option<f64>,       // default 25 (Taiwan warm wastewater, assumption)
    pub do_mg_l: Option<f64>,             // aerobic DO setpoint, default 2.0
    pub srt_days: Option<f64>,            // solids retention time, default 10
    pub anoxic_fraction: Option<f64>,     // anoxic share of biological volume, default 0.3
    pub ras_ratio: Option<f64>,           // return activated sludge ratio, default 0.75
    pub internal_recycle_ratio: Option<f64>, // nitrate internal recycle, default 2.0
    pub mlss_mg_l: Option<f64>,           // mixed liquor SS, default 3000
    pub primary_clarifier: Option<bool>,  // default true
    pub chemical_p_removal: Option<f64>,  // extra TP removal fraction 0..0.95, default 0
    /// Field aeration efficiency, kg O2 transferred per kWh. Default 1.2 is a
    /// disclosed synthetic assumption; use plant blower/diffuser data if known.
    pub aeration_kg_o2_per_kwh: Option<f64>,
    /// Grid emission factor kg CO2e/kWh, user-supplied. Default 0.5 is a
    /// synthetic example value only, NOT an official Taiwan factor.
    pub grid_kg_co2e_per_kwh: Option<f64>,
    pub cake_solids_pct: Option<f64>,     // dewatered cake solids %, default 20
    pub limits_mg_l: Option<Limits>,      // user/permit limits; absent = cannot_judge
}

#[derive(Debug, Clone, Serialize)]
pub struct UnitBalance {
    pub unit: String,
    pub unit_zh: String,
    /// kg/d per pollutant
    pub in_kg_d: Value,
    pub out_liquid_kg_d: Value,
    pub to_sludge_kg_d: Value,
    pub transformed_kg_d: Value,
    pub closure_residual_kg_d: Value,
}

fn load_kg_d(flow_m3d: f64, mg_l: f64) -> f64 {
    flow_m3d * mg_l / 1000.0
}
fn conc_mg_l(flow_m3d: f64, kg_d: f64) -> f64 {
    if flow_m3d > 0.0 { kg_d * 1000.0 / flow_m3d } else { 0.0 }
}
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
}
fn round(v: f64, p: i32) -> f64 {
    let m = 10f64.powi(p);
    (v * m).round() / m
}

struct Params {
    flow: f64,
    conc: [Option<f64>; 6],
    temp: f64,
    do_: f64,
    srt: f64,
    anoxic: f64,
    ras: f64,
    ir: f64,
    mlss: f64,
    primary: bool,
    chem_p: f64,
    aer_eff: f64,
    grid_ef: f64,
    cake_pct: f64,
}

fn params(input: &SimInput) -> Result<Params, Vec<String>> {
    let mut missing = Vec::new();
    if input.flow_m3d.is_none() { missing.push("flow_m3d".into()); }
    if input.bod_mg_l.is_none() { missing.push("bod_mg_l".into()); }
    if input.cod_mg_l.is_none() { missing.push("cod_mg_l".into()); }
    if input.ss_mg_l.is_none() { missing.push("ss_mg_l".into()); }
    if !missing.is_empty() {
        return Err(missing);
    }
    let flow = input.flow_m3d.unwrap();
    if !(flow > 0.0) || flow > 5_000_000.0 {
        return Err(vec!["flow_m3d out of range (0, 5e6]".into()]);
    }
    for (name, v) in [
        ("bod_mg_l", input.bod_mg_l), ("cod_mg_l", input.cod_mg_l),
        ("ss_mg_l", input.ss_mg_l), ("tn_mg_l", input.tn_mg_l),
        ("nh3n_mg_l", input.nh3n_mg_l), ("tp_mg_l", input.tp_mg_l),
    ] {
        if let Some(x) = v {
            if !(0.0..=100_000.0).contains(&x) {
                return Err(vec![format!("{name} out of range")]);
            }
        }
    }
    Ok(Params {
        flow,
        conc: [input.bod_mg_l, input.cod_mg_l, input.ss_mg_l,
               input.tn_mg_l, input.nh3n_mg_l, input.tp_mg_l],
        temp: clamp(input.temperature_c.unwrap_or(25.0), 0.0, 45.0),
        do_: clamp(input.do_mg_l.unwrap_or(2.0), 0.0, 10.0),
        srt: clamp(input.srt_days.unwrap_or(10.0), 0.5, 60.0),
        anoxic: clamp(input.anoxic_fraction.unwrap_or(0.3), 0.0, 0.9),
        ras: clamp(input.ras_ratio.unwrap_or(0.75), 0.0, 3.0),
        ir: clamp(input.internal_recycle_ratio.unwrap_or(2.0), 0.0, 6.0),
        mlss: clamp(input.mlss_mg_l.unwrap_or(3000.0), 100.0, 15000.0),
        primary: input.primary_clarifier.unwrap_or(true),
        chem_p: clamp(input.chemical_p_removal.unwrap_or(0.0), 0.0, 0.95),
        aer_eff: clamp(input.aeration_kg_o2_per_kwh.unwrap_or(1.2), 0.1, 10.0),
        grid_ef: clamp(input.grid_kg_co2e_per_kwh.unwrap_or(0.5), 0.0, 5.0),
        cake_pct: clamp(input.cake_solids_pct.unwrap_or(20.0), 1.0, 90.0),
    })
}

/// Core simulation. Returns JSON value; Err(missing) for cannot_judge inputs.
pub fn simulate(input: &SimInput) -> Result<Value, Vec<String>> {
    let p = params(input)?;
    let q = p.flow;
    // Influent loads; absent pollutants stay None (cannot_judge downstream).
    let mut cur: [Option<f64>; 6] = p.conc.map(|c| c.map(|x| load_kg_d(q, x)));
    let influent = cur;
    let mut units: Vec<UnitBalance> = Vec::new();
    let mut sludge_ds_kg_d = 0.0; // dry solids to sludge line

    let snapshot = |unit: &str, zh: &str, before: [Option<f64>; 6],
                    after: [Option<f64>; 6], sludge: [f64; 6], transf: [f64; 6]| {
        let mut i = serde_json::Map::new();
        let mut o = serde_json::Map::new();
        let mut s = serde_json::Map::new();
        let mut t = serde_json::Map::new();
        let mut r = serde_json::Map::new();
        for (k, name) in POLLUTANTS.iter().enumerate() {
            match before[k] {
                Some(b) => {
                    let a = after[k].unwrap_or(0.0);
                    i.insert(name.to_string(), json!(round(b, 2)));
                    o.insert(name.to_string(), json!(round(a, 2)));
                    s.insert(name.to_string(), json!(round(sludge[k], 2)));
                    t.insert(name.to_string(), json!(round(transf[k], 2)));
                    r.insert(name.to_string(), json!(round(b - a - sludge[k] - transf[k], 4)));
                }
                None => {
                    i.insert(name.to_string(), json!("cannot_judge"));
                    o.insert(name.to_string(), json!("cannot_judge"));
                    s.insert(name.to_string(), json!("cannot_judge"));
                    t.insert(name.to_string(), json!("cannot_judge"));
                    r.insert(name.to_string(), json!("cannot_judge"));
                }
            }
        }
        UnitBalance {
            unit: unit.into(), unit_zh: zh.into(),
            in_kg_d: Value::Object(i), out_liquid_kg_d: Value::Object(o),
            to_sludge_kg_d: Value::Object(s), transformed_kg_d: Value::Object(t),
            closure_residual_kg_d: Value::Object(r),
        }
    };

    // ---- 1. Primary clarifier: particulate capture to primary sludge ----
    {
        let before = cur;
        let eta = if p.primary {
            [0.30, 0.30, 0.55, 0.08, 0.05, 0.12]
        } else {
            [0.0; 6]
        };
        let mut sludge = [0.0; 6];
        for k in 0..6 {
            if let Some(b) = cur[k] {
                sludge[k] = b * eta[k];
                cur[k] = Some(b - sludge[k]);
            }
        }
        sludge_ds_kg_d += sludge[2]; // captured SS = dry solids
        units.push(snapshot("primary_clarifier", "初沉池", before, cur, sludge, [0.0; 6]));
    }

    // ---- 2. Biological reactor (anoxic + aerobic, steady-state kinetics) ----
    let temp_f = 1.07f64.powf(p.temp - 20.0);
    let do_f = p.do_ / (0.5 + p.do_);
    let bod_in_bio = cur[0].unwrap_or(0.0);
    let eta_bod = clamp(0.97 * (1.0 - (-0.6 * p.srt * temp_f * do_f.max(0.05)).exp()), 0.0, 0.98);
    let eta_cod = clamp(eta_bod * 0.92, 0.0, 0.95);
    // Nitrifier washout: minimum SRT from mu_max=0.5/d, kd=0.05/d (textbook).
    let mu_nit = 0.5 * temp_f * do_f;
    let srt_min_nit = if mu_nit > 0.05 { 1.0 / (mu_nit - 0.05) } else { 999.0 };
    let eta_nh3 = clamp(0.98 / (1.0 + (-(p.srt - 1.5 * srt_min_nit)).exp()), 0.0, 0.99);
    // Denitrification limited by anoxic share and available carbon (BOD/TN).
    let carbon_f = match (p.conc[0], p.conc[3]) {
        (Some(b), Some(t)) if t > 0.0 => clamp((b / t) / 5.0, 0.0, 1.0),
        _ => 0.5,
    };
    // MLE-style denitrification: nitrate returned via RAS + internal
    // recycle is denitrified in the anoxic zone (carbon permitting).
    let recycle_share = (p.ras + p.ir) / (1.0 + p.ras + p.ir);
    let anoxic_f = clamp(p.anoxic / 0.3, 0.0, 1.15);
    let eta_tn = clamp(recycle_share * 0.9 * carbon_f * anoxic_f + 0.03, 0.0, 0.88);
    let eta_tp = clamp(0.55 + p.chem_p * (1.0 - 0.55), 0.0, 0.97);
    // Observed yield (textbook): Y=0.6 kg VSS/kg BOD, kd=0.06/d.
    let y_obs = 0.6 / (1.0 + 0.06 * p.srt);
    let bod_removed_bio = bod_in_bio * eta_bod;
    let biomass_kg_d = y_obs * bod_removed_bio;
    let (o2_kg_d, nh3_oxidized, no3_denitrified);
    {
        let before = cur;
        let eta = [eta_bod, eta_cod, 0.0, eta_tn, eta_nh3, eta_tp];
        let mut sludge = [0.0; 6];
        let mut transf = [0.0; 6];
        for k in 0..6 {
            if k == 2 { continue; } // SS handled by clarifier + biomass growth
            if let Some(b) = cur[k] {
                let removed = b * eta[k];
                // Split removed mass: assimilation/precipitation to sludge vs
                // transformed (CO2 / N2 gas). Disclosed simplified splits.
                let sludge_share = match k {
                    0 | 1 => clamp(y_obs, 0.0, 0.9), // biomass yield share
                    3 => 0.05,                        // N assimilation; rest -> N2
                    4 => 0.02,                        // NH3 -> NO3 stays liquid (see note)
                    5 => 1.0,                         // P -> sludge
                    _ => 0.0,
                };
                sludge[k] = removed * sludge_share;
                transf[k] = removed - sludge[k];
                cur[k] = Some(b - removed);
            }
        }
        // NH3 oxidized becomes NO3-N still counted inside TN liquid load:
        // add it back to TN so TN only drops by denitrification/assimilation.
        nh3_oxidized = before[4].map(|b| b * eta_nh3).unwrap_or(0.0);
        no3_denitrified = before[3].map(|b| b * eta_tn * 0.95).unwrap_or(0.0);
        if let (Some(tn_before), Some(_)) = (before[3], before[4]) {
            let tn_removed = tn_before * eta_tn;
            cur[3] = Some((tn_before - tn_removed).max(cur[4].unwrap_or(0.0)));
        }
        // Oxygen: carbonaceous 1.1 kg/kg BOD removed + nitrification
        // 4.57 kg/kg NH3-N oxidized - denitrification credit 2.86 kg/kg.
        o2_kg_d = (1.1 * bod_removed_bio + 4.57 * nh3_oxidized
            - 2.86 * no3_denitrified).max(0.0);
        // Biomass growth adds SS mass in the reactor (negative transformed
        // = growth) so the SS balance closes across the clarifier.
        if let Some(ss) = cur[2] {
            cur[2] = Some(ss + biomass_kg_d);
            transf[2] = -biomass_kg_d;
        }
        sludge_ds_kg_d += biomass_kg_d;
        if p.chem_p > 0.0 {
            if let Some(tp) = before[5] {
                sludge_ds_kg_d += tp * eta_tp * 3.0; // chemical sludge approx.
            }
        }
        units.push(snapshot("biological_reactor", "生物處理（缺氧/好氧）",
                            before, cur, sludge, transf));
    }

    // ---- 3. Secondary clarifier: solids capture, RAS/WAS split ----
    let eff_ss_mg_l = clamp(18.0 * (-0.08 * p.srt).exp() * (1.0 + 0.3 * (p.ras - 0.75).abs()), 5.0, 40.0);
    {
        let before = cur;
        let mut sludge = [0.0; 6];
        // Liquid SS out is clarifier performance; captured SS (incl. biomass
        // already counted) returns via RAS, WAS share leaves as sludge DS.
        if let Some(ss_in) = cur[2] {
            let ss_out = load_kg_d(q, eff_ss_mg_l).min(ss_in);
            sludge[2] = (ss_in - ss_out).max(0.0);
            cur[2] = Some(ss_out);
        }
        for k in [0usize, 1, 5] {
            if let Some(b) = cur[k] {
                sludge[k] = b * 0.02; // particulate-associated capture
                cur[k] = Some(b - sludge[k]);
            }
        }
        units.push(snapshot("secondary_clarifier", "二沉池", before, cur, sludge, [0.0; 6]));
    }

    // ---- 4. Disinfection: no BOD/COD/SS/N/P mass removal modelled ----
    units.push(snapshot("disinfection", "消毒", cur, cur, [0.0; 6], [0.0; 6]));

    // ---- Effluent, removal, compliance ----
    let mut eff_conc = serde_json::Map::new();
    let mut removal = serde_json::Map::new();
    let mut compliance = serde_json::Map::new();
    let limits = input.limits_mg_l.clone().unwrap_or_default();
    let limit_arr = [limits.bod, limits.cod, limits.ss, limits.tn, limits.nh3n, limits.tp];
    let mut all_pass: Option<bool> = None;
    for k in 0..6 {
        match (influent[k], cur[k]) {
            (Some(i), Some(o)) => {
                let c = conc_mg_l(q, o);
                eff_conc.insert(POLLUTANTS[k].into(), json!(round(c, 2)));
                removal.insert(POLLUTANTS[k].into(),
                    json!(if i > 0.0 { round((1.0 - o / i) * 100.0, 1) } else { 0.0 }));
                match limit_arr[k] {
                    Some(l) => {
                        let pass = c <= l;
                        all_pass = Some(all_pass.unwrap_or(true) && pass);
                        compliance.insert(POLLUTANTS[k].into(), json!({
                            "limit_mg_l": l, "effluent_mg_l": round(c, 2),
                            "status": if pass { "within_limit" } else { "exceeds_limit" },
                            "margin_pct": round((l - c) / l * 100.0, 1),
                        }));
                    }
                    None => {
                        compliance.insert(POLLUTANTS[k].into(), json!("cannot_judge: no user limit supplied"));
                    }
                }
            }
            _ => {
                eff_conc.insert(POLLUTANTS[k].into(), json!("cannot_judge"));
                removal.insert(POLLUTANTS[k].into(), json!("cannot_judge"));
                compliance.insert(POLLUTANTS[k].into(), json!("cannot_judge: influent not supplied"));
            }
        }
    }

    // ---- Energy & carbon ----
    // Higher DO setpoint reduces transfer driving force (Cs~9.1 mg/L at
    // 20C), so field aeration efficiency falls as DO rises (normalized
    // at DO=2 mg/L). This is why DO control saves energy.
    let do_transfer_f = clamp((9.1 - p.do_) / (9.1 - 2.0), 0.3, 1.3);
    let aeration_kwh_d = o2_kg_d / (p.aer_eff * do_transfer_f);
    // RAS pumping: rho*g*Q_ras*H/eff, H=4 m, eff=0.7 (disclosed assumption).
    let ras_kwh_d = 1000.0 * 9.81 * (q * p.ras) * 4.0 / 0.7 / 3.6e6;
    let total_kwh_d = aeration_kwh_d + ras_kwh_d;
    let co2e_kg_d = total_kwh_d * p.grid_ef;
    let bod_removed_total = influent[0].unwrap_or(0.0) - cur[0].unwrap_or(0.0);
    // EQI-like weighted effluent load (BSM weights concept; exact BSM EQI
    // needs TKN/NOx speciation -> labelled EQI-like, exact value cannot_judge).
    let eqi_like = {
        let g = |k: usize| cur[k].unwrap_or(0.0);
        2.0 * g(2) + 1.0 * g(1) + 2.0 * g(0) + 30.0 * g(3)
            + 10.0 * (g(3) - g(4)).max(0.0)
    };

    // ---- Sludge line ----
    let cake_wet_t_d = sludge_ds_kg_d / (p.cake_pct / 100.0) / 1000.0;
    let was_flow_m3d = if p.mlss > 0.0 {
        biomass_kg_d * 1000.0 / (p.mlss * 0.8)
    } else { 0.0 };

    // ---- Rule-based operating suggestions (advisory only) ----
    let mut suggestions: Vec<Value> = Vec::new();
    if p.do_ > 2.5 {
        suggestions.push(json!({"code":"do_high","zh":"DO 偏高，可試降至 1.5–2.0 mg/L 節省曝氣能耗並觀察 NH3-N","en":"DO is high; trial 1.5-2.0 mg/L to save aeration energy while watching NH3-N"}));
    }
    if p.srt > 15.0 {
        suggestions.push(json!({"code":"srt_long","zh":"SRT 偏長，內源呼吸耗氧增加；確認硝化需求後可評估縮短","en":"Long SRT raises endogenous oxygen demand; review whether nitrification needs it"}));
    }
    if p.srt < 1.5 * srt_min_nit {
        suggestions.push(json!({"code":"nitrification_risk","zh":"SRT 接近硝化菌洗出下限，NH3-N 有超標風險","en":"SRT near nitrifier washout; NH3-N exceedance risk"}));
    }
    if p.anoxic < 0.2 && p.conc[3].is_some() {
        suggestions.push(json!({"code":"anoxic_low","zh":"缺氧比例偏低，脫氮與氧回收（2.86 kg O2/kg NO3-N）不足","en":"Low anoxic share limits denitrification and oxygen credit"}));
    }
    if all_pass == Some(false) {
        suggestions.push(json!({"code":"limit_exceeded","zh":"放流水預估超過使用者限值，先確認限值與進流水質再調參","en":"Predicted effluent exceeds a user limit; verify limits/influent before tuning"}));
    }

    // Sankey-ready links (kg/d) for a mass-balance diagram.
    let mut links: Vec<Value> = Vec::new();
    for u in &units {
        for name in POLLUTANTS {
            if let (Some(i), Some(o), Some(s), Some(t)) = (
                u.in_kg_d.get(name).and_then(|v| v.as_f64()),
                u.out_liquid_kg_d.get(name).and_then(|v| v.as_f64()),
                u.to_sludge_kg_d.get(name).and_then(|v| v.as_f64()),
                u.transformed_kg_d.get(name).and_then(|v| v.as_f64()),
            ) {
                links.push(json!({"unit": u.unit, "pollutant": name,
                    "in_kg_d": i, "out_liquid_kg_d": o,
                    "to_sludge_kg_d": s, "transformed_kg_d": t}));
            }
        }
    }

    Ok(json!({
        "model": MODEL_ID, "version": MODEL_VERSION, "license": "MIT",
        "creator": "HHHuang", "evidence": "model",
        "flow_m3d": q,
        "units": serde_json::to_value(&units).unwrap_or(json!([])),
        "sankey_links": links,
        "effluent_mg_l": Value::Object(eff_conc),
        "removal_pct": Value::Object(removal),
        "compliance": Value::Object(compliance),
        "compliance_overall": match all_pass {
            Some(true) => "within_user_limits",
            Some(false) => "exceeds_user_limit",
            None => "cannot_judge",
        },
        "kinetics": {
            "eta_bod_biological": round(eta_bod, 3),
            "eta_nh3_nitrification": round(eta_nh3, 3),
            "srt_min_nitrification_days": round(srt_min_nit, 2),
            "observed_yield_kg_vss_per_kg_bod": round(y_obs, 3),
            "biomass_production_kg_d": round(biomass_kg_d, 1),
        },
        "oxygen_kg_d": round(o2_kg_d, 1),
        "energy": {
            "aeration_kwh_d": round(aeration_kwh_d, 1),
            "ras_pumping_kwh_d": round(ras_kwh_d, 1),
            "total_kwh_d": round(total_kwh_d, 1),
            "kwh_per_m3": round(total_kwh_d / q, 3),
            "kwh_per_kg_bod_removed": if bod_removed_total > 0.0 {
                json!(round(total_kwh_d / bod_removed_total, 3)) } else { json!("cannot_judge") },
        },
        "carbon": {
            "electricity_co2e_kg_d": round(co2e_kg_d, 1),
            "grid_factor_kg_co2e_per_kwh": p.grid_ef,
            "grid_factor_status": if input.grid_kg_co2e_per_kwh.is_some() {
                "user_supplied" } else { "synthetic_example_default_not_official" },
            "direct_n2o_ch4": "cannot_judge: no plant emission factors supplied",
        },
        "sludge": {
            "dry_solids_kg_d": round(sludge_ds_kg_d, 1),
            "cake_wet_t_d": round(cake_wet_t_d, 2),
            "cake_solids_pct": p.cake_pct,
            "was_flow_m3d_estimate": round(was_flow_m3d, 1),
        },
        "eqi_like_kg_d": round(eqi_like, 1),
        "eqi_note": "BSM EQI weights concept (SS2/COD1/BOD2/TKN30/NOx10); exact BSM EQI cannot_judge without TKN/NOx speciation",
        "suggestions": suggestions,
        "assumptions": {
            "temperature_c": p.temp, "do_mg_l": p.do_, "srt_days": p.srt,
            "anoxic_fraction": p.anoxic, "ras_ratio": p.ras, "internal_recycle_ratio": p.ir,
            "aeration_kg_o2_per_kwh": p.aer_eff,
            "note_zh": "穩態簡化動力學＋揭露之合成預設係數；非 ASM 動態模擬、非設計計算、非放流許可判定，須以該廠紀錄校準並由操作/技師最終判斷",
            "note_en": "Steady-state simplified kinetics with disclosed synthetic defaults; not ASM dynamic simulation, design calculation, or permit judgment. Calibrate with plant records; operator/engineer decides.",
        },
        "cannot_judge_never_means": "compliant, safe, or zero",
    }))
}

/// Grid-search DO/SRT/anoxic fraction minimizing energy subject to user limits.
pub fn optimize(input: &SimInput) -> Result<Value, Vec<String>> {
    if input.limits_mg_l.is_none() {
        return Err(vec!["limits_mg_l required for optimization (cannot_judge without water-quality targets)".into()]);
    }
    let base = simulate(input)?;
    let base_kwh = base["energy"]["total_kwh_d"].as_f64().unwrap_or(0.0);
    let mut best: Option<(f64, SimInput, Value)> = None;
    let mut evaluated = 0usize;
    let mut feasible = 0usize;
    for do_ in [0.8, 1.2, 1.6, 2.0, 2.5, 3.0] {
        for srt in [6.0, 8.0, 10.0, 12.0, 15.0] {
            for anoxic in [0.2, 0.3, 0.4] {
                let mut cand = input.clone();
                cand.do_mg_l = Some(do_);
                cand.srt_days = Some(srt);
                cand.anoxic_fraction = Some(anoxic);
                evaluated += 1;
                if let Ok(r) = simulate(&cand) {
                    if r["compliance_overall"] == "within_user_limits" {
                        feasible += 1;
                        let kwh = r["energy"]["total_kwh_d"].as_f64().unwrap_or(f64::MAX);
                        if best.as_ref().map(|(b, _, _)| kwh < *b).unwrap_or(true) {
                            best = Some((kwh, cand, r));
                        }
                    }
                }
            }
        }
    }
    match best {
        Some((kwh, cand, r)) => Ok(json!({
            "model": MODEL_ID, "version": MODEL_VERSION, "license": "MIT",
            "evaluated": evaluated, "feasible": feasible,
            "base_total_kwh_d": round(base_kwh, 1),
            "best": {
                "do_mg_l": cand.do_mg_l, "srt_days": cand.srt_days,
                "anoxic_fraction": cand.anoxic_fraction,
                "total_kwh_d": round(kwh, 1),
                "saving_pct_vs_base": if base_kwh > 0.0 {
                    json!(round((1.0 - kwh / base_kwh) * 100.0, 1)) } else { json!("cannot_judge") },
                "effluent_mg_l": r["effluent_mg_l"],
                "carbon_co2e_kg_d": r["carbon"]["electricity_co2e_kg_d"],
            },
            "note_zh": "網格搜尋僅供操作調參參考；SRT 調整需數週生效，實際調整須逐步試行並監測放流水質，由操作人員/技師決定",
            "note_en": "Grid search is advisory; SRT changes take weeks. Trial gradually with effluent monitoring; operator/engineer decides.",
        })),
        None => Ok(json!({
            "model": MODEL_ID, "version": MODEL_VERSION,
            "evaluated": evaluated, "feasible": 0,
            "result": "cannot_judge",
            "note_zh": "搜尋範圍內無符合使用者限值之操作點；不代表廠無法達標，須檢查限值、進流水質與處理容量",
            "note_en": "No feasible point in the search grid; this does not prove the plant cannot comply. Check limits, influent and capacity.",
        })),
    }
}

pub fn info_json() -> Value {
    json!({
        "model": MODEL_ID, "version": MODEL_VERSION, "license": "MIT",
        "creator": "HHHuang",
        "name_zh": "台灣污水廠質量平衡 MIT 模型",
        "name_en": "Taiwan wastewater plant mass-balance MIT model",
        "units": ["primary_clarifier", "biological_reactor",
                  "secondary_clarifier", "disinfection", "sludge_line"],
        "pollutants": POLLUTANTS,
        "outputs": ["per-unit mass balance kg/d", "sankey links",
                    "effluent mg/L + removal %", "compliance vs user limits",
                    "oxygen demand", "aeration/pumping energy kWh/d",
                    "electricity CO2e", "sludge DS + cake t/d",
                    "EQI-like index", "operating suggestions",
                    "DO/SRT/anoxic grid optimization"],
        "references_concept_only": [
            "IWA ASM1/ASM2d and BSM1/BSM2 benchmark layouts + EQI/OCI index concepts (Copp; Alex et al.)",
            "Textbook stoichiometry: nitrification 4.57 kg O2/kg NH3-N, denitrification credit 2.86 kg O2/kg NO3-N, observed yield Y/(1+kd*SRT)",
            "MIT reference implementations consulted for concepts only (aquakin, pypoo): no code/data copied",
        ],
        "limits_zh": "穩態簡化模型；缺關鍵輸入回 cannot_judge，不代表達標/安全；真實廠準確率未校準前 cannot_judge；非設計計算與放流許可判定",
        "limits_en": "Steady-state simplified model; missing inputs return cannot_judge (never compliant/safe); real-plant accuracy cannot_judge until calibrated; not design or permit judgment",
        "example_input": {
            "flow_m3d": 20000, "bod_mg_l": 180, "cod_mg_l": 350,
            "ss_mg_l": 200, "tn_mg_l": 40, "nh3n_mg_l": 28, "tp_mg_l": 5,
            "temperature_c": 25, "do_mg_l": 2.0, "srt_days": 10,
            "anoxic_fraction": 0.3,
            "limits_mg_l": {"bod": 30, "cod": 100, "ss": 30, "tn": 15, "nh3n": 10, "tp": 2},
            "note": "synthetic example; limits are illustrative user inputs, not a regulation quote"
        },
    })
}

fn cannot_judge(missing: Vec<String>) -> Response {
    (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({
        "result": "cannot_judge", "missing_or_invalid": missing,
        "note": "cannot_judge 不代表達標/安全/合格；請補齊進流水量與水質 / cannot_judge never means compliant or safe",
    }))).into_response()
}

pub async fn info_h() -> Json<Value> {
    Json(info_json())
}
pub async fn simulate_h(Json(input): Json<SimInput>) -> Response {
    match simulate(&input) {
        Ok(v) => Json(v).into_response(),
        Err(m) => cannot_judge(m),
    }
}
pub async fn optimize_h(Json(input): Json<SimInput>) -> Response {
    match optimize(&input) {
        Ok(v) => Json(v).into_response(),
        Err(m) => cannot_judge(m),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> SimInput {
        serde_json::from_value(json!({
            "flow_m3d": 20000, "bod_mg_l": 180, "cod_mg_l": 350,
            "ss_mg_l": 200, "tn_mg_l": 40, "nh3n_mg_l": 28, "tp_mg_l": 5,
            "limits_mg_l": {"bod": 30, "cod": 100, "ss": 30, "tn": 15, "nh3n": 10, "tp": 2}
        })).unwrap()
    }

    #[test]
    fn load_math_and_closure() {
        assert!((load_kg_d(20000.0, 180.0) - 3600.0).abs() < 1e-9);
        let r = simulate(&example()).unwrap();
        for u in r["units"].as_array().unwrap() {
            for name in POLLUTANTS {
                let res = u["closure_residual_kg_d"][name].as_f64().unwrap();
                assert!(res.abs() < 0.01, "{} {name} residual {res}", u["unit"]);
            }
        }
        let bod_eff = r["effluent_mg_l"]["bod"].as_f64().unwrap();
        assert!(bod_eff < 30.0, "bod eff {bod_eff}");
        assert!(r["energy"]["total_kwh_d"].as_f64().unwrap() > 0.0);
        assert!(r["sludge"]["dry_solids_kg_d"].as_f64().unwrap() > 0.0);
    }

    #[test]
    fn missing_inputs_cannot_judge() {
        let r = simulate(&SimInput::default());
        assert!(r.is_err());
        let mut no_tn = example();
        no_tn.tn_mg_l = None;
        let r = simulate(&no_tn).unwrap();
        assert_eq!(r["effluent_mg_l"]["tn"], "cannot_judge");
    }

    #[test]
    fn nitrification_srt_effect() {
        let mut short = example();
        short.srt_days = Some(2.0);
        short.temperature_c = Some(15.0);
        let mut long = example();
        long.srt_days = Some(12.0);
        long.temperature_c = Some(15.0);
        let a = simulate(&short).unwrap()["effluent_mg_l"]["nh3n"].as_f64().unwrap();
        let b = simulate(&long).unwrap()["effluent_mg_l"]["nh3n"].as_f64().unwrap();
        assert!(a > b * 3.0, "short SRT NH3 {a} vs long {b}");
    }

    #[test]
    fn optimize_finds_feasible_or_cannot_judge() {
        let r = optimize(&example()).unwrap();
        assert_eq!(r["evaluated"], 90);
        if r["feasible"].as_u64().unwrap() > 0 {
            assert!(r["best"]["total_kwh_d"].as_f64().unwrap() > 0.0);
        }
        let mut no_limits = example();
        no_limits.limits_mg_l = None;
        assert!(optimize(&no_limits).is_err());
    }

    #[test]
    fn info_declares_mit_and_limits() {
        let i = info_json();
        assert_eq!(i["license"], "MIT");
        assert!(i["limits_en"].as_str().unwrap().contains("cannot_judge"));
    }
}
