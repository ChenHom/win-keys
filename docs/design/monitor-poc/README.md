# 選擇螢幕時顯示編號

第二階段的獨立實驗。要驗證使用者能否在切換前看出目標，並一路按住左 Option 和數字完成切換。正式 CLI、Homebrew 服務和原始 [Space 實驗](../space-poc/README.md)都未修改。

CLI 可以查對排列，但每次切換前查表會中斷操作。參考 [BenQ Display Pilot 2 的 Desktop Partition](https://esupportdownload.benq.com/esupport/VERTICAL%20%26%20PROFESSIONAL%20DISPLAY/UserManual/Display%20Pilot%202/DP2UM_EN_251110094823.pdf#page=49) 在操作中出現提示的做法，只標出選中的螢幕，其他螢幕留給使用者繼續閱讀。大字 N 是從 1 起算的快捷鍵編號，與系統 Display ID 和 Space ID 分開。

## 重跑

從專案根目錄執行。需要 macOS、Rust 和 Xcode Command Line Tools。

```sh
./docs/design/monitor-poc/build.sh
./docs/design/monitor-poc/run preview
```

預覽時保持滑鼠不動，讓一般視窗在前景。各螢幕依序顯示一秒。預覽不安裝鍵盤監聽器，模擬的方向鍵只進入記憶體佇列，不移動游標或送鍵。若移動滑鼠或切換視窗，檢查可能失敗。

### 實際切換

1. 先停止其他 win-keys 和舊快捷鍵實驗。確認顯示器使用獨立 Spaces，目標螢幕有相鄰桌面，系統 Control + ←／→ 可用。
2. 在 System Settings → Privacy & Security → Accessibility 加入建置時印出的 `WinKeysMonitor.app`。只授權這個實驗 App。重新建置後可能需要移除再加入。
3. 執行 `./docs/design/monitor-poc/run check`，確認 `post=1`。再執行 `./docs/design/monitor-poc/run once`，限時 90 秒。測試期間放開滑鼠。
4. 按住左 Option + 1，只有第一台中央應出現 1。放開 1，編號應消失，游標、焦點及 Space 都不變。保持左 Option，改按住 2，確認第二台中央顯示 2。
5. 不放開兩鍵，按放 →，等動畫結束再按放 ←。確認只有第二台切換，編號在動畫和間隔中都持續可見。放開左 Option 再放 2，第一次放鍵時編號應立刻消失。確認游標回原位且輸入仍進入原視窗。完成這一組切換後程式會退出。重跑 `once` 測先放數字。
6. 測完從 Accessibility 移除測試 App。兩個模式都不會安裝服務。

## 實驗設計

沿用原實驗的 Rust 手勢判斷與送鍵程式。獨立的 AppKit 前端依 Quartz 座標排序，以同一台 NSScreen 的 AppKit frame 置中。使用[不啟用 App 的面板](https://developer.apple.com/documentation/appkit/nswindow/stylemask-swift.struct/nonactivatingpanel)，忽略滑鼠，設為[加入所有 Spaces](https://developer.apple.com/documentation/appkit/nswindow/collectionbehavior-swift.struct/canjoinallspaces)和[全螢幕輔助視窗](https://developer.apple.com/documentation/appkit/nswindow/collectionbehavior-swift.struct/fullscreenauxiliary)。按鍵處理只更新選擇，主執行緒每 20 ms 檢查是否需要顯示或隱藏。第一次方向鍵才啟動原切換程序。取消或顯示器配置改變時清除提示。

若動畫中提示消失或干擾焦點，保留 CLI 查詢並繼續調整實驗。待確認前不把這項行為列為正式版已支援。

## 驗證紀錄

2026-12-21，macOS 27.3 (26C62)，Apple Silicon，rustc 1.90.0，ad hoc 簽章。基準版本 `d2a53b2`。

- 雙螢幕預覽通過。兩次均得到 `visible=1 target=1 centered=1 sameWindow=1 cursorUnchanged=1`。這裡以原 App 最上層的一般視窗比對焦點，沒有檢查文字插入點。
- 模擬無效編號、額外修飾鍵、未選擇時的方向鍵、長按重複、放開數字、接按右再左及先放左 Option 通過。原型的 6 個 Rust 測試通過。
- 實機第一輪，使用者確認切換動畫期間編號持續可見，放開組合鍵後消失，游標與焦點體感正常。日誌顯示兩台都曾顯示和隱藏編號，實際進入切換的是 1，先送左再送右，放鍵後在第二次送鍵完成前即隱藏。結果為 `cancelled=0 cursorRestored=1 sameWindow=0`。與預定切換第 2 台的步驟有差異，原視窗比對也未通過，保留跨螢幕文字輸入焦點待驗。
- 實機第二輪，兩台反覆顯示及隱藏編號，未進入方向鍵切換，90 秒到期退出。這輪未移動游標，因此無須還原。實驗的 90 秒上限與首次切換完成後退出只適用於 `once`。
- 待測先放數字結束實際切換、全螢幕 App、三螢幕和熱插拔。送鍵成功本身不能證明畫面已切換。
