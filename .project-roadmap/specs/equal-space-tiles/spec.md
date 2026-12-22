# equal-space-tiles Specification

## Purpose
保留中央編號、底色與空間順序，所有方框等大。

## Requirements

### Requirement: 空間列方框等大
提示 MUST 讓中央編號框和每個相鄰 Space 框等寬等高。
#### Scenario: 切換位置
- **WHEN** 顯示單格、中央或左右不對稱的空間列
- **THEN** 螢幕編號固定置中，所有格子大小相同，維持原有切換與放鍵行為
