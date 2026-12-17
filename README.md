# win-keys

小型 macOS 常駐工具，用 Windows 使用者熟悉的按鍵開啟 Finder、鎖定畫面，並直接指定要切換 Space 的螢幕。

目前已建立規格與 AEP 專案設定，尚無 Rust 程式或實機結果。下一步直接以 Rust 驗證 P0，跳過 Hammerspoon。

1. 讀 [操作規格](docs/requirements.md)，確認哪些按鍵要攔截、哪些必須放行。
2. 依 [Rust P0 與驗收方式](docs/poc.md) 先測按鍵判斷，再測多螢幕切換與焦點。
3. 用 `aep doctor`、`aep check` 檢查專案設定。產品測試要等 Rust 專案建立後另行執行。
