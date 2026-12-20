# win-keys

小型 macOS 常駐工具，目標是讓 Windows 使用者用熟悉的按鍵開啟 Finder、鎖定畫面，並直接指定要切換 Space 的螢幕。

開發版的 `win-keys run` 提供兩組快捷鍵。多螢幕切換仍在[實驗階段](docs/design/space-poc/README.md)。

| 按鍵 | 動作 |
| --- | --- |
| Option + E | 每按一次 E 就開一個新 Finder 視窗。按住 Option，按放 E 兩次就新增兩個視窗。 |
| Option + L | 送出 Control + Command + Q 要求 macOS 鎖定目前工作階段。請先確認你的鍵盤配置和原生鎖定鍵可用。 |

新視窗的位置和在 Finder 按 ⌘N 相同。可在「Finder → 設定（⌘,）→ 一般 → [開啟新 Finder 視窗時顯示](https://support.apple.com/zh-tw/guide/mac-help/mchlp2803/27/mac/27)」選擇。

左右 Option 都可以。按住字母只觸發一次，放開字母即可再按。加按其他修飾鍵、Option 加數字或方向鍵、Control + 1 以及原生鎖定鍵都交給系統。使用 macOS 虛擬鍵位，詳見[實機驗收計畫](docs/poc.md#s-4-基本快捷鍵)。

## 在 Apple Silicon Mac 上開發

需要 Rust 1.89 以上和 Xcode Command Line Tools。Cargo 會用系統 Clang 將[呼叫 Finder 的 AppKit 程式碼](src/macos/finder.m)連進同一個執行檔。從專案根目錄執行

```sh
cargo test --locked --offline
cargo build --release --locked --offline
target/release/win-keys --help
target/release/win-keys doctor
```

`doctor` 只檢查目前程序。缺少權限時會回傳 1，背景服務須另行驗證。`run` 在前景執行，按 Control + C 結束。若要測試服務，請只授權安裝好的 win-keys，保持 Terminal 未授權。設定頁位於「系統設定 → 隱私權與安全性 → 輔助使用」，部分版本顯示 **Device Control and Data Access**。

`run --probe` 是獨立的[單檔服務授權測試](docs/design/service-probe/README.md)，啟動時會送出 F20，之後放行所有按鍵。它不啟用上述快捷鍵。

## 已有一份在執行時

同一個 macOS 帳號只能執行一份 `run`，包含 Homebrew 服務和 `run --probe`。第二份會顯示 `win-keys: already running` 並以結束碼 1 退出，原程序繼續運作。仍可執行 `doctor`、`--help` 和 `--version`。

要切換啟動方式，請先在前景按 Control + C，或用 `brew services stop win-keys` 停止已安裝的服務。程序結束後即可重新啟動，異常退出也會自動解鎖。請保留使用者快取目錄中的[空白鎖檔](docs/design/single-instance.md)。

## 重跑開發實驗

[兩個原始 POC 的操作與畫面](docs/design/replay/README.md)保留了指定螢幕切換 Space 的實驗與前景按鍵計數視窗。先停止正在執行的 win-keys。從完整 Git 副本執行 `./docs/design/replay/poc keys` 開啟計數視窗，或執行 `./docs/design/replay/poc spaces` 檢查切換實驗的權限。

## 發布與規劃

依 [ADR-1](.project-roadmap/decisions/ADR-1.md)，本專案負責建置並在 GitHub Release 提供已簽章的單檔。正式 Formula 與服務設定集中在 [andrew0928/homebrew-tools](https://github.com/andrew0928/homebrew-tools) 管理。目前尚未發布。

[RM-1](.project-roadmap/plans/RM-1.md) 排定三階段開發順序。[RM-2](.project-roadmap/plans/RM-2.md) 追蹤第一階段的服務、基本快捷鍵及發布。參閱[操作規格](docs/requirements.md)與[實機驗收計畫](docs/poc.md)。

## 作者與授權

Andrew Wu（[andrew0928](https://github.com/andrew0928)）。原創程式碼和隨附文件採用 [MIT License](LICENSE)，第三方元件沿用各自的授權。

**維護提醒**　`.project-*` 目錄存放 AEP 的工作紀錄、規劃與專案規則。請勿自行搬移、刪除或直接修改內容。請依 [AGENTS.md](AGENTS.md) 查閱程序，使用 `aep doctor` 和 `aep check` 檢查專案設定。
