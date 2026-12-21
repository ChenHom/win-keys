# 重跑 win-keys 的兩個開發實驗

在完整 Git 副本的根目錄執行下列指令。開發環境是 Apple Silicon Mac、Xcode Command Line Tools、Python 3 和 Rust 1.93.1。重跑工具會先使用本機已安裝的該版 Rust，找不到時使用 PATH 中的 Cargo 和 rustc。

| 目的 | 指令 | 結果 |
| --- | --- | --- |
| S-3 測試按鍵 | `./docs/design/replay/poc keys` | 開啟前景計數視窗。沒有全域監聽，不會要求輔助使用權限。 |
| S-1 確認權限 | `./docs/design/replay/poc spaces` | 印出 App 路徑及權限狀態，檢查後結束。 |
| S-1 實際切換 | `./docs/design/replay/poc spaces --once` | 等待一輪實體快捷鍵，會移動游標並送出 Control 加方向鍵。 |
| 只準備 App | `./docs/design/replay/poc build` | 建置缺少的 App 並核對簽章，兩個都不會啟動。 |

**先停止正在執行的正式版。** 若用 Homebrew 啟動，執行 `brew services stop win-keys`。前景執行的 `win-keys run` 可按 Control + C 停止。否則正式版可能先攔截 ⌥L 並真的鎖定。重跑工具檢查同帳號的程序，不會替你停止服務、安裝套件或改變授權。

## S-3　原本的「試按快捷鍵」視窗

看到「● 可以測試」後，按住左或右 Option，按放 E 兩次，再按放 L 一次。預期開啟 Finder 顯示 2 次，鎖定螢幕顯示 1 次。長按字母只算一次，多按 Shift 時應顯示放行。「重新計數」會歸零。按 Esc 結束。切到其他 App 後，點回視窗再繼續。

[剛啟動的畫面](../../images/s3-initial.png) · [兩次 E、一次 L 的示範圖](../../images/s3-demo.png)

![S-3 試按快捷鍵視窗，Option 加 E 共兩次，Option 加 L 共一次](../../images/s3-demo.png)

**文章圖說建議**　2026-12-21 用 12 月 19 日實驗的原始碼重跑 S-3。圖中計數由測試事件直接送入該視窗產生，沒有開啟 Finder 或鎖定 Mac。當日手動測試通過的紀錄另見 [S-3 驗收](../../../.project-ledger/events/event-18f29b226fd11d10-32a3-1.yaml)。

原視窗是 2026-12-19 16:35（UTC+8）在暫存目錄建置的 `WinKeysTest.app`，16:39 再啟動一次。視窗保留當時的版本字樣 `c4a8c7b`，它對應整理後的歷史提交 `ce224665946b`。該次 Git 提交保存了按鍵邏輯與測試。以下四份實驗檔案取自當時的建置及檢查指令，於本次補入版本控制。

- [視窗原始樣板](s3/test.m.in)與 [App 設定](s3/Info.plist)
- [Rust 接口](s3/matcher.rs)與[當時的接口測試](s3/check.c)

編譯副本略過寫入舊暫存目錄的兩行就緒通知。視窗文字、尺寸、控制項和按鍵處理都沿用原始程式。同一環境下，含就緒通知及省略通知的兩版各自擷取初始和示範畫面，兩組 PNG 分別逐位元組相同。這兩張圖使用標準 sRGB，僅含視窗本身。另行截圖時也請檢查色彩描述檔是否帶有裝置名稱。

## S-1　指定螢幕切換 Space

這是 [POC 4 的實體快捷鍵實驗](../space-poc/README.md#poc-4-實體快捷鍵)。`WinKeysHotkeyTest.app` 在背景執行，沒有計數視窗。直接雙擊只會查詢狀態。請用上方有 `--once` 的指令開始一輪。

1. 先執行 `./docs/design/replay/poc spaces`，複製印出的 App 路徑。若尚未授權，請在「系統設定 → 隱私權與安全性 → 輔助使用」按 ＋、⌘⇧G，貼上路徑，只授權這個 `WinKeysHotkeyTest.app`。Terminal 不需要授權。重跑相同指令確認。
2. 確認目標螢幕有相鄰桌面，且 macOS 原生 Control 加方向鍵可切換。螢幕由左至右編號，相同水平起點時由上至下，從 1 起算。1、2、3 各代表一個螢幕，只按其中一個。沒有對應螢幕的數字不會啟動切換。
3. 執行 `./docs/design/replay/poc spaces --once`。在 45 秒內按住**左 Option**，再按住目標螢幕的數字。每按放一次 ← 或 → 送一次切換，可以接連按。放開數字或左 Option 即結束本輪。途中不要移動滑鼠或拖曳。
4. 待切換完成，觀察實際頁面、游標是否回到原位及能否在原視窗續打。結束後才會列印結果。核對 `posted=1`、`cancelled=0`、`cursorRestored=1`、`sameWindow=1`。送鍵成功無法單獨證實畫面已換頁。若要再拍一輪，重新執行帶 `--once` 的指令。
5. 使用完畢，從輔助使用清單移除這個測試 App。重建或更換簽章後若授權失效，請先按 − 再重新加入。工具只顯示測試結果，不輸出螢幕型號、排列、解析度、座標或程序編號。

## 可重現的範圍

[重跑工具](poc)透過 Git 檔案物件編號取出當時的版本。S-1 使用 `51ad36a1ac2f` 中原有的 Rust 和 Objective-C 實驗，S-3 使用 `ce224665946b` 的 Cargo 設定、按鍵判斷程式和測試。即使之後正式版有修改，這些檔案仍來自當時的提交。GitHub 的原始碼 ZIP 或淺層 clone 可能缺少歷史物件，請保留完整 Git 副本或 bundle。

第一次建置會執行 S-1 的 6 項離線測試、S-3 的 10 項按鍵測試及接口檢查。兩個 App 在本機使用 ad hoc 簽章。建置路徑與連結選項已調整，未封存當時的執行檔。工具優先沿用 `target/poc/` 內已建好的 App。若該目錄被 `cargo clean` 清除，可再執行 `build`。正式版服務與 Homebrew 套件不含這兩個實驗。

2026-12-21 在 macOS 27.2.1、Rust 1.93.1 和 Apple Clang 21.0.0 上，兩個乾淨目錄建置的同名 App 內容完全一致。已確認 S-3 重複按鍵、放行、計數及歸零。S-1 確認無授權時回報正確，這次沒有送出切換按鍵。實體換頁結果見 [2026-12-17 實驗紀錄](../space-poc/README.md#poc-4-實測結果2026-12-17-18401841)。
