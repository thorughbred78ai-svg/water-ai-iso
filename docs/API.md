# API 說明 / API Reference — water-ai-iso

依 `src/main.rs` 實際路由盤點（axum）。僅綁定 `127.0.0.1`，埠號由 `PORT`
控制（預設 8891），無登入驗證。狀態存於 `$DATA_DIR/{key}.json`
（預設 `data/`），檔案內容為 `{"key": ..., "value": "<原始字串>"}`。
後端僅做 key-value 持久化；營運、AI、報表邏輯皆在前端，無對應 API。

## 端點 / Endpoints

| 方法 | 路徑 | 說明 | 回應 |
|---|---|---|---|
| GET | `/` | 內嵌前端頁面 | HTML |
| GET | `/healthz` | 健康檢查 | `200` 文字 `ok` |
| GET | `/api/state` | 全部狀態（前端啟動還原用） | JSON 物件：key → 字串值 |
| GET | `/api/state/{key}` | 單一 key 原始字串值 | `200` text/plain；不存在 `404` |
| PUT | `/api/state/{key}` | 寫入單一 key（本文為原始 UTF-8 字串，原子寫入） | `204` |
| DELETE | `/api/state/{key}` | 刪除單一 key（不存在亦回成功） | `204` |
| GET | 其他未定義路徑 | SPA fallback，回前端頁面 | HTML |

## key 規則與錯誤 / Key rules & errors

- `key` 僅允許英數字、底線、連字號，長度 1–128；不合回 `400 invalid key`。
- PUT 本文上限 10MB，超過回 `413`；本文非 UTF-8 回 `400`。
- GET 單一 key 時狀態檔損壞回 `500 corrupt state file`。
- 狀態值為不透明字串（前端多存 JSON 字串，key 多為 `wai_*` 前綴）；
  agent 修改前應先讀原值、解析後保留未知欄位再寫回。
- 狀態可能含使用者輸入的 Supabase 連線設定，呈現時須遮罩、不得記錄。

## 範例 / Examples

```sh
curl http://127.0.0.1:8891/healthz
curl http://127.0.0.1:8891/api/state            # 含設定值，呈現前遮罩
curl http://127.0.0.1:8891/api/state/wai_example_key
# 寫入/刪除前先備份原值並經使用者確認
curl -X PUT --data-binary '{"example":true}' \
  http://127.0.0.1:8891/api/state/wai_example_key
curl -X DELETE http://127.0.0.1:8891/api/state/wai_example_key
```

English: axum service bound to `127.0.0.1:$PORT` (default 8891), no login.
The API is exactly the table above: health, whole-state listing, and
per-key `GET/PUT/DELETE` of opaque UTF-8 string values (10MB cap, keys
restricted to `[A-Za-z0-9_-]{1,128}`); unknown GET paths fall back to the
frontend. There is no backend operations/AI/report API. Redact
user-entered settings in state values and confirm before writing or
deleting keys.

## 污水廠質量平衡 / Wastewater mass balance (tw-wastewater-mass-balance-mit)

| 方法 | 路徑 | 說明 | 回應 |
|---|---|---|---|
| GET | `/api/mass-balance/info` | 模型說明、限制、合成範例 | JSON |
| POST | `/api/mass-balance/simulate` | 各單元質量平衡、放流水/限值、能耗/碳排/污泥 | JSON；缺關鍵進流 `422 cannot_judge` |
| POST | `/api/mass-balance/optimize` | 限值約束下 DO/SRT/缺氧節能搜尋 | JSON；無 limits `422 cannot_judge` |

詳見 `docs/MASS-BALANCE.md` 與 `docs/BENCHMARK-MASS-BALANCE.md`。
穩態簡化模型，非設計計算/放流許可判定；cannot_judge 不代表達標。
