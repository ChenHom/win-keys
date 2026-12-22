# apple-menu Specification

## Purpose
直接展開前景 App 的 Apple 選單，保留方向鍵與 Esc，不移動游標，不送 Control + F2 或 Return。目標不明時跳過

## Requirements

### Requirement: 以 Option + A 直接展開 Apple 選單
服務 MUST 在左右 Option 搭配 A 時執行指定的系統動作，維持安全輸入與原有快捷鍵行為。
#### Scenario: 每次實體按下
- **WHEN** 只按住左或右 Option 並按下 A，持續長按後放開
- **THEN** 直接展開前景 App 的 Apple 選單，保留方向鍵與 Esc，不移動游標，不送 Control + F2 或 Return。目標不明時跳過。按下與放開成對攔截，長按不重複
#### Scenario: 不匹配或中斷
- **WHEN** 單按 Option、加按 Command、Control 或 Shift、遇到合成事件或進入安全輸入
- **THEN** 不觸發此動作，不重播過期請求，未匹配輸入保持原行為
