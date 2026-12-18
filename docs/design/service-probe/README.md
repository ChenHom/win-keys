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
2. 在「系統設定 → 隱私權與安全性」開啟輔助使用權限清單。這台 macOS 27.2.1 英文介面的頁面名稱是 **Device Control and Data Access**。若清單沒有 win-keys，按「＋」，以 ⌘⇧G 前往 `realpath` 所列的檔案，選取它並打開開關。只授權測試用的 win-keys。重跑上面的步驟，確認這次服務的路徑、PID、`probe=passed` 與 `tap=active` 一致。只有程序存活或預檢通過都不足以驗收。
3. 停止後確認原 PID 已消失，再啟動應以另一個 PID 重現成功。檢查 `~/Library/LaunchAgents` 沒有新增登入啟動項目。記錄環境、執行檔雜湊與實測結果。若無法單獨授權，保留失敗結果，先回報再討論替代方案。

## 清理

停止測試服務後，在同一設定頁選取 win-keys，按「−」移除這次的輔助使用授權。僅清除本次實驗建立的資源。

```sh
brew uninstall win-keys-probe
brew untrust --formula local/win-keys-probe/win-keys-probe
brew untap local/win-keys-probe
```

確認服務、指令與臨時 tap 已消失。移除本次測試日誌與快取，不動其他 Formula。依[完整驗收計畫](../../poc.md) 另行驗收正式安裝、升級、Finder 和鎖定。

## 2026-12-19 實測結果

**單檔服務授權通過。** 使用者確認 Terminal 未獲授權。只開啟測試執行檔的權限後，Homebrew 啟動的服務兩次都成功攔回自己送出的 F20 按下和放開，且停止後可重新啟動。

- 測試版本為 `462517b00e482058879a9e63b1b35c88a48c7a09`，win-keys 0.1.0-dev，Rust 1.93.1。macOS 27.2.1 (26B131)，arm64，Homebrew 7.0.21-166-g45fabad。
- 安裝路徑為 `/opt/homebrew/Cellar/win-keys-probe/0.1.0-dev/bin/win-keys`，服務標籤為 `sh.brew.win-keys-probe`。已核對 ad hoc 簽章、安裝前後位元組一致，319,024 bytes，SHA-256 為 `9e9677aa3ae88c94cce1afdb6b8e9f4418102d67a361190e0c4cd0e2bab358c8`。

| 操作 | 觀察 |
| --- | --- |
| 尚未開啟權限 | PID 16574 顯示 `accessibility=false post=false` 與授權提示。launchd 顯示 `runs = 1`、`last exit code = 1`。之後兩次嘗試（17518、18072）仍遭拒，未送鍵。 |
| 確認設定頁開關已開啟後執行 | PID 20621 顯示 `accessibility=true post=true`、`probe=passed down+up intercepted`、`tap=active mode=pass-through`。此時同一路徑的前景 doctor 仍回傳 1，顯示 `service=untested`。 |
| 停止 | `Running: false`、`Loaded: false`，程序消失。 |
| 再次執行 | PID 21342 再次攔回兩個事件。兩輪的 macOS 權限日誌都將授權對象列為上述實體路徑。兩次上層 PID 都是 1，均未新增登入啟動檔。 |
| 資源抽樣 | 各有一個程序，啟動後 11 秒及 5 秒分別觀察到 RSS 14,624 KiB 和 14,640 KiB，CPU 均為 0.0%。高於先前 10 MB 記憶體參考值，尚未量測完整快捷鍵版本的長時間用量。 |

這次只測試服務和自身合成的按鍵。未測實體快捷鍵、Finder、鎖定、升級或正式 Formula。事件測試不涉及螢幕排列或實體鍵盤配置。

測後已確認服務停止、原 PID 消失，使用者回報已移除測試授權。已移除測試套件、臨時 tap、Homebrew 對測試 Formula 的信任紀錄、快取與日誌，確認 `win-keys` 指令消失且 `andrew0928/tools` 工作目錄未變更。

在本機 develop 合併後，從不同工作目錄重建相同原始碼並套用相同 ad hoc 簽章指令，SHA-256 變為 `662c926ba9e8d2a5f60888da0d067676784cf2716700aa1cebb6f1af0da08774`。逐位元組核對後，差異僅在 Mach-O 的 LC_UUID 與簽章中第一頁的 SHA-256。S-5 應直接以實際發布檔安裝驗收，並記錄升級後是否必須重新授權。
