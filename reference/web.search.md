# name: web.search
# purpose: 依 query 回傳網頁搜尋結果（JSON）
# when_to_use: Agent 需要外部查詢結果、並以 CLI JSON 接到下游時。
# required_inputs: {"query": "string"}
# returns: {"results": [{"title": "...", "url": "...", "snippet": "..."}], "original_query": "..."}
# example: `sov-cli web search --query "MiniMax NVFP4 vs Qwen3.5"`
# status: 目前回傳 stub 資料；`original_query` 會帶入實際 query。
# do_not_use_when: 本機檔案搜尋請用 `local search`。
