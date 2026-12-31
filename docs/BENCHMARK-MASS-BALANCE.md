# Benchmark 外部驗證 / External benchmark validation

模型：`tw-wastewater-mass-balance-mit` v0.1.0。依 hh-benchmark-v1：
外部事實僅引用、不打包資料；找不到相容外部資料集時標 `cannot_judge`，
不以不相容資料硬湊假驗證。

## 外部 benchmark 盤點

| Benchmark | 內容 | 與本模型關係 |
|---|---|---|
| BSM1（Copp 2002，IWA） | 5 槽活性污泥（2 缺氧＋3 好氧）＋二沉池，平均流量約 18,446 m3/d，EQI/OCI 指標 | 佈局/指標概念引用；動態 ASM 結果需原模型與進流檔，未打包、不宣稱重現 |
| BSM2（Alex et al. 2008） | 全廠延伸：初沉、濃縮、厭氧消化、脫水（污泥線） | 本模型單元鏈（初沉→生物→二沉→消毒＋污泥線）對照其全廠範圍 |
| 教科書化學計量 | 硝化 4.57 kg O2/kg NH3-N、脫氮回收 2.86 kg O2/kg NO3-N、觀測產率 Y/(1+kd·SRT) | 氧需求與污泥產量公式依據 |
| MIT 實作（aquakin、pypoo） | ASM/BSM 模擬、質量/能量平衡檢查 | 僅概念對照，未複製程式 |

## 本機驗證（`model/benchmark_mass_balance.py`，stdlib、timeout）

1. 解析質量負荷：20,000 m3/d × 180 mg/L BOD = 3,600 kg/d。
2. 各單元/污染物質量閉合殘差 < 0.01 kg/d。
3. 合成市政污水情境放流/去除率/能耗強度合理範圍。
4. BSM1 規模合成情境（流量 18,446 m3/d、無初沉、缺氧比例 0.4；
   濃度為揭露之合成剖面，非 BSM1 進流資料）。
5. 脫氮氧回收方向、DO-能耗單調性、硝化洗出方向（低溫短 SRT
   NH3-N 明顯惡化）。
6. 優化器可行點搜尋；缺進流回 422 `cannot_judge`。

結果：`model/benchmark-mass-results.json`（重跑指令見腳本檔頭）。

## 誠實限制

- 合成/解析驗證僅證明質量守恆與行為方向正確，**不是真實廠驗證**，
  也不是 BSM1/BSM2 動態 ASM 重現；外部真實準確率 `cannot_judge`。
- EQI 為 EQI-like（借用 BSM 權重概念）；精確 BSM EQI 需 TKN/NOx
  型態分離，`cannot_judge`。
- 通過 benchmark ≠ 認證/官方核准/技師簽證；模型/參數變更須重跑。
