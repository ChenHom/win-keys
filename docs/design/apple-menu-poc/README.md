# S-15 組合鍵展開 Apple 選單

使用者回報 cmux 和 Edge 攔截 Control + F2。保留單按 Option 的原生行為，先測試 Option + A 是否能直接展開 Apple 選單。此獨立實驗不更動 win-keys 服務，v0.3.0 已整合這項操作。

按鍵攔截器僅消耗符合條件的 A 按下、重複與放開。它不訂閱修飾鍵變化。測試期間左右 Option + A 原本輸入的特殊字元會被占用。使用 Accessibility 查詢前景 App 的選單列，核對首項角色及 Apple 標題，再以 [AXUIElementPerformAction](https://developer.apple.com/documentation/applicationservices/1462091-axuielementperformaction?language=objc) 要求展開。若目標不明或前景已改變就跳過，不發送 Control + F2、Return 或滑鼠事件。

## 重跑

在專案根目錄執行以下指令。重新建置可能使舊的測試授權失效。

```sh
app=$(./docs/design/apple-menu-poc/build.sh)
"$app/Contents/MacOS/WinKeysAppleMenu" --test
printf '%s\n' "$app"
```

在 System Settings → Privacy & Security → Accessibility 加入上面印出的 App。確認無其他相同實驗在執行後，啟動 180 秒的測試。

```sh
log=$(mktemp)
open -g -W --stderr "$log" "$app" --args --run
cat "$log"
```

1. 在 cmux 和 Edge 各按一次 Option + A。應展開左上角 Apple 選單，游標不動，前景不收到字元。用方向鍵移動選取，再按 Esc 關閉。
2. 長按只觸發一次。單按 Option、Option + 方向鍵及加入 Shift 的組合不應觸發。另測多螢幕與全螢幕隱藏選單列。
3. 測完移除 WinKeysAppleMenu 的測試授權，保留既有 win-keys 授權。

以實際畫面與鍵盤操作為準。AXPress 回傳碼不能單獨證明成功，逾時也不自動重試，以免再次觸發。

## 紀錄

2026-12-22，macOS 27.3 (26C62)，Apple Silicon，ad hoc 簽章。建置與本機按鍵判斷測試通過。未授權時直接退出。

授權後，以 `47812eb` 的獨立 POC 測試。Andrew 確認在 cmux 與 Edge 按 Option + A 都能展開 Apple 選單，可用方向鍵移動選項、Esc 關閉，單按 Option 不會觸發。日誌亦觀察到 `AXPress=0`。此路徑不依賴 Control + F2。

正式版沿用上述做法。全螢幕隱藏選單列、多螢幕及特殊字元衝突仍待驗證。
