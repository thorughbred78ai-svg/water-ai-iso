# AI × ISO 水資源回收中心智慧管理平台（water-ai-iso）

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

以桃園市政府水務局轄下 12 座水資源回收中心為情境的智慧管理平台，
原為單檔 HTML，現改為 Rust（axum）單一服務：前端內嵌於 binary，
狀態由後端持久化至本機 `data/`，不再只依賴瀏覽器 localStorage。

## 功能

- **桃園市總覽**：跨廠區彙整、Leaflet 電子地圖（OpenStreetMap 底圖）、廠區分布與風險狀態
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
