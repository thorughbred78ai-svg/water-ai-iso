# MCP 說明 / MCP Notes — water-ai-iso

## 繁體中文

**本 repo 未內建 MCP server。** 目前只有本機 HTTP 服務與網頁介面；下表是建議的
tool 映射，供自行以 HTTP-to-MCP wrapper（例如自寫 stdio MCP server 轉呼叫下列
HTTP 端點）實作時參考，並非已提供的功能。端點細節見 [docs/API.md](../docs/API.md)。

| 建議 tool | 對應 HTTP | 確認要求 |
|---|---|---|
| `health_check` | `GET /healthz` | 不需 |
| `list_state` | `GET /api/state` | 不需（回傳值須遮罩設定/金鑰類內容） |
| `get_state_value` | `GET /api/state/{key}` | 不需（同上遮罩） |
| `put_state_value` | `PUT /api/state/{key}` | **必須**（覆寫前先備份原值） |
| `delete_state_value` | `DELETE /api/state/{key}` | **必須** |

注意：後端僅 key-value 狀態持久化，營運/AI/報表邏輯在前端，wrapper 無法以
tool 直接查詢廠區營運資料或產生報表；tool 僅能讀寫前端狀態字串。狀態可能
含使用者輸入的 Supabase 連線設定，wrapper 回傳前必須遮罩。

### Wrapper 設定範例（示意，非內建）

以下 `your-http-to-mcp-wrapper` 為占位名稱，須換成你實際安裝/撰寫的 wrapper；
本 repo 不附帶該程式，也未驗證任何第三方 wrapper：

```json
{
  "mcpServers": {
    "water-ai-iso": {
      "command": "your-http-to-mcp-wrapper",
      "args": ["--base-url", "http://127.0.0.1:8891"],
      "env": { "SERVICE_BASE_URL": "http://127.0.0.1:8891" }
    }
  }
}
```

安全要求：wrapper 只能連 `127.0.0.1`；寫入/刪除/停止類 tool 必須先取得使用者
明確確認才執行；不得把本機服務直接暴露到區域網路或網際網路（服務本身無登入
驗證，見 SKILL.md 的限制說明）；回傳資料若含個資或使用者輸入的設定值，應遮罩
後再呈現，且不得寫入 log 或版控。

## English

**This repo does not bundle an MCP server.** It provides only a local HTTP
service and web UI. The table above is a suggested tool mapping for building
your own HTTP-to-MCP wrapper (e.g. a small stdio MCP server that calls the
HTTP endpoints); it is not a shipped feature. See
[docs/API.md](../docs/API.md) for endpoint details. The JSON block above is
an illustrative configuration only — `your-http-to-mcp-wrapper` is a
placeholder for a wrapper you install or write yourself; none is bundled or
verified here. Note: the backend is key-value persistence only; operations/AI/report logic lives in the frontend, so tools can only read/write frontend state strings, and must redact user-entered Supabase settings.
Safety: the wrapper must connect to `127.0.0.1` only; write/delete/stop
tools require explicit user confirmation before execution; never expose the
local service to a LAN or the internet (the service itself has no login
authentication — see the limits in SKILL.md); redact personal data or
user-entered settings in tool results and never write them to logs or version
control.

Creator: HHHuang · MIT License
