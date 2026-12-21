# distribution Specification

## Purpose
用 GitHub Release 提供 ad hoc 簽章單一執行檔，以 andrew0928/tools/win-keys Formula 安裝、升級及移除。依 docs/poc.md 在實機驗證已發行的產物。

## Requirements

### Requirement: 單檔發布與服務生命週期
GitHub Release MUST 提供 Apple Silicon macOS 的 ad hoc 簽章單檔，使用者可用自有 Homebrew Formula 管理。
#### Scenario: 從正式產物安裝
- **WHEN** 以一般帳號執行 brew install andrew0928/tools/win-keys
- **THEN** 核對版本、實體路徑、架構與簽章正確，不需額外 helper
#### Scenario: 只授權 win-keys
- **GIVEN** Terminal 未獲授權
- **WHEN** 先驗證未授權的診斷，再只授權 win-keys，以 brew services run、info、stop 操作並重啟
- **THEN** 授權後服務可開啟 Finder 和鎖定，停止後不再攔截，重啟後恢復，無登入自啟或異常重啟
#### Scenario: 升級與移除
- **WHEN** 停止服務後升級，必要時手動重新授權並複測，再停用及解除安裝
- **THEN** 新版路徑、版本與簽章符合發布產物，兩組快捷鍵可用，移除後無殘留命令或程序
