# monitor-selection Specification

## Purpose
沿用 S-7 的編號，加入按鍵狀態與中央提示。保留原生快捷鍵，方向鍵的實際切換由 S-9 接續。

## Requirements

### Requirement: 按住左 Option 和數字預覽目標螢幕
服務 MUST 只在選定螢幕中央顯示大編號，選擇本身不切換 Space、必要時移動游標、不搶焦點、不攔截滑鼠。
#### Scenario: 只確認位置
- **WHEN** 按住左 Option 與有效主鍵盤數字，再分別測先放數字和先放左 Option
- **THEN** 排列查詢完成後顯示與 CLI 相同的編號，放開任一鍵立即隱藏，數字按放成對消耗且不補送，長按不重複觸發
#### Scenario: 無效或未匹配
- **WHEN** 兩台螢幕時按左 Option + 3、右 Option + 1、加按 Command、Control 或 Shift 的組合或未選擇的 Option + 方向鍵
- **THEN** 不顯示、不攔截，保留逐字移動等原生操作
#### Scenario: 取消選擇
- **WHEN** 螢幕配置改變、事件攔截中斷或服務停止
- **THEN** 立即清除提示與選擇，不重放舊動作，後續選擇使用新配置
#### Scenario: 提早定位
- **WHEN** 選定有效螢幕且來源桌面可確認
- **THEN** 保存原狀，只有作用中螢幕及游標都在目標時略過定位，否則移到目標中央。未切換就放鍵時在安全條件下還原游標。
