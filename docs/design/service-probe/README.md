# S-2 單檔服務授權實驗

[ADR-1](../../../.project-roadmap/decisions/ADR-1.md) 要確認的一件事，是使用者只授權裸執行檔時，由 Homebrew 啟動的服務能否主動攔截與送鍵。使用 Terminal 未獲輔助使用權限的 Apple Silicon Mac 測試帳號。不要為了通過測試而授權 Terminal 或關閉安全輸入。

## 測試邊界

- `doctor` 顯示這次程序的實體路徑、輔助使用與送鍵預檢結果。缺少任一權限就回傳 1。參數錯誤回傳 2。
- `run` 在前景建立主動 session event tap，放行全部實體按鍵。此開發版沒有 Finder 或鎖定動作。
- `run --probe` 額外在啟動時送出一組無修飾鍵的 F20。只有來源 PID、測試標記和鍵碼都符合才攔截。必須在兩秒內依序攔回按下和放開才會印出 `probe=passed`，之後一律放行。不記錄輸入內容。
- 請先離開密碼欄，確認 F20 不會觸發其他自訂動作。若攔截失效，F20 可能送到前景程式。偵測到 Secure Input 時略過送鍵並報錯。服務預檢失敗、無法建立攔截、攔截被停用、順序錯誤或逾時都會結束並回傳 1。

## 建置與安裝

從候選 worktree 根目錄執行。自動測試只在程序內建立 Quartz 事件，沒有對系統送鍵。

```sh
git rev-parse HEAD
sw_vers
uname -m
rustc -V
cargo test --locked --offline
cargo build --release --locked --offline
mkdir -p target/service-probe
cp target/release/win-keys target/service-probe/win-keys
codesign --force --sign - --identifier local.win-keys.probe target/service-probe/win-keys
codesign --verify --strict target/service-probe/win-keys
shasum -a 256 target/service-probe/win-keys
```

正式 Formula 只在 `andrew0928/homebrew-tools` 維護。實驗使用專案外、無遠端的臨時 tap `local/win-keys-probe`。如果已經有同名 tap、套件、服務、日誌或 `win-keys` 指令，先確認歸屬，避免覆蓋。測試用 Formula 名為 `win-keys-probe`，來源是只含上述已簽章檔案的本機 tar.gz，核對 SHA-256 後以 `bin.install "win-keys"` 安裝。服務直接執行 `opt_bin/"win-keys", "run", "--probe"`，設定 `keep_alive false` 和 `error_log_path var/"log/win-keys-probe.log"`。正式服務只用 `run`。

```sh
brew install local/win-keys-probe/win-keys-probe
exe="$(brew --prefix win-keys-probe)/bin/win-keys"
realpath "$exe"
cmp target/service-probe/win-keys "$exe"
codesign --verify --strict "$exe"
"$exe" --version
"$exe" doctor
```

## 用服務本身驗收

每輪啟動前記下目前日誌行數，只看該輪的新 PID 與輸出。使用一般帳號，執行 `run` 後等待至少兩秒。

```sh
log="$(brew --prefix)/var/log/win-keys-probe.log"
brew services run win-keys-probe
sleep 3
brew services info win-keys-probe
tail -n 5 "$log"
brew services stop win-keys-probe
brew services info win-keys-probe
```

1. 未授權時應有權限提示。用安裝目錄下 plist 的 Label 查詢 `launchctl print gui/$(id -u)/<Label>`，確認僅啟動一次且結束碼為 1。停止後應已卸載。
2. 由使用者在「系統設定 → 隱私權與安全性 → 輔助使用」只授權 `realpath` 列出的 win-keys。重跑上面的步驟，確認這次服務的路徑、PID、`probe=passed` 與 `tap=active` 一致。只有程序存活或預檢通過都不足以驗收。
3. 停止後確認原 PID 已消失，再啟動應以另一個 PID 重現成功。檢查 `~/Library/LaunchAgents` 沒有新增登入啟動項目。記錄環境、執行檔雜湊與實測結果。若無法單獨授權，保留失敗結果，先回報再討論替代方案。

## 清理

停止測試服務後請使用者移除這次的輔助使用授權。僅清除本次實驗建立的資源。

```sh
brew uninstall win-keys-probe
brew untrust --formula local/win-keys-probe/win-keys-probe
brew untap local/win-keys-probe
```

確認服務、指令與臨時 tap 已消失。移除本次測試日誌與快取，不動其他 Formula。依[完整驗收計畫](../../poc.md) 另行驗收正式安裝、升級、Finder 和鎖定。
