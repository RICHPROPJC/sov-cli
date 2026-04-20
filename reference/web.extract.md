# name: web.extract
# purpose: 最強的網頁純化器，剝除所有 HTML 廣告與選單，回傳最乾淨的 Markdown
# when_to_use: 當你只需要讀取新聞、部落格、或純文字型內容，不需要點擊或看圖片時。
# required_inputs: {"url": "string"}
# returns: {"url": "...", "markdown": "..."}
# example: `sov-cli web extract --url "https://news.ycombinator.com" --json`
# do_not_use_when: 要操作網頁、輸入表單、看驗證碼圖片時（請改用 `browser.snapshot` + `browser.act`）。
