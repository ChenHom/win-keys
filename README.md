# win-keys

小型 macOS 常駐工具，目標是讓 Windows 使用者用熟悉的按鍵開啟 Finder、鎖定畫面，並直接指定要切換 Space 的螢幕。

已用臨時 Homebrew Formula 在 Apple Silicon Mac 驗證[單檔服務授權](docs/design/service-probe/README.md)。開發版會放行實體按鍵，尚未啟用 Finder、鎖定或多螢幕快捷鍵。[雙螢幕 Space 實驗](docs/design/space-poc/README.md)有獨立測試紀錄。

## 在 Apple Silicon Mac 上開發

需要支援 Rust 2024 edition 的工具鏈和 Xcode Command Line Tools。從專案根目錄執行

```sh
cargo test --locked --offline
cargo build --release --locked --offline
target/release/win-keys --help
target/release/win-keys doctor
```

`doctor` 只檢查目前程序。缺少權限時會回傳 1，背景服務須另行驗證。`run` 在前景執行，按 Control + C 結束。測試模式會送出 F20，執行前請先讀[實驗說明](docs/design/service-probe/README.md)。

## 發布與規劃

依 [ADR-1](.project-roadmap/decisions/ADR-1.md)，本專案負責建置並在 GitHub Release 提供已簽章的單檔。正式 Formula 與服務設定集中在 [andrew0928/homebrew-tools](https://github.com/andrew0928/homebrew-tools) 管理。目前尚未發布。

[RM-1](.project-roadmap/plans/RM-1.md) 排定三階段開發順序。[RM-2](.project-roadmap/plans/RM-2.md) 追蹤第一階段的服務、基本快捷鍵及發布。參閱[操作規格](docs/requirements.md)與[實機驗收計畫](docs/poc.md)。

**維護提醒**　`.project-*` 目錄存放 AEP 的工作紀錄、規劃與專案規則。請勿自行搬移、刪除或直接修改內容。請依 [AGENTS.md](AGENTS.md) 查閱程序，使用 `aep doctor` 和 `aep check` 檢查專案設定。
