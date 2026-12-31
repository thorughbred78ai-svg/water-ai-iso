# 台灣污水廠質量平衡 MIT 模型 / Taiwan wastewater mass-balance MIT model

`tw-wastewater-mass-balance-mit` v0.1.0（MIT，HHHuang，原創實作）整合於
water-ai-iso（8891）。

## 用途 / Purpose

污水廠以質量平衡圖掌握各處理單元操作狀況、達成水質要求並節能減碳：
輸入進流水量與水質（BOD/COD/SS/TN/NH3-N/TP）及操作參數（溫度、DO、
SRT、缺氧比例、迴流比），輸出：

- 各單元（初沉池 → 生物處理（缺氧/好氧）→ 二沉池 → 消毒＋污泥線）
  每種污染物 kg/d 質量平衡：進流 = 放流液相 + 進污泥 + 轉化
  （CO2/N2 等），附閉合殘差與 Sankey 連結資料（可繪質量平衡圖）。
- 放流水濃度、去除率、與**使用者提供限值**之比對（未提供限值 =
  `cannot_judge`，不假造法規值）。
- 氧需求（碳氧化 1.1 kg O2/kg BOD 去除＋硝化 4.57 kg O2/kg NH3-N
  −脫氮回收 2.86 kg O2/kg NO3-N，教科書化學計量）、曝氣/迴流泵
  能耗 kWh/d、kWh/m3、kWh/kg BOD 去除、電力碳排（排放係數使用者
  提供；預設 0.5 為合成範例值，非官方係數）、污泥乾固體與脫水
  餅含水量、EQI-like 指標、操作建議。
- `POST /api/mass-balance/optimize`：在使用者限值約束下網格搜尋
  DO/SRT/缺氧比例之最低能耗操作點與節能率（調參參考）。

## API

| 方法 | 路徑 | 說明 |
|---|---|---|
| GET | `/api/mass-balance/info` | 模型說明、限制、合成範例輸入 |
| POST | `/api/mass-balance/simulate` | 質量平衡模擬 |
| POST | `/api/mass-balance/optimize` | 限值約束下節能操作點搜尋（須提供 limits_mg_l） |

缺進流水量/BOD/COD/SS 回 `422 cannot_judge`；缺 TN/NH3-N/TP 時該
污染物平衡標 `cannot_judge`。`cannot_judge` 不代表達標、安全或合格。

## 參考與授權 / References & licence

概念參考（未複製程式、資料或參數檔）：IWA ASM/BSM1/BSM2 benchmark
佈局與 EQI/OCI 指標概念；教科書產率/氧計量；MIT 專案 aquakin
（ASM/BSM1/BSM2、質量平衡檢查）、pypoo（ASM 單元操作質量/能量平衡）
僅作概念對照。本模型程式與合成預設係數全為原創，MIT 釋出。

## 限制 / Limits

- 穩態簡化動力學（SRT/溫度/DO 修正之去除率、硝化洗出下限、脫氮
  碳源限制），非 ASM1/ASM2d 動態模擬；尖峰流量、雨天入滲、毒性
  抑制、絲狀菌膨化等未建模。
- 預設係數為揭露之合成假設；真實廠準確率須以該廠進放流與能耗
  紀錄校準，未校準前 `cannot_judge`。
- 直接排放（N2O/CH4）無廠內排放係數時 `cannot_judge`，不估算。
- 非設計計算、非放流許可判定；操作調整（尤其 SRT 需數週生效）
  須逐步試行、監測放流水質，由操作人員/技師最終判斷。
- 勿輸入機密或個人資料；本服務僅綁 127.0.0.1、無登入，對外部署
  須另加驗證與 TLS。

English: steady-state plant-wide mass balance per unit with effluent vs
user limits, oxygen/energy/carbon and sludge outputs, plus a constrained
DO/SRT/anoxic grid optimizer. Simplified kinetics with disclosed synthetic
defaults; not ASM dynamic simulation, design calculation, or permit
judgment. Missing inputs return `cannot_judge`, never compliant/safe.
