# Homebrew 服務

- 遇到 untrusted tap、首次授權或排錯直接執行 `win-keys --skill accessibility`。
- 查詢用 `brew services info win-keys`。單一帳號只可啟動一份，前景 run 或測試用 run --probe 也會占用名額。
- 本次登入啟動用 `brew services run win-keys`，下次登入再執行一次。停止用 `brew services stop win-keys`。前景版在原終端按 Control + C。
- 升級先 stop，再依序執行 `brew update`、`brew upgrade andrew0928/tools/win-keys`，讀取 `win-keys --skill accessibility` 引導新版授權、啟動及實測。
- 使用者要求移除時，先停止服務，再開啟「系統設定 → 隱私權與安全性 → 輔助使用」，請本人確認並以 − 移除對應授權，最後執行 `brew uninstall andrew0928/tools/win-keys`。確認原快捷鍵已恢復。保留其他工具共用的 tap。
