# spaces-release Specification

## Purpose
先交付可安裝的多螢幕版本，完整實機驗收移至 S-17。

## Requirements

### Requirement: 發布可跨機安裝的多螢幕版本
發布 MUST 維持單一 Apple Silicon 執行檔和既有手動授權的 Homebrew 服務，完整情境驗收排在發布後。
#### Scenario: 準備與試裝
- **WHEN** 更新版本、說明和發布紀錄並建置候選版
- **THEN** 核對版本、簽章與 SHA-256，實測 Homebrew 安裝、升級、服務啟停，記錄授權結果和需人工操作的項目
#### Scenario: 正式發布
- **WHEN** 整合至 main、發布 GitHub Release 並更新 Formula
- **THEN** 確認公開附件與候選版相符，正式 Formula 能取得正確版本，將完整跨機操作驗收及問題回報交由 S-17 跟進
