# permission-guidance Specification

## Purpose
延伸 S-19。讓 Agent 在使用者授權前說明風險和選項，並以服務和實際結果分別驗證。

## Requirements

### Requirement: 單一離線主題引導信任、授權與排錯
win-keys --skill accessibility MUST 指導 Agent 核對來源與身分，在授權決策停下，並區分設定、服務與實測結果。
#### Scenario: Homebrew 拒絕載入
- **WHEN** Homebrew 報告 untrusted tap
- **THEN** 先確認來源和本人意願，僅信任指定 Formula，重試原指令，不更動 macOS 權限。
#### Scenario: macOS 顯示廣泛控制警告
- **WHEN** 出現 System & App Protection Override 或多項 OK
- **THEN** 解釋較小範圍選項、廣泛控制的風險和取消方式，等待本人選擇，不能要求一律同意或繞過。
#### Scenario: 權限與執行結果不符
- **WHEN** 開關已亮但服務或快捷鍵仍未生效
- **THEN** 核對版本、執行路徑、服務 PID 與日誌，再請本人測試，不反覆擴大權限。
