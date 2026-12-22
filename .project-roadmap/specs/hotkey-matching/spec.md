# hotkey-matching Specification

## Purpose
用可單元測試的狀態機辨識 Option + E、Option + L。攔截成對事件、排除重複觸發、放行無關輸入與多螢幕組合。

## Requirements

### Requirement: 只攔截基本快捷鍵
按鍵判斷 MUST 在僅有 Option 時辨識 E 及 L，每次實體按鍵只要求一次動作，並成對消耗命中的按下與放開。
#### Scenario: 長按與提早放開 Option
- **WHEN** 左或右 Option 搭配 E 或 L，發生自動重複後先放開 Option 再放開字母
- **THEN** 只在首次按下要求一次相應動作，重複與該字母放開均被消耗，下一次普通輸入正常
#### Scenario: 保留其他按鍵
- **WHEN** 收到有額外 Command、Shift 或 Control 的組合、右 Option 加數字、無效編號、未選螢幕的 Option 加方向鍵、Control 加方向鍵或 1、其他未命中事件或自身合成事件
- **THEN** 原事件放行且不觸發動作
#### Scenario: 未命中按下後才按 Option
- **WHEN** 普通 E 或 L 已按下，之後才加按 Option 並收到重複與放開
- **THEN** 重複與放開均放行，不觸發快捷鍵
