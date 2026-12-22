# monitors Specification

## Purpose
提供 CLI 與服務共用的顯示器排列規則。查詢不啟動服務、不要求先授權快捷鍵、不改變桌面。

## Requirements

### Requirement: 用 win-keys monitors 查詢螢幕與快捷鍵編號
CLI MUST 列出目前螢幕的名稱、Display ID、位置與可用的快捷鍵編號 N，區分系統識別碼與排列順序。
#### Scenario: 排列與編號
- **WHEN** 執行 win-keys monitors，主螢幕或游標不在最左側
- **THEN** 按水平起點由左至右編號，同起點由上至下，只有前九台可用 1 至 9
#### Scenario: 重排或拔除
- **WHEN** 改變排列、接上或移除螢幕後再次查詢
- **THEN** 依最新配置列出對應關係，單螢幕為 1，不沿用舊編號
