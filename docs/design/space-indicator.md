# S-16 精簡版 Mission Control 空間列

按住左 Option + N，顯示該螢幕的 Control + ↑（Mission Control）空間列縮影。依原順序每個 Space 一格，包含目前所在格。用編號與空框表達位置，不開啟 Mission Control 或擷取視窗內容。例如第一台螢幕有三個 Space，左右各有一個時，顯示 `□ [1] □`，按 → 可往右切一格。[1] 固定在第一台螢幕中央，數字沿用 `win-keys monitors` 的快捷鍵編號。空框只描述該螢幕上的其他 Space。

## 方向鍵與顯示驗收

Andrew 確認每個空框代表沿該方向還能切換一步。同一側最多只畫一格會看不出剩餘步數。若目標螢幕的空間列共有 M 個 Space，目前位於從左起第 i 個，左邊畫 i − 1 格，右邊畫 M − i 格。

```text
起始第 1 格          [1] □ □ □ □
按 → 到第 2 格     □ [1] □ □ □
按 → 到第 3 格   □ □ [1] □ □
按 ← 回第 2 格     □ [1] □ □ □
按 ← 回第 1 格       [1] □ □ □ □
```

按住左 Option + 1，依 Mission Control 從左到右的順序驗收。按 → 送 Control + →，前往右邊下一個 Space，左側多一框、右側少一框。按 ← 送 Control + ←，前往左邊上一個 Space，左側少一框、右側多一框。中央 [1] 固定，始終代表螢幕 1。

在第一格按 ← 或最後一格按 → 時，若系統未切換就維持原樣，不繞回另一端。只有一個 Space 時只顯示 [1]。

按住左 Option 和數字期間，方向鍵放開後仍顯示。以目標螢幕實際完成的切換更新方框，邊界、延遲或切換失敗時不可根據送鍵次數提前移動。放開左 Option 或數字即移除整組提示。提示不搶焦點。自 S-11 起，預覽時依需要暫移游標。

## 可行性與驗收

- [既有實驗](space-poc/README.md)透過 SkyLight 讀過清單和目前的 Space。正式版仍需評估相容性。[獨立 Spaces 設定](https://developer.apple.com/documentation/appkit/nsscreen/screenshaveseparatespaces)及[切換通知](https://developer.apple.com/documentation/appkit/nsworkspace/activespacedidchangenotification)本身不足以算出左右格數。優先做唯讀驗證，不改變原生切換方式。
- 以 Control + ↑ 目視核對該螢幕的總格數、順序和目前位置，新增或刪除 Space 後再核對一次。比對左右邊界、僅一個 Space、全螢幕 App、不同螢幕各有不同數量、快速連按，以及從觸控板切換或在 Mission Control 重排後的結果。以實際可用方向鍵到達的順序為準。
- 編號先顯示，查詢不得阻塞快捷鍵。資料無法確認時保留原編號，清掉舊框。切換目標、放鍵或拔插螢幕後，遲到的結果不得重新顯示。

## v0.3.1 實作與驗證

用動態載入的 SkyLight 做唯讀查詢，按住時每 120 ms 最多一個在途請求，放鍵或重選時丟棄舊回覆。兩台螢幕都已驗證讀取、格數、置中與隱藏。離線測試另涵蓋順序、全螢幕類型、缺值及重複項。實際切換、重排、全螢幕與跨機驗收仍待進行。

```sh
mkdir -p target
clang -Wall -Werror -fobjc-arc -framework AppKit tests/space-row.m -o target/row
target/row --live
clang -Wall -Werror -fobjc-arc -framework AppKit -framework QuartzCore -framework CoreGraphics tests/badge.m -o target/badge-test
target/badge-test
```

## S-21 等大方框

編號框與每個 Space 空框共用 56 × 56 點的尺寸，框距 14 點。當螢幕寬度不足，框、間距與數字一起縮放。中央保留較深的底色和螢幕編號。上方的 badge-test 會檢查單格、左右邊界、對稱排列、窄螢幕多格和實際螢幕的尺寸與置中。

2026-12-22，Andrew 使用本機 S-21 測試版（`45ce6d6`）實機驗收通過。中央編號框與相鄰 Space 框等大，切換時編號保持置中，放鍵後留在切換後的桌面。S-21 結案。

## S-23 指定螢幕定位與三倍方框

錄影顯示同一台螢幕先後出現 1、2 及各自的空間列。新程序未重現最初的錯位。測試把面板移離中心後，舊版在格數不變時不會修正位置。跨螢幕選擇現在會為目標建立面板，定位依當下 Quartz 螢幕範圍換算為 AppKit 座標。沿用每 120 ms 的檢查，位置偏移時即使格數相同也重新置中。方框預設 168 × 168 點，保留 14 點間距，寬高不足時等比例縮小。

2026-12-22，macOS 27.3 雙螢幕。上述 badge-test 透過 Window Server 比對視窗中心與目標中心，驗證快速重選 1 → 2 → 1、模擬移位復原、放鍵隱藏與縮放。測試只顯示獨立面板，未送按鍵。長時間服務與實體快捷鍵仍待複測。

## S-24 每次選擇獨立建立提示面板

每次左 Option 加有效數字建立一個 NSPanel。持續按住期間沿用面板，放開任一鍵、取消、切換目標或配置改變時關閉並解除持有。即使相鄰兩次選擇同一台，也依按下序號區分。badge-test 另驗證同一次操作復位時維持原物件、結束後清除面板與計時器，以及重新選擇同台時建立新面板。

2026-12-22，macOS 27.3，Apple Silicon。比較 S-23 與 S-24，同一台螢幕連續呼叫 win_keys_badge 顯示與關閉，量測版將 alphaValue 設為 0 避免閃爍。略過前 6 輪，各取 100 輪。顯示呼叫中位數由 0.41 ms 變為 3.13 ms，重建版 p95 為 4.64 ms。關閉中位數 0.50 ms。首次顯示各約 21 ms。最後一次關閉後執行主迴圈 200 ms，弱引用觀察到的存活面板從 1 變成 0。這是同步呼叫耗時，未量測實際上屏、Space 動畫或總記憶體。
