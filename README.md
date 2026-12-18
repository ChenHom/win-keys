# win-keys

小型 macOS 常駐工具，用 Windows 使用者熟悉的按鍵開啟 Finder、鎖定畫面，並直接指定要切換 Space 的螢幕。

目前已建立規格與 AEP 專案設定，已有[非作用中螢幕切換實驗](docs/design/space-poc/README.md)，尚未建立常駐程式。

依 [RM-1 開發順序](.project-roadmap/plans/RM-1.md)，先完成基本發布、服務管理與 Finder／鎖定快捷鍵，再做多螢幕 Space 切換與 CLI 螢幕編號查詢，最後加入 Agent Skill 支援。

1. 讀 [操作規格](docs/requirements.md)，確認哪些按鍵要攔截、哪些必須放行。
2. 依 [Rust P0 與驗收方式](docs/poc.md) 先測按鍵判斷，再測多螢幕切換與焦點。
3. 用 `aep doctor`、`aep check` 檢查專案設定。產品測試要等 Rust 專案建立後另行執行。

**維護提醒**：`.project-*` 目錄存放 AEP 的工作紀錄、規劃與專案規則。請勿自行搬移、刪除或直接修改內容。需要調整時，請先依 [AGENTS.md](AGENTS.md) 查閱對應的 AEP 程序。
