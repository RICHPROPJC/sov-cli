# name: browser.snapshot
# purpose: 驅動無頭瀏覽器擷取網頁的截圖、DOM Tree、以及互動元件座標
# when_to_use: 當 Agent 需要「看見」畫面上發生什麼事，或者為後續的點擊準備確切 (x, y) 座標時。
# required_inputs: {"url": "string (optional, 若留空則截取當前活躍分頁)"}
# returns: {"img_path": "/tmp/snap_tmp.jpg", "dom_path": "/tmp/dom_tmp.json", "viewport": [1920, 1080]}
# example: `sov-cli browser snapshot --json`
# do_not_use_when: 如果只需要爬取純文字文章或新聞，請改用 `web.extract` 以避免浪費視覺化渲染資源。
