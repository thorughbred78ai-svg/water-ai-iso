---
name: water-ai-iso
description: AI × ISO 水資源回收中心智慧管理平台（Rust axum 本機服務，12 座水資源回收中心情境）。當使用者要查看跨廠區總覽、營運/SOP/SMP/巡檢管理、ISO 稽核/KPI、AI 助理建議、ROI 試算或管理報表時使用。AI × ISO water reclamation center smart management platform; use for plant overview, operations/SOP/inspection, ISO audit/KPI, AI assistant, ROI, and management reports.
---

# AI × ISO 水資源回收中心智慧管理平台 / Water Reclamation Center Smart Management Platform

創作者 / Creator: HHHuang · MIT License · 預設埠 / Default port: `8891`

## 用途 / Purpose

以桃園市 12 座水資源回收中心為情境的智慧管理平台：跨廠區總覽與地圖、營運
管理（儀表板、SOP、SMP、巡檢，含 QRCode 免登入填報模式）、AI 智慧管理
（SOP 助理、防呆防錯、操作助理、AI Pilot）、ISO 品質管理（教育訓練、稽核、
KPI）、經營決策（ROI/人力效益試算、管理報表）、系統設定（使用者自行輸入
Supabase 連線；未設定時用本機儲存）。Rust axum 單一服務，前端內嵌 binary，
狀態由後端持久化至本機 `data/`。AI 判斷、風險分數與 ROI 為前端規則/試算
模型的示範輸出，實際營運決策須經專業人員查證判斷；種子資料為示範內容。

## 安裝與啟動 / Install & run

Release binary（Linux x86_64，v1.0.0）：

```sh
curl -L https://github.com/thorughbred78ai-svg/water-ai-iso/releases/download/v1.0.0/water-ai-iso-v1.0.0-linux-x86_64.tar.gz | tar xz
./water-ai-iso
# 開啟 http://127.0.0.1:8891
```

或由原始碼：`git clone https://github.com/thorughbred78ai-svg/water-ai-iso.git && cd water-ai-iso && cargo run --release`。

環境變數：`PORT`（預設 8891，仍僅綁 `127.0.0.1`）、`DATA_DIR`（預設
`data`）。本服務為常駐型，無閒置自動退出。前端部分外部資源（Supabase JS、
Leaflet、QRCode.js）走 CDN，需網路；其餘內嵌。

## API 端點 / Endpoints

完整說明見 [docs/API.md](docs/API.md)。後端僅提供 key-value 狀態持久化，
沒有營運資料查詢、AI 或報表 API——那些邏輯都在前端。狀態值為原始字串
（前端多以 JSON 字串存入 `wai_*` key）。

| 方法 | 路徑 | 說明 |
|---|---|---|
| GET | `/`（及其他未定義 GET 路徑） | 內嵌前端頁面（SPA fallback） |
| GET | `/healthz` | 健康檢查，回文字 `ok` |
| GET | `/api/state` | 全部 key/value 對照表（JSON 物件，值為字串） |
| GET | `/api/state/{key}` | 單一 key 原始字串值（text/plain） |
| PUT | `/api/state/{key}` | 寫入單一 key（UTF-8 本文，上限 10MB），回 `204` |
| DELETE | `/api/state/{key}` | 刪除單一 key，回 `204` |

```sh
curl http://127.0.0.1:8891/healthz
curl http://127.0.0.1:8891/api/state/wai_example_key
curl -X PUT --data-binary '{"example":true}' \
  http://127.0.0.1:8891/api/state/wai_example_key
curl -X DELETE http://127.0.0.1:8891/api/state/wai_example_key
```

`key` 僅允許英數字、底線、連字號，長度 1–128，否則回 `400`。

## 輸入與輸出 / Inputs & outputs

- 輸入：瀏覽器操作（各模組表單、巡檢填報、系統設定），或 API 層的
  key-value 字串。
- 輸出：儀表板/地圖/報表畫面（可列印月報）；狀態存 `data/{key}.json`
  （原子寫入），瀏覽器 localStorage 為 fallback。

## 限制與安全 / Limits & safety

- 僅綁定 `127.0.0.1`、**無登入驗證**（巡檢填報模式亦免登入）；切勿改綁
  對外位址或直接暴露到區域網路/網際網路。
- 狀態中可能含使用者自行輸入的 Supabase Project URL 與 anon key 等設定：
  agent 讀取 `/api/state` 時**不得原樣呈現或記錄**這類值，須遮罩；寫入/
  刪除任一 key 前**必須先取得使用者明確確認**，並先備份原值。
- 單一 key 上限 10MB；覆寫 key 會直接取代前端該模組狀態，操作前先確認
  key 用途，避免損壞營運紀錄。

## English summary

Local Rust/axum smart-management platform for 12 Taoyuan water reclamation
centers (overview/map, operations/SOP/SMP/inspection with QR-code reporting,
AI assistants, ISO audit/KPI, ROI and management reports) on
`127.0.0.1:8891`. A v1.0.0 Linux x86_64 release binary is available, or
build with `cargo run --release`. The backend API is key-value state
persistence only (`GET/PUT/DELETE /api/state/{key}`); all business and AI
logic runs in the frontend and its outputs are demonstrative. Loopback-only
with no login; state may contain user-entered Supabase settings — redact
them, and confirm before writing or deleting any key.
