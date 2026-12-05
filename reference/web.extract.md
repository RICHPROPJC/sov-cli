# name: web.extract
# purpose: 依 URL 取出頁面文字（預期為 markdown）
# when_to_use: 只要讀取某個 URL 的文字內容，不需要互動操作時。
# required_inputs: {"url": "string"}
# returns: {"url": "...", "markdown": "..."}
# example: `sov-cli web extract --url "https://example.com"`
# status: 目前回傳 stub markdown，不會真的抓取網頁。
# do_not_use_when: 需要點擊、填表或看畫面時，應走 `browser snapshot` / `browser act`（這兩支目前也是 stub）。
