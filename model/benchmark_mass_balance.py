#!/usr/bin/env python3
"""External benchmark validation for tw-wastewater-mass-balance-mit.

hh-benchmark-v1: external facts are referenced, never bundled.
- BSM1 (IWA benchmark, Copp 2002): 5-reactor activated sludge plant
  (2 anoxic + 3 aerobic) + secondary clarifier, average influent flow
  about 18,446 m3/d; performance judged with EQI/OCI style indices.
- BSM2 (Alex et al. 2008): plant-wide extension adding primary clarifier,
  thickener, anaerobic digester and dewatering (sludge line).
This script does NOT reproduce BSM1/BSM2 dynamic ASM results (that needs
the original ASM model + influent files, not bundled). It validates this
steady-state model against: (1) analytic mass-load arithmetic,
(2) per-unit mass closure, (3) a BSM1-scale synthetic influent scenario
for plausible effluent/removal ranges, (4) textbook stoichiometry checks
(nitrification O2, denitrification credit direction), (5) monotonicity
(DO/SRT effects), (6) optimizer feasibility. Real-plant accuracy stays
cannot_judge until calibrated with plant records.

Usage: MB_BASE=http://127.0.0.1:8891 timeout 120 python3 benchmark_mass_balance.py
Writes benchmark-mass-results.json next to this script. Stdlib only.
"""
import json
import os
import sys
import urllib.request

BASE = os.environ.get("MB_BASE", "http://127.0.0.1:8891")


def post(path, payload):
    req = urllib.request.Request(
        BASE + path,
        data=json.dumps(payload).encode(),
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=20) as r:
        return json.loads(r.read())


EXAMPLE = {
    "flow_m3d": 20000, "bod_mg_l": 180, "cod_mg_l": 350, "ss_mg_l": 200,
    "tn_mg_l": 40, "nh3n_mg_l": 28, "tp_mg_l": 5,
    "limits_mg_l": {"bod": 30, "cod": 100, "ss": 30, "tn": 15, "nh3n": 10, "tp": 2},
}
# BSM1-scale synthetic influent (flow from BSM1 literature; concentrations
# are a disclosed synthetic municipal profile, NOT BSM1 influent data).
BSM1_SCALE = {
    "flow_m3d": 18446, "bod_mg_l": 220, "cod_mg_l": 430, "ss_mg_l": 240,
    "tn_mg_l": 45, "nh3n_mg_l": 30, "tp_mg_l": 6, "temperature_c": 15,
    "do_mg_l": 2.0, "srt_days": 12, "anoxic_fraction": 0.4,
    "primary_clarifier": False,
    "limits_mg_l": {"bod": 30, "cod": 100, "ss": 30, "tn": 15, "nh3n": 10, "tp": 2},
}

checks = []


def check(name, ok, detail):
    checks.append({"name": name, "pass": bool(ok), "detail": detail})
    print(("PASS" if ok else "FAIL"), name, detail)


def main():
    r = post("/api/mass-balance/simulate", EXAMPLE)
    # 1. Analytic load: 20000 m3/d * 180 mg/L / 1000 = 3600 kg/d BOD in.
    bod_in = r["units"][0]["in_kg_d"]["bod"]
    check("analytic_load", abs(bod_in - 3600.0) < 0.01, f"bod_in={bod_in} kg/d (expect 3600)")
    # 2. Mass closure every unit/pollutant.
    worst = 0.0
    for u in r["units"]:
        for v in u["closure_residual_kg_d"].values():
            if isinstance(v, (int, float)):
                worst = max(worst, abs(v))
    check("mass_closure", worst < 0.01, f"worst residual={worst} kg/d")
    # 3. Plausible municipal performance ranges (synthetic scenario).
    eff, rem = r["effluent_mg_l"], r["removal_pct"]
    check("effluent_plausible",
          eff["bod"] < 30 and eff["ss"] < 30 and rem["bod"] > 85 and rem["ss"] > 85,
          f"eff={eff} removal={rem}")
    check("energy_intensity_plausible",
          0.1 < r["energy"]["kwh_per_m3"] < 1.0,
          f"kwh_per_m3={r['energy']['kwh_per_m3']}")
    # 4. BSM1-scale scenario: no primary clarifier, anoxic share 0.4 (2/5).
    b = post("/api/mass-balance/simulate", BSM1_SCALE)
    check("bsm1_scale_scenario",
          b["effluent_mg_l"]["bod"] < 30 and b["removal_pct"]["tn"] > 40,
          f"eff={b['effluent_mg_l']} tn_removal={b['removal_pct']['tn']}% "
          f"eqi_like={b['eqi_like_kg_d']}")
    # 5. Stoichiometry direction: more anoxic denitrification -> less O2.
    lo = dict(EXAMPLE, anoxic_fraction=0.0)
    hi = dict(EXAMPLE, anoxic_fraction=0.5)
    o2_lo = post("/api/mass-balance/simulate", lo)["oxygen_kg_d"]
    o2_hi = post("/api/mass-balance/simulate", hi)["oxygen_kg_d"]
    check("denitrification_oxygen_credit", o2_hi < o2_lo,
          f"O2 anoxic0={o2_lo} anoxic0.5={o2_hi} kg/d")
    # 6. Monotonicity: higher DO -> higher aeration energy; short SRT at
    #    low temperature -> worse NH3 (nitrifier washout direction).
    e_lo = post("/api/mass-balance/simulate", dict(EXAMPLE, do_mg_l=1.0))["energy"]["total_kwh_d"]
    e_hi = post("/api/mass-balance/simulate", dict(EXAMPLE, do_mg_l=3.0))["energy"]["total_kwh_d"]
    check("do_energy_monotonic", e_hi > e_lo, f"kWh DO1={e_lo} DO3={e_hi}")
    nh3_short = post("/api/mass-balance/simulate",
                     dict(EXAMPLE, srt_days=2, temperature_c=15))["effluent_mg_l"]["nh3n"]
    nh3_long = post("/api/mass-balance/simulate",
                    dict(EXAMPLE, srt_days=12, temperature_c=15))["effluent_mg_l"]["nh3n"]
    check("nitrification_washout_direction", nh3_short > nh3_long * 3,
          f"NH3 SRT2={nh3_short} SRT12={nh3_long} mg/L")
    # 7. Optimizer finds a feasible point or honestly cannot_judge.
    opt = post("/api/mass-balance/optimize", EXAMPLE)
    check("optimizer", opt["evaluated"] == 90 and
          (opt["feasible"] == 0 or opt["best"]["total_kwh_d"] > 0),
          f"feasible={opt['feasible']}/90 best={opt.get('best')}")
    # 8. Missing influent -> cannot_judge (422 handled as HTTP error).
    try:
        post("/api/mass-balance/simulate", {})
        check("missing_cannot_judge", False, "expected HTTP 422")
    except urllib.error.HTTPError as e:
        body = json.loads(e.read())
        check("missing_cannot_judge", e.code == 422 and body["result"] == "cannot_judge",
              f"status={e.code}")

    passed = sum(1 for c in checks if c["pass"])
    out = {
        "model": "tw-wastewater-mass-balance-mit",
        "benchmark": "analytic + mass closure + BSM1-scale synthetic scenario + stoichiometry/monotonicity (hh-benchmark-v1)",
        "external_references": [
            "BSM1: Copp (2002) IWA benchmark, 5 reactors (2 anoxic + 3 aerobic), avg flow ~18446 m3/d, EQI/OCI concepts",
            "BSM2: Alex et al. (2008) plant-wide extension with primary clarifier + sludge line",
            "Textbook stoichiometry: 4.57 kg O2/kg NH3-N nitrified, 2.86 kg O2/kg NO3-N denitrified",
        ],
        "checks": checks,
        "passed": passed, "total": len(checks),
        "external_real_plant_accuracy": "cannot_judge",
        "note": "Synthetic/analytic validation only; not BSM dynamic ASM reproduction, not real-plant validation, not certification.",
    }
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                        "benchmark-mass-results.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=2)
    print(f"{passed}/{len(checks)} passed -> {path}")
    return 0 if passed == len(checks) else 1


if __name__ == "__main__":
    sys.exit(main())
