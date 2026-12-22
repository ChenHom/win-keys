# space-release Specification

## Purpose
避免還原焦點時喚回已離開的 Space，仍保留安全的游標及跨螢幕還原。

## Requirements

### Requirement: 放開快捷鍵後保留最後切換的位置
服務 MUST 避免在釋放快捷鍵時啟用目標螢幕上先前的視窗。
#### Scenario: 從中間移到左側
- **WHEN** 左 Option + 1 + ← 從中間移至第一格後放開
- **THEN** 提示隱藏且不得為了還原焦點返回原桌面，即使原 App 還有其他可見視窗
#### Scenario: 另一螢幕上的原視窗
- **WHEN** 原焦點視窗仍可確定在其他螢幕上可見
- **THEN** 允許還原該視窗，若無法辨認則僅安全還原游標
