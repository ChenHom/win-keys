---
name: verify-win-keys
description: 在 Apple Silicon macOS 驗證 win-keys 的 CLI、服務權限及快捷鍵。適用於 Rust 專案建立後的候選版本。
---

# win-keys 實機驗證

在候選 worktree 根目錄執行。記錄 `git rev-parse HEAD`、`sw_vers`、`uname -m` 和 `rustc -V`，確認有 Command Line Tools、Cargo 與 Homebrew。若只有 Homebrew 的 rustup，先將 `$(brew --prefix rustup)/bin` 放到 PATH，選用已安裝的 Rust toolchain。用同樣的環境從 shared store 執行 `aep verify run --story S-2`，依當次工作替換 Story ID。

| 功能 | 操作及觀察 | 驗收來源 |
| --- | --- | --- |
| CLI | `cargo test --locked --offline`、`cargo build --release --locked --offline`。執行 `target/release/win-keys --help`、`--version`、`doctor`，核對輸出和結束碼。doctor 只測當次程序。 | C-1 / service |
| 單檔授權 | 依候選版本的 `docs/design/service-probe/README.md` 使用本機測試 Formula。以 Terminal 未授權的帳號驗證未授權診斷，再由使用者只授權 win-keys。核對服務日誌中的新 PID、實體路徑與送鍵回收結果，停止並重跑。 | C-1 / service、ADR-1 |
| 基本快捷鍵 | S-3 用狀態機測試配對與放行。S-4 起依 `docs/poc.md` 在編輯器、Finder 等程式測試，鎖定須等使用者方便解鎖。 | C-2 / hotkey-matching、C-3 / hotkey-actions |
| 發布 | S-5 依 `docs/poc.md` 第一階段驗收表，另測正式安裝、升級與移除。 | C-4 / distribution |

僅操作本次建立的測試服務，依該實驗說明清理。保留版本、環境、簽章、操作與結果到 AEP attempt 或實驗紀錄，不保存輸入內容。若缺少測試帳號、使用者授權或實機觀察，標示未測。自動測試通過不代表服務權限已驗證。
