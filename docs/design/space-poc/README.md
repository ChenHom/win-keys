# 非作用中螢幕的 Space 切換實驗

2026-12-17，macOS 27.3（26C62），Apple Silicon，SIP 開啟，Rust 1.90。雙螢幕。鍵盤配置未記錄。驗收以右側實際換頁、左側不動、游標還原及鍵盤仍輸入原視窗為準。

## 私有 API 探索

AppKit 公開的 [screensHaveSeparateSpaces](https://developer.apple.com/documentation/appkit/nsscreen/screenshaveseparatespaces) 可查設定，[activeSpaceDidChangeNotification](https://developer.apple.com/documentation/appkit/nsworkspace/activespacedidchangenotification) 可觀察變更。未在 AppKit 或 CoreGraphics 公開標頭找到指定顯示器切換的 API。

Rust 搭配 Objective-C 探針，透過 SkyLight 取得兩組 Space 清單。AppKit 回報 separate=false，與清單呈現的分組不一致。右側從全螢幕 101 切到一般桌面 107，間隔 1.2 秒切回。左側維持 6，前景 PID、作用中選單列和游標取樣不變。

- 只呼叫 SLSManagedDisplaySetCurrentSpace 時，右側 ID 如期往返，但 CGWindowListCopyWindowInfo 的右側可見一般層視窗數為 3 → 5 → 5。
- 加上 SLSShowSpaces 和 SLSHideSpaces 再測，三次都列出 101 的三個視窗及 107 的兩個視窗。約 30 秒後仍相同。無法確認畫面正常還原，未確認鍵盤焦點。

不採用私有 API 切換。優先驗證游標定位搭配 [macOS 原生快捷鍵](https://support.apple.com/guide/mac-help/mh14112/mac)。

## 單次原生快捷鍵實驗

在此目錄執行，無參數只查權限、螢幕與座標。只在游標位於左側、右側有下一頁、沒有按住修飾鍵或拖曳時測試。測試程式依游標位置做防護，無法自行辨識鍵盤焦點或 Space 邊界。

```sh
rustc native.rs -o /tmp/win-keys-space-poc
/tmp/win-keys-space-poc
# 若 post=false，可用 --request 觸發系統授權提示，重新查詢後再測。
/tmp/win-keys-space-poc 2 right
# 目視確認只有右側前進後才執行下一行
/tmp/win-keys-space-poc 2 left
```

暫移至目標中央，等待 180 ms，送出只有 Control 旗標的方向鍵，放鍵後約 440 ms 嘗試還原。若游標移動則放棄還原。延遲僅供實驗。未涵蓋實際按住 Option、連按、熱插拔和三螢幕。

初測 CGPreflightPostEventAccess 與 CGRequestPostEventAccess 均為 false。實機拒絕分支退出碼 2，未移動游標或送鍵。

## 獨立 App 權限檢查

在此目錄執行以下指令。每次建置產生新的臨時路徑與本機 ad hoc 簽章，後續測試沿用同一份 App。透過 Launch Services 啟動，以免把終端機當成授權對象。

```sh
app=$(sh build-app.sh)
open -n -W --stderr "${app%/*}/check.log" "$app" --args --request
cat "${app%/*}/check.log"
```

macOS 27.3 的 [System & App Protection Override](https://support.apple.com/en-us/149699) 完整授權頁會要求逐項確認所有風險。勿為此測試授予終端機完整控制。限定 App 的授權能否送出系統快捷鍵仍待驗證。

嘗試加入 Dock 後，清單未顯示 Dock，同一 App 再測仍為 post=false。無法確認系統是否接受該項授權。

若只驗證游標與實體快捷鍵，可用新版 CLI 執行 `/tmp/win-keys-space-poc 2 manual`。游標在左側時啟動，看到游標移到右側後手動按 Control + →，確認換頁後再按 Control + ←。程式不送鍵，12 秒後若游標仍在原定位置且沒有拖曳，嘗試還原。

### 2026-12-17 15:53 手動實測

程式只定位游標，使用者操作原生按鍵。按實體螢幕位置比對，觀測器的 target 標記會隨作用中螢幕改變。

| 時間 | 左側 Space | 右側 Space | 作用中選單列 | 前景 PID |
| --- | --- | --- | --- | --- |
| 開始 | 6 | 58 | 左 | 1297 |
| 約 3 秒 | 6 | 58 | 左 | 1297 |
| 約 7 秒 | 6 | 107 | 右 | 1303 |
| 結束 | 6 | 58 | 右 | 1275 |

右側可見視窗從 58 的三個換為 107 的兩個再回到原三個，左側視窗清單不變。CoreGraphics 游標從 原位置 移到右側中央後回到 原位置。最後觀測器退出碼 1，因游標回到非作用中的左側而未通過下一輪起始條件。指定螢幕換頁成立，前景未保持。尚未驗證自動送鍵和原視窗繼續輸入。

### 2026-12-17 16:06 單螢幕焦點還原

只偵測到一台螢幕。以獨立 Objective-C 探針測試公開 AppKit 介面，在此目錄執行以下指令。

```sh
clang -fobjc-arc -framework Cocoa focus.m -o /tmp/win-keys-focus
/tmp/win-keys-focus
```

原前景 PID 1297、最前方一般層視窗 108。探針 PID 37582 取得 key window 後，呼叫原 App 的 activateWithOptions:0。探針視窗仍開啟時，前景回到 1297，視窗仍是 108，探針失去 key window，退出碼 0。未要求新增權限。

此測試的探針本身擁有焦點。實際切換 Space 後，工具需從背景重新啟用原 App，仍需雙螢幕實測。視窗順序無法證明鍵盤輸入位置。下一輪只換一頁，還原後檢查右側停在新頁，並在左側原輸入區手動輸入確認。

### 2026-12-17 18:19 雙螢幕焦點還原

重接後左側 6，右側順序 101、189、58。手動送鍵，未使用自動送鍵。首次固定等待 12 秒時右側 58 → 189 → 58，因已回到起始頁而跳過啟用原 App。

第二輪在右側 189 穩定約 1 秒後，Rust 將游標從右側中央還原至 原位置。背景探針呼叫原 App 的 activateWithOptions:0，回傳 1。1.3 秒後選單列已回左側，同一程序仍讀到 VS Code 1303、視窗 84，檢查退出碼 5。約 9 秒後兩個新程序都讀到 cmux 1297，原 App 最前方一般層視窗為 108。左側維持 6，右側保留 189。使用者確認測試期間沒有點擊。這次觀察到無須點擊即可回到原前景 App，且原視窗編號相同。兩次取樣無法判定實際還原耗時，仍需確認鍵盤輸入是否回到原輸入區。

### POC 3 離線驗證（2026-12-17）

原 WinKeysPOC 簽章驗證通過，獨立啟動後仍為 post=false。依使用者選擇維持現有權限。以下測試不安裝事件監聽器，不呼叫 CGEventPost，不移動游標。

```sh
testdir=$(mktemp -d)
rustc -D warnings --test native.rs -o "$testdir/events" && "$testdir/events"
```

- 初版 native.rs 在記憶體建立左右方向鍵事件，讀回鍵碼、按下與放開順序及只有 Control 的旗標。修正版改驗完整四事件序列，見下方實測。
- gesture.rs 僅在測試建置載入。輸入已分類的按鍵和螢幕數量，檢查首次切換、連按、長按重複、提前放鍵、放鍵順序、取消及拔線。Restore 是預期動作，測試不實際切換焦點。
- 6 項測試通過。實體 Option 按住時系統是否接受合成事件、原 App 是否收到多餘按鍵、放鍵後能否直接續打仍待實測。

### POC 3 首次自動送鍵（2026-12-17 18:29）

使用者暫時授權先前建置的 WinKeysPOC，獨立執行讀回 post=true。左側 cmux（視窗 108）位於 6，右側位於 189。程式移動游標並記錄已送 Ctrl + →，約 5 秒後右側仍為 189，未抵達預期的 58。舊版在方向鍵放開事件仍附 Control 旗標，沒有獨立的 Control 放開事件。實測系統旗標為 0x20040000，舊版 idle() 條件阻止游標還原。另以保護條件確認游標仍在測試中心且未拖曳後還原至 原位置，後續讀回旗標 0x100，Control 已釋放。

修正版參考 [OpenLogi 的同類案例](https://github.com/AprilNEA/OpenLogi/issues/1653)，一次建立 Control 按下、方向鍵按下、方向鍵放開及 Control 放開四個事件。方向鍵附 NumericPad 和 SecondaryFn 旗標，最後清除 Control。送鍵後等待 950 ms，還原游標時檢查位置與滑鼠按鈕。6 項離線測試通過。新建的 ad hoc App 初次檢查為 post=false，不能沿用原 App 的測試結果。

### 授權身分與清單（2026-12-17）

使用者回報 WinKeysPOC 加入後從清單消失。兩份臨時建置雖同為 local.win-keys.space-poc，ad hoc 簽章 cdhash 不同，原版仍為 post=true，修正版為 false。清單顯示無法證明已撤銷。系統無法依暫存區的 bundle ID 找到 App（-10814），將舊版複製到使用者 Applications 並啟動後，經使用者同意只重設該 ID，兩份獨立啟動都讀回 false。未確認清單消失的原因。

現在 build-app.sh 產出 WinKeysArrowTest.app（local.win-keys.arrow-test）。實機測試用固定的 ~/Applications/WinKeysArrowTest.app，與舊版分開。確認授權時以 Launch Services 啟動同一份 App，無參數檢查 post，勿以 shell 直接執行 bundle 內的 binary 代替。授權後不覆寫或重建該副本。測試後應撤銷完整授權，再讀回 post=false。

### POC 3 自動送鍵雙向實測（2026-12-17 18:35）

固定路徑的 WinKeysArrowTest 出現在系統清單，使用者授權後 post=true。未按實體快捷鍵。兩次均由左側 cmux 視窗 108 開始，程式暫移游標後自動送鍵，游標還原後由外部測試探針呼叫原 App 的 activateWithOptions:0。

| 送鍵 | 左側 | 右側 | 結束時游標 | 前景 App 最前方一般層視窗 |
| --- | --- | --- | --- | --- |
| Ctrl + → | 6 → 6 | 189 → 58 | 原位置 | cmux 108 |
| Ctrl + ← | 6 → 6 | 58 → 189 | 原位置 | cmux 108 |

兩輪可見視窗都隨右側換頁更新，游標各軸偏差小於 1 點，idle=true，系統旗標 0x20000000，Control 已釋放。這次同時修改事件序列、旗標和等待時間，未隔離個別因素。未測實體左 Option 按住時的合成事件、攔截、快速連按、放鍵還原與實際續打。

重跑單步可用下列探針。需已授權的固定路徑測試 App，兩台螢幕，cmux 和游標在左側。探針選右側下一頁，最右頁則選上一頁。SkyLight 僅供測試讀回。此檔由當次實驗版改為相對使用者家目錄，移除臨時日誌路徑並加上明確啟動參數。

```sh
dir=$(mktemp -d)
clang -fobjc-arc -framework Cocoa one-step.m -o "$dir/one-step"
"$dir/one-step" --one-step
```

測試結束後已單獨重設 local.win-keys.arrow-test，重新透過 Launch Services 啟動確認 post=false。

### POC 4 實體快捷鍵

用 `sh build-hotkeys.sh` 建置 WinKeysHotkeyTest.app。這是一輪測試，Rust 負責組合鍵狀態與合成事件，Objective-C 負責 session event tap、主執行緒排程、游標與 AppKit 焦點。與前一階段送鍵 App 分開授權。先使用無參數模式查排列，無需新增權限。

```sh
app="$HOME/Applications/WinKeysHotkeyTest.app"
"$app/Contents/MacOS/WinKeysHotkeyTest"
```

第一欄是左 Option 搭配的數字，display 是系統 Display ID。由左至右，同一水平起點時由上到下。cursor 標示游標所在的螢幕。從 shell 直接執行只用來看排列，權限請以 Launch Services 獨立啟動的結果為準。

```sh
logdir=$(mktemp -d)
open -n -W --stderr "$logdir/session.log" "$app" --args --once
cat "$logdir/session.log"
```

只在 post=1 且建立主動事件攔截成功時開始。預設等待 45 秒，第一次有效方向鍵才定位，最多排隊 5 步。放開任一前置鍵後，等已排入的切換完成再嘗試還原。若游標移動、拖曳、螢幕配置改變或逾時則取消。沒有記錄一般輸入。測試以左側 cmux 為前景、右側有相鄰桌面為準。啟用原 App 前會確認它最前方的視窗編號；沒有強制指定原輸入欄位。

2026-12-17 初測無參數清單為 兩台螢幕，與系統排列相符。未授權時 --once 回報 post=0，未進入 ready 即退出。

### POC 4 實測結果（2026-12-17 18:40–18:41）

WinKeysHotkeyTest 獨立啟動 post=1，兩輪均進入 ready。依相對位置選取測試目標。使用者在左側 cmux 操作。

| 測試指示 | 實際記錄 | 使用者回報 |
| --- | --- | --- |
| 左 Option + 2，→，先放 2 | 右側 189 → 58，左側 6，begin 一次、送鍵一次、release 一次 | 回覆 done |
| 左 Option + 2，← ← →，先放 Option | 右側 58 → 189，左側 6，begin 一次、送鍵三次、release 一次 | 回覆 3，與三次送鍵一致 |

兩輪皆為 cancelled=0、cursorRestored=1、sameWindow=1，前景 cmux PID 1297，視窗 108。兩輪結束後讀回修飾鍵均為 0x100。未記錄實體放鍵順序或輸入內容，未逐步讀取第二輪中間頁面。尚未測快速連按、移動游標時取消、熱插拔、三螢幕或切換原焦點螢幕。程式已退出。依使用者同意只重設 local.win-keys.hotkey-test，重新啟動無參數模式確認 post=0。
