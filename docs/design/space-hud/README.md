# POC A　切換 Space 時固定顯示提示

2026-12-22，macOS 27.3、Apple Silicon、雙螢幕，基準為 S-24。目標是在原生切換動畫的每一幀都看得到同一位置的標記。獨立程式僅建立三個靜態 NSPanel，無事件攔截、送鍵、游標定位或 Space 排列查詢。第一台依畫面左緣排序，同位置從上到下。測試時不要使用 Option 快捷鍵。

```sh
mkdir -p target
clang -Wall -Werror -fobjc-arc -framework AppKit -framework QuartzCore -framework CoreGraphics docs/design/space-hud/hud.m -o target/hud-compare
target/hud-compare abc
# 在原終端按 Control + C 結束第一輪，再執行下一行
target/hud-compare def
```

標記可穿透滑鼠，三分鐘自動退出。將游標移到第一台，在有相鄰桌面的方向按 Control 加方向鍵，分別測單按、連按及反向。記錄哪些標記從頭到尾固定可見。日誌僅列 Space 變更通知累計、標記層級與可見性。啟動時忽略首輪尚未全部顯示的紀錄。

各組皆採用 nonactivatingPanel、canJoinAllSpaces、fullScreenAuxiliary、ignoresCycle，無視窗開關動畫。除 F 外皆使用 stationary。

| 標記 | 視窗層級 | 其他差異 |
| --- | --- | --- |
| A | status 25 | S-24 視窗設定 |
| B | overlay 102 | 僅提高層級 |
| C | status 25 | 加上 canJoinAllApplications |
| D | screenSaver 1000 | 僅提高層級 |
| E | assistiveTechHigh 1500 | 僅提高層級 |
| F | screenSaver 1000 | 以 transient 取代 stationary |

## 觀察

第一輪 A、B、C 均曾消失或滑走。切換期間三者同時維持 visible=1 且 occluded=1，之後恢復。即使完全沒有更新方框，仍可重現。S-25 的空間列更新與整個面板在動畫期間消失應分開驗證。

第二輪 D、E、F 也都曾消失或滑走。兩輪各收到 10 次 Space 變更通知，第二輪也觀察到三者同時 visible=1 且 occluded=1，之後恢復。通知次數不代表按鍵次數。[AppKit 的 occlusionState](https://developer.apple.com/documentation/appkit/nswindow/occlusionstate-swift.struct/visible) 是視窗受遮蔽的訊號，無法提供逐幀位置或合成機制。結果以實機目視為準。

六組設定均未達到全程固定可見的要求。沒有證據支持在正式服務提高視窗層級。此結論只涵蓋本機測試的六種 NSPanel 組合，未排除其他顯示方式。兩輪使用各自編譯的程式，保留的 hud.m 將相同設定整合成兩個選項，統一為三分鐘，已驗證可編譯。
