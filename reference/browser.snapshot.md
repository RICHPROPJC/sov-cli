# name: browser.snapshot
# purpose: 擷取瀏覽器頁面狀態（截圖／DOM／座標等，依實作而定）
# when_to_use: Agent 需要「看見」頁面，或為後續 `browser act` 準備座標時。
# required_inputs: {"url": "string (optional)"}
# returns: 依實作而定；命令列介面已暴露 `browser snapshot [--url ...]`。
# example: `sov-cli browser snapshot`
# status: 命令已註冊，dispatch 目前回傳 stub（`other_namespace_placeholder`），尚未驅動真實瀏覽器。
# do_not_use_when: 只要純文字內容時，優先考慮 `web extract`。
