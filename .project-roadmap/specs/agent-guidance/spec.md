# agent-guidance Specification

## Purpose
CLI MUST 用 clap 解析，內嵌離線操作指南，保留原有指令與退出碼。

## Requirements

### Requirement: Homebrew 安裝後，由 Agent 透過 --skill 引導完成設定與使用
CLI MUST 用 clap 解析，內嵌離線操作指南，保留原有指令與退出碼。
#### Scenario: 安裝後接手
- **WHEN** 使用者請 Agent 讀取 --skill
- **THEN** 索引導向單一 accessibility 指南，涵蓋手動授權、服務驗證、排錯與接續教學，author 列出作者連結
#### Scenario: 無效參數
- **WHEN** 主題不存在或混用操作命令
- **THEN** 結束碼 2，錯誤輸出至 stderr，不啟動服務
