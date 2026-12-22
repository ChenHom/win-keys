# system-sleep Specification

## Purpose
只要求整台 Mac 睡眠一次。喚醒後不重播，鎖定或只有顯示器休眠不算成功

## Requirements

### Requirement: Option + S 讓 Mac 進入睡眠
服務 MUST 在左右 Option 搭配 S 時執行指定的系統動作，維持安全輸入與原有快捷鍵行為。
#### Scenario: 每次實體按下
- **WHEN** 只按住左或右 Option 並按下 S，持續長按後放開
- **THEN** 只要求整台 Mac 睡眠一次。喚醒後不重播，鎖定或只有顯示器休眠不算成功。按下與放開成對攔截，長按不重複
#### Scenario: 不匹配或中斷
- **WHEN** 單按 Option、加按 Command、Control 或 Shift、遇到合成事件或進入安全輸入
- **THEN** 不觸發此動作，不重播過期請求，未匹配輸入保持原行為
