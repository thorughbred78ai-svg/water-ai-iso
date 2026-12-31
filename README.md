# Taiwan Water AI ISO — Smart wastewater plant management

> **Pain point:** Treatment plants juggle ISO process and operations data. This platform brings AI-assisted smart management to reclamation centers.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/water-ai-iso && cd water-ai-iso && cargo run --release → http://127.0.0.1:8891`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# AI × ISO 水資源回收中心智慧管理平台（water-ai-iso）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/water-ai-iso)](https://github.com/thorughbred78ai-svg/water-ai-iso/releases)
[![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust)](https://www.rust-lang.org/)

![AI × ISO 水資源回收中心智慧管理平台主畫面 / Screenshot](docs/screenshot.png)

**快速啟動 / Quick start**（Linux x86_64 預編譯版 / prebuilt binary）：

```bash
curl -L https://github.com/thorughbred78ai-svg/water-ai-iso/releases/download/v1.0.0/water-ai-iso-v1.0.0-linux-x86_64.tar.gz | tar xz && ./water-ai-iso
# 開啟 http://127.0.0.1:8891  (open in browser; PORT env var to change)
```

或由原始碼建置 / Or build from source: `cargo run --release`



創作者：**HHHuang**

以水務主管機關轄下 12 座水資源回收中心為情境的智慧管理平台，
原為單檔 HTML，現改為 Rust（axum）單一服務：前端內嵌於 binary，
狀態由後端持久化至本機 `data/`，不再只依賴瀏覽器 localStorage。

## 語言切換

頂欄有 **繁中 / EN** 按鈕，可即時切換繁體中文/English：介面字串（標題/標籤/按鈕/選項/placeholder/tooltip/結果表頭/錯誤訊息/圖表與圖例，以及設備、製程、SOP/SMP 與 AI 建議等內建種子詞彙）雙語，切換自動重繪各模組，偏好存 localStorage（`water-ai-iso-lang`）。儲存資料不變：使用者輸入的紀錄、表單值與資料庫狀態值維持原文。限制：專有名詞（廠區名以羅馬拼音呈現，如 Taoyuan North、Puding、Zhongli）、官方文件標題與使用者輸入文字在英文模式下可能部分保留中文或以字典翻譯顯示；46 張內嵌 SOP 圖表圖片中的文字屬圖片內容，不翻譯。

## 功能

- **轄區總覽**：跨廠區彙整、Leaflet 電子地圖（OpenStreetMap 底圖）、廠區分布與風險狀態
- **營運管理**：營運儀表板、SOP 管理、SMP 管理、巡檢管理
  （含 QRCode 巡檢線上填報：`?report=insp&id=...&site=...` 免登入填報模式）
- **AI 智慧管理**：AI SOP 助理（AI 水資源回收中心專家）、AI 防呆防錯、AI 操作助理、AI Pilot
- **ISO 品質管理**：教育訓練（含公開訓練資源連結）、ISO 稽核、KPI 管理
- **經營決策**：ROI / 人力效益試算、管理報表（營運關鍵指標摘要、關鍵指標趨勢圖、
  各模組現況統計、AI 風險事件彙整、ROI／人力效益，可列印月報）
- **系統設定**：雲端資料庫連線（Supabase Free Tier，使用者自行輸入 Project URL 與
  anon public key；未設定時使用本機儲存）、Supabase Auth 管理端登入驗證說明與 SQL
- **多廠區切換**：桃園北區、埔頂、龜山、大溪、石門、復興、三民、楊梅、文青水園、
  羅浮、義盛、中壢共 12 廠區，六大模組資料各自獨立

前端外部資源（CDN，需網路）：Supabase JS client、Leaflet、QRCode.js；
其餘（含 46 張內嵌圖）皆內嵌於單檔 HTML。
頁首機關標誌圖已移除，僅保留文字標題；其餘 46 張為 SOP 等內容圖。

## 架構

```
瀏覽器 ── http://127.0.0.1:8891 ── Rust axum 單一 binary
                                     ├─ GET /                內嵌前端 (src/index.html)
                                     ├─ GET /healthz         健康檢查
                                     ├─ GET /api/state       全部狀態（啟動還原）
                                     ├─ GET /api/state/{key} 讀取單一 key
                                     ├─ PUT /api/state/{key} 寫入單一 key（上限 10MB）
                                     └─ DELETE /api/state/{key}
                                          └─ data/{key}.json（原子寫入）
```

- 原本只存在 localStorage 的 `wai_*` 狀態（各廠區 SOP/SMP/巡檢/製程/訓練/ROI、
  風險權重與確認紀錄、儀表板歷史、Pilot 進度、SOP 圖覆寫、廠區簡介連結、
  目前廠區、側邊欄狀態，以及使用者自行輸入的 Supabase 連線設定）
  由前端注入的 shim 鏡像到後端：啟動時同步還原、變更時寫回；
  localStorage 保留作為 fallback，後端不可用（例如直接以 `file://` 開啟單檔）時仍可運作。
- key 消毒：僅允許 `[A-Za-z0-9_-]{1,128}`，防路徑穿越；單一 key 上限 10MB。
- Supabase 設定經後端保存於 `data/`（已列入 `.gitignore`），不會進入版本庫；
  設定 Supabase 後資料優先同步雲端，失敗自動退回本機。
- 僅綁定 `127.0.0.1`，不對外開放；如需遠端存取請自行以反向代理／VPN 並加上驗證。

## 建置與執行

需求：Rust（stable）。

```bash
cargo build --release
./target/release/water-ai-iso        # http://127.0.0.1:8891
```

環境變數：

| 變數 | 預設 | 說明 |
| --- | --- | --- |
| `PORT` | `8891` | 監聽埠（綁定 127.0.0.1） |
| `DATA_DIR` | `./data` | 狀態 JSON 存放目錄 |

systemd user service 範例（`~/.config/systemd/user/water-ai-iso.service`）：

```ini
[Unit]
Description=AI x ISO water resource center platform (Rust)
After=network.target

[Service]
WorkingDirectory=%h/projects/water-ai-iso
ExecStart=%h/projects/water-ai-iso/target/release/water-ai-iso
Environment=PORT=8891
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now water-ai-iso.service
```

## 資料與隱私

- 種子資料為示範內容（設備 SOP/SMP 清單、巡檢範例、訓練與 ROI 範例），
  人員為「王員／李員／陳員」等示範稱呼；廠區簡介連結為公開的政府介紹頁。
- 本 repo 不含任何金鑰、密碼或個人資料；Supabase 連線資訊由使用者於
  系統設定頁自行輸入，僅存於本機 `data/` 與瀏覽器。
- AI 判斷、風險分數與 ROI 為前端規則／試算模型之示範輸出，
  實際營運決策應由專業人員查證後判斷。

## 授權

MIT License，Copyright (c) 2026 HHHuang。詳見 [LICENSE](LICENSE)。

## 記憶體分配器

全域分配器採 [mimalloc](https://github.com/microsoft/mimalloc)（feature `mimalloc`，預設啟用）；以 `cargo build --release --no-default-features` 可改回系統分配器。小型服務建議設定環境變數 `MIMALLOC_ARENA_EAGER_COMMIT=0` 降低閒置 RSS。

---

## Telegram 查詢與推播範例

Telegram 查詢與推播範例：[`telegram/`](telegram/) 內含 Python 標準函式庫 bot（指令查詢＋`/subscribe` 訂閱推播去重），token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## English

# AI × ISO Water Resource Recovery Center Smart Management Platform (water-ai-iso)

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/water-ai-iso)](https://github.com/thorughbred78ai-svg/water-ai-iso/releases)
[![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust)](https://www.rust-lang.org/)

![AI × ISO Water Resource Recovery Center Smart Management Platform screenshot](docs/screenshot.png)

**Quick start** (Linux x86_64 prebuilt binary):

```bash
curl -L https://github.com/thorughbred78ai-svg/water-ai-iso/releases/download/v1.0.0/water-ai-iso-v1.0.0-linux-x86_64.tar.gz | tar xz && ./water-ai-iso
# Open http://127.0.0.1:8891  (PORT env var to change)
```

Or build from source: `cargo run --release`

Creator: **HHHuang**

A smart management platform set around the 12 water resource recovery centers under
the Taoyuan City Government Water Resources Bureau. Originally a single-file HTML
page, it is now a single Rust (axum) service: the front end is embedded in the
binary and state is persisted by the back end to local `data/`, instead of relying
only on browser localStorage.

## Language

The top bar has a **繁中 / EN** toggle for instant Traditional Chinese / English
switching. Interface text (titles, labels, buttons, options, placeholders, tooltips,
table headings, error messages, chart/legend labels, and the built-in seed vocabulary
for equipment, processes, SOP/SMP items, and AI advice) is bilingual; switching
re-renders all modules, and the preference is stored in `localStorage`
(`water-ai-iso-lang`). Stored data is never modified: records you enter, form values,
and status values in the database stay in their original form. Limitations: proper
names (plant names are romanized, e.g. Taoyuan North, Puding, Zhongli), official
document titles, and user-entered text may remain partly in Chinese or be shown
dictionary-translated in English mode; the text inside the 46 embedded SOP chart
images is part of the images and is not translated.

## Features

- **Taoyuan City overview**: cross-plant aggregation, Leaflet map (OpenStreetMap base map), plant distribution and risk status
- **Operations management**: operations dashboard, SOP management, SMP management, inspection management (including QRCode online inspection reporting: `?report=insp&id=...&site=...` login-free reporting mode)
- **AI smart management**: AI SOP assistant (AI water resource recovery center expert), AI error-proofing, AI operations assistant, AI Pilot
- **ISO quality management**: training (including public training-resource links), ISO audit, KPI management
- **Business decisions**: ROI / labor-benefit trial calculation, management reports (key operating indicator summary, key indicator trend charts, module status statistics, AI risk event summary, ROI/labor benefits; printable monthly reports)
- **System settings**: cloud database connection (Supabase Free Tier; users enter their own Project URL and anon public key; local storage is used when not configured), Supabase Auth admin-login explanation and SQL
- **Multi-plant switching**: 12 plants — Taoyuan North, Puding, Guishan, Daxi, Shimen, Fuxing, Sanmin, Yangmei, Wenqing Water Park, Luofu, Yisheng, and Zhongli — with independent data for the six modules at each plant

Front-end external resources (CDN, network required): Supabase JS client, Leaflet,
QRCode.js; everything else (including 46 embedded images) is embedded in the
single-file HTML. The header agency logo image has been removed, leaving only the
text title; the other 46 images are SOP and similar content images.

## Architecture

```
Browser ── http://127.0.0.1:8891 ── Rust axum single binary
                                     ├─ GET /                embedded front end (src/index.html)
                                     ├─ GET /healthz         health check
                                     ├─ GET /api/state       all state (startup restore)
                                     ├─ GET /api/state/{key} read one key
                                     ├─ PUT /api/state/{key} write one key (10 MB limit)
                                     └─ DELETE /api/state/{key}
                                          └─ data/{key}.json (atomic writes)
```

- The `wai_*` state that originally lived only in localStorage (per-plant SOP/SMP/inspection/process/training/ROI, risk weights and confirmation records, dashboard history, Pilot progress, SOP chart overrides, plant profile links, current plant, sidebar state, and user-entered Supabase connection settings) is mirrored to the back end by a shim injected in the front end: restored synchronously at startup, written back on change; localStorage remains as a fallback, so it still works when the back end is unavailable (e.g. opening the single file via `file://`).
- Key sanitization: only `[A-Za-z0-9_-]{1,128}` allowed, preventing path traversal; 10 MB limit per key.
- Supabase settings are saved by the back end under `data/` (listed in `.gitignore`) and never enter the repository; once Supabase is configured, data syncs to the cloud first and falls back to local automatically on failure.
- Binds `127.0.0.1` only, not exposed externally; for remote access, add your own reverse proxy/VPN with authentication.

## Build and run

Requires Rust (stable).

```bash
cargo build --release
./target/release/water-ai-iso        # http://127.0.0.1:8891
```

Environment variables:

| Variable | Default | Description |
| --- | --- | --- |
| `PORT` | `8891` | Listening port (bound to 127.0.0.1) |
| `DATA_DIR` | `./data` | Directory for state JSON files |

Example systemd user service (`~/.config/systemd/user/water-ai-iso.service`):

```ini
[Unit]
Description=AI x ISO water resource center platform (Rust)
After=network.target

[Service]
WorkingDirectory=%h/projects/water-ai-iso
ExecStart=%h/projects/water-ai-iso/target/release/water-ai-iso
Environment=PORT=8891
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now water-ai-iso.service
```

## Data and privacy

- Seed data is demonstration content (equipment SOP/SMP lists, inspection examples, training and ROI examples); people are demo labels such as "Staff Wang / Staff Li / Staff Chen"; plant profile links point to public government introduction pages.
- This repo contains no keys, passwords, or personal data; Supabase connection information is entered by the user on the system settings page and stored only in local `data/` and the browser.
- AI judgments, risk scores, and ROI are demonstration outputs of front-end rules/trial models; actual operational decisions should be verified and judged by professionals.

## License

MIT License, Copyright (c) 2026 HHHuang. See [LICENSE](LICENSE).

## Memory allocator

The global allocator is [mimalloc](https://github.com/microsoft/mimalloc) (feature
`mimalloc`, enabled by default); build with
`cargo build --release --no-default-features` to return to the system allocator. For
small services, setting `MIMALLOC_ARENA_EAGER_COMMIT=0` is recommended to lower idle RSS.

## AI Agent / Skill / MCP

**繁體中文：** 本 repo 附 [SKILL.md](SKILL.md)（供 AI agent 判斷何時使用本工具、
如何啟動與呼叫）、[docs/API.md](docs/API.md)（依實際路由盤點的 HTTP API）與
[mcp/README.md](mcp/README.md)（**未內建 MCP server**，僅提供建議 tool 映射與
HTTP-to-MCP wrapper 設定範例）。服務預設綁定 `127.0.0.1:8891`、無登入驗證，
請勿直接暴露到區域網路或網際網路；寫入/刪除類操作應先經使用者確認。

**English:** This repo includes [SKILL.md](SKILL.md) (when an AI agent should
use this tool, how to start and call it), [docs/API.md](docs/API.md) (the
HTTP API as inventoried from the actual routes), and
[mcp/README.md](mcp/README.md) (**no MCP server is bundled** — only a
suggested tool mapping and an HTTP-to-MCP wrapper configuration example).
The service binds `127.0.0.1:8891` by default with no login authentication;
do not expose it directly to a LAN or the internet, and confirm with the user
before any write/delete operation.

## Telegram query & push example

Telegram query & push example: [`telegram/`](telegram/) contains a standard-library Python bot (command queries plus `/subscribe` subscription pushes with dedup); token via environment only, chat-ID allow-list — see [telegram/README.md](telegram/README.md).

<!-- related-projects -->
## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：本機服務可離線啟動，但前端 CDN 資源與地圖圖磚需連網，離線時地圖可能空白、部分前端功能不可用；上游即時資料亦需連線至官方來源，斷網或來源失敗時資料無法更新、可能缺漏或過期，不得視為即時狀態或安全結論（無法判讀不等於安全）。本套未提供 service worker 離線快取。
- English: The local service starts offline, but CDN assets and map tiles need connectivity, so offline the map may be blank and some front-end features unavailable; upstream realtime data also requires reaching the official sources, and when the network or a source fails the data cannot update and may be missing or stale — never treat it as live state or a safety conclusion (cannot-judge is not safe). No service-worker offline cache is provided.

## Batch A flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套為 GIS 相關，PMTiles 單檔圖磚尚未整合，明示 cannot_judge 不假造，既有圖層維持原狀。
- 離線行為：本機服務（127.0.0.1:8891）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png 存在，但為改版前擷取、本批未重拍，日夜主題外觀以實機為準（缺口如實）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。

## 污水廠質量平衡 MIT 模型 / Wastewater mass-balance MIT model

`tw-wastewater-mass-balance-mit` v0.1.0：各處理單元 BOD/COD/SS/TN/NH3-N/TP
質量平衡（kg/d，含 Sankey 連結）、放流水與使用者限值比對、氧需求/曝氣能耗/
碳排/污泥量，以及限值約束下 DO/SRT/缺氧比例節能優化。API：
`/api/mass-balance/info|simulate|optimize`；文件 `docs/MASS-BALANCE.md`、
benchmark `docs/BENCHMARK-MASS-BALANCE.md`。穩態簡化模型、合成預設係數，
非 ASM 動態模擬/設計計算/放流許可判定；缺資料回 `cannot_judge`，不代表達標。
