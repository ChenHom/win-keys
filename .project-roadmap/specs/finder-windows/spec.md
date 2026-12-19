# finder-windows Specification

## Purpose
在 S-4 的 C-3 上增加視窗數驗收。按住 Option 按兩次 E 必須新增兩個獨立視窗，每次都保留舊視窗。觸發次數從 E 的按下和放開判定。只對 Finder 執行新增視窗命令，保留原生預設位置及 S-3 的重複按鍵與放行規則。

## Requirements

### Requirement: 每次 Option + E 新增一個 Finder 視窗
服務 MUST 將每次獨立命中的 Option + E 轉成一次 Finder 新增視窗操作，保留既有視窗，沿用 Finder 的預設位置。
#### Scenario: 按住 Option 連按 E
- **GIVEN** 有 N 個 Finder 一般視窗，N 可以為零
- **WHEN** 按住左或右 Option，按 E、放開 E，再按 E、放開 E，最後才放開 Option
- **THEN** 每次按下都各自新增一個可見的獨立 Finder 視窗，依序有 N+1 和 N+2 個，舊視窗仍在，沒有多餘輸入
#### Scenario: 長按與放鍵
- **WHEN** 按住 Option + E 直到產生自動重複，再先放開 Option 後放開 E
- **THEN** 只新增一個視窗，重複與放開不再觸發，不要求在特定時限內按下一次 E
#### Scenario: 命令僅限 Finder
- **WHEN** 在其他應用程式使用 Option + E 或無法確認 Finder 程序
- **THEN** 新增視窗命令只送給系統 Finder，無法確認目標時不向其他程式送鍵，也不延後補送
