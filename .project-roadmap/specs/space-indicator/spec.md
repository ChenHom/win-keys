# space-indicator Specification

## Purpose
提示 MUST 以指定螢幕實際空間順序顯示左右剩餘格數。

## Requirements

### Requirement: 在目標螢幕顯示精簡版 Mission Control 空間列
提示 MUST 以指定螢幕實際空間順序顯示左右剩餘格數。
#### Scenario: 切換位置
- **WHEN** 從三格的第一格切到第二格
- **THEN** 從右側兩格變成左右各一格，中央編號不動，放開組合立即隱藏
#### Scenario: 查詢失敗
- **WHEN** 無法辨認螢幕或當前位置
- **THEN** 只顯示原編號，保留原生切換行為
