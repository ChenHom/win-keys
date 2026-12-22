# finder-space Specification

## Purpose
服務 MUST 避免先啟用其他桌面的 Finder，僅向系統 Finder 發出新增視窗命令。

## Requirements

### Requirement: 讓 Option + E 在目前 Space 開啟新的 Finder 視窗
服務 MUST 避免先啟用其他桌面的 Finder，僅向系統 Finder 發出新增視窗命令。
#### Scenario: 其他桌面有視窗
- **WHEN** 在普通桌面按住 Option，按放 E 兩次
- **THEN** 在當前 Space 新增兩個預設位置視窗，不移動既有視窗，不修改設定
#### Scenario: 目標失效
- **WHEN** Finder 不存在或進入安全輸入
- **THEN** 不全域送出 Command + N，不重播
