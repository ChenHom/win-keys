# Option + E 每次新增一個 Finder 視窗

2026-12-19，Andrew 試用 S-4 初版後確認「只放開 E 沒放開 opt，再按第二次 E 開第二個 finder」。[ADR-2](../../.project-roadmap/decisions/ADR-2.md) 與 [C-5](../../.project-ledger/changes/C-5/specs/finder-windows/spec.md) 把這項操作加入 S-4。

驗收時從 N 個視窗開始。一直按住 Option，E 的每次獨立按下都新增一個可見視窗，兩次後有 N+2 個。第一個視窗要立刻開啟，不等待第二次按鍵。N 可以是零。每次都使用 Finder 設定的「開啟新 Finder 視窗時顯示」。

## 選擇系統動作

在 Apple Silicon macOS 27.2.1、ABC 鍵盤配置下，原型只比對 Finder 的可見一般視窗編號和數量，沒有讀取標題或檔案內容。

| 操作 | 兩次要求的觀察 | 結論 |
| --- | --- | --- |
| 啟用 Finder.app | 3 → 3 → 3，Finder 到前景 | 適用於切回視窗，無法保證新增。 |
| [指定根目錄開啟檔案檢視器](https://developer.apple.com/documentation/appkit/nsworkspace/selectfile%28_%3Ainfileviewerrootedatpath%3A%29) | 0 → 1 → 1，兩次 API 都報成功 | 相同路徑可能重用既有視窗。 |
| 只送給系統 Finder 的 [Command + N](https://support.apple.com/zh-tw/guide/mac-help/mchlp1032/27/mac/27) | 1 → 2 → 3，舊視窗編號都保留，Finder 到前景 | 採用這個操作。另以實體按鍵驗收連按。 |

## 操作與驗證

| 概念 | 對這個快捷鍵的影響 | 驗收重點 |
| --- | --- | --- |
| [新增視窗](https://support.apple.com/zh-tw/guide/mac-help/mchlp1032/27/mac/27) | 每次命中執行 Finder 的新視窗命令。 | 有無既存視窗都測。 |
| [按下與放開](../../src/hotkeys.rs) | E 放開後即可再次觸發。 | 按住任一側 Option 不放。 |
| [按鍵自動重複](../../tests/hotkeys.rs) | 一直按著 E 視為同一次操作。 | 長按只新增一個。 |
| [視窗和分頁](https://support.apple.com/zh-tw/guide/mac-help/mchlp1032/27/mac/27) | 新分頁不增加獨立視窗數。 | 確認能分開移動兩個視窗。 |
| [預設位置](https://support.apple.com/zh-tw/guide/mac-help/mchlp2803/27/mac/27) | 由 Finder 決定起始位置。 | 與直接在 Finder 按 ⌘N 一致。 |
| [目標程序](../../src/macos.rs) | 對指定的 Finder PID 送鍵，前景可能在中途改變。 | 編輯器不收到 ⌘N 或字元。 |
| [修飾鍵](../../src/hotkeys.rs) | 原始事件只有 Option，送給 Finder 的 N 只帶 Command。 | 不改變使用者按住的 Option。 |
| [中斷](../../.project-ledger/changes/C-3/specs/hotkey-actions/spec.md) | 安全輸入、睡眠或失去權限使舊動作失效。 | 恢復後不補開視窗。 |

按鍵處理採用每次按下觸發的規則。滑鼠雙擊的時間門檻會讓第一次開窗等待，這裡不採用。視窗管理則區分啟用應用程式和建立新視窗，觀察前景程式名稱不足以驗收。這兩次新增都要生效，不能把相鄰要求合併成一次。
