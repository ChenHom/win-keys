# 發行 win-keys

要試安裝、服務、升級與移除，請先看[本機 Homebrew 驗證](local-homebrew.md)。公開前的必要檢查記在 S-6。取得明確授權後才執行下方的公開與正式安裝步驟。

首版的產品是 Apple Silicon Mac 上的單一執行檔。正式 Formula 和服務設定由 [andrew0928/homebrew-tools](https://github.com/andrew0928/homebrew-tools) 的 `Formula/win-keys.rb` 管理。準備安裝包可以離線進行。依 ADR-3 採用 MIT。核對 Formula 也標示 MIT，並安裝 LICENSE 及 Rust 版權聲明。後續正式發布須由維護者確認。

## 快速發布與後續驗收

依 [ADR-4](../.project-roadmap/decisions/ADR-4.md)，先完成版本與說明更新、建置、套件和 Homebrew 安裝升級檢查。取得發布授權後整合 main、建立標籤與 GitHub Release，更新正式 Formula，核對公開附件及安裝結果。完整多螢幕與快捷鍵回歸由 [S-17](../.project-ledger/stories/S-17.yaml) 另行追蹤，未測項目不阻擋發布。收到問題後可用下一個修訂版修正。

## 準備候選版

1. 更新 `Cargo.toml` 的版本並用 `cargo generate-lockfile --offline` 同步 `Cargo.lock`，檢查差異。正式版使用三段數字，Git 標籤採 `vMAJOR.MINOR.PATCH`。
2. 在 Apple Silicon Mac 上記錄提交、macOS、Rust、Clang 與 SDK 版本。需要 Xcode Command Line Tools、Python 3 及 Rust 工具鏈的標準庫版權聲明。首版參考環境是 macOS 27.2.1、Rust 1.93.1、Python 3.9.6、Apple Clang 21.0.0、SDK 27.2。
3. 從要發行的原始碼根目錄執行下列檢查。使用相同工具鏈重建。更換編譯器、SDK 或標準庫聲明都可能改變雜湊。

```sh
git status --short
git rev-parse HEAD
sw_vers
rustc -Vv
xcrun clang --version
xcrun --show-sdk-version
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
cargo test --locked --offline --release
python3 scripts/package-release.py
```

腳本在兩個空目錄分別建置 `aarch64-apple-darwin`，設定最低部署目標為 macOS 11。連結時移除除錯資訊和局部符號，保留 Mach-O UUID。用 `io.github.andrew0928.win-keys` 進行無時間戳的 ad hoc 簽章，檢查架構、簽章和版本，兩份執行檔逐位元組相同才打包。封存檔固定檔名、順序、時間和權限，附上專案 MIT LICENSE 和 Rust 的 `COPYRIGHT-library.html`。遇到同名但內容不同的產物會停止，可用 `--out` 指定另一個目錄。

## 核對實際安裝包

以下以 0.1.0 為例。請保存實際通過檢查的兩個輸出檔，發布時沿用它們。

```sh
cd target/dist
archive=win-keys-v0.1.0-macos-arm64.tar.gz
shasum -a 256 -c "$archive.sha256"
tar -tzf "$archive"
check_dir="$(mktemp -d)"
tar -xzf "$archive" -C "$check_dir"
file "$check_dir/win-keys"
codesign --verify --strict "$check_dir/win-keys"
codesign -dv --verbose=4 "$check_dir/win-keys"
"$check_dir/win-keys" --version
shasum -a 256 "$check_dir/win-keys"
```

核對 arm64、版本、Identifier、`Signature=adhoc` 和 CDHash。Formula 的 `sha256` 使用整份 tar.gz 的值。安裝後用 `cmp` 比較執行檔。

## 公開與 Homebrew

- 依維護者核定的儲存庫及提交建立 GitHub Release。先核對公開分支、歷史、提交者名稱與信箱、文件、授權條款及附件。若另建公開庫，從乾淨的公開目錄重跑測試與打包，確保與候選版相同。不要把本機紀錄、工具暫存或測試套件當作附件。
- 在對應標籤附上 `win-keys-v0.1.0-macos-arm64.tar.gz` 與同名 `.sha256`。發布後從不帶 GitHub 憑證的下載網址取回檔案，與已驗證檔案比對。私有庫的附件不適合作為一般使用者的公開安裝來源。
- 在外部 tap 更新首頁、正式下載網址、版本和封存檔雜湊。使用一般帳號，由 `service` 啟動 `opt_bin/"win-keys", "run"`，停用 `keep_alive`，標準錯誤寫到 `var/log/win-keys.log`。提交前執行 `brew style`，以整合後的 Formula 執行 `brew audit` 和 `brew test`。
- 首次發行可在專案外用臨時 tap 和本機候選檔先測升級。用 `brew outdated --verbose win-keys` 確認版本順序。Homebrew 7.0.21 將 `0.1.0-dev` 排在 `0.1.0` 之後，`0.1.0-rc.1` 才能正常升至 `0.1.0`。不為測試上傳假的舊版本。第一次有兩個正式版本時再補跨正式版本升級證據。

## 實機驗收清單（可於發布後補測）

依[第一階段驗收表](poc.md)使用尚未授權 Terminal 的一般帳號。先確認沒有既有安裝、服務、授權或使用者資料會受影響。只清理此次測試建立的資源。

```sh
brew install andrew0928/tools/win-keys
brew test andrew0928/tools/win-keys
exe="$(realpath "$(brew --prefix win-keys)/bin/win-keys")"
file "$exe"
codesign --verify --strict "$exe"
codesign -dv --verbose=4 "$exe"
cmp "$check_dir/win-keys" "$exe"
"$exe" --version
brew services run win-keys
brew services info win-keys
tail -n 5 "$(brew --prefix)/var/log/win-keys.log"
```

1. 每次啟動等候數秒，核對新增日誌、PID 和實體路徑。未授權時只應啟動一次、回報權限提示並以 1 結束。檢查安裝目錄下 plist 的 Label，用 `launchctl print` 核對啟動次數。先停止服務。
2. 由使用者[只授權 win-keys](../README.md#透過-homebrew-安裝)，重新啟動後核對 `tap=active mode=shortcuts`。按住 Option 按放兩次 E，應新增兩個視窗。長按只新增一個。讓使用者在方便時測試 Option + L 和解鎖。
3. 確認另一個前景 `win-keys run` 被拒絕。停止後確認原 PID 消失、原生按鍵恢復。用 `run` 再啟動，核對新 PID、快捷鍵與沒有新增登入自啟項目。
4. 先停用再升級。核對新檔實體路徑、版本、簽章和服務日誌。若設定頁開關仍開著但新版無法取得權限，請使用者先移除舊項目再加入新版，等候數秒後停掉重跑。見[授權實測紀錄](../lesson-learned/observations/LL-1.md)。
5. 停止服務，由使用者移除測試權限後解除安裝。用 `brew list --versions win-keys`、`command -v win-keys` 和 `pgrep -x win-keys` 核對。檢查登入啟動目錄與已卸載的服務標籤。保留測試環境與結果，區分本機、正式下載和需要人操作的觀察。

## v0.1.0 正式發布驗收

2026-12-21，Andrew 核准公開原庫及發布。[GitHub Release](https://github.com/andrew0928/win-keys/releases/tag/v0.1.0) 指向 `fc8859c`。[正式 Formula](https://github.com/andrew0928/homebrew-tools/blob/d6a459609c9266ae4773b9af51e242a12df81326/Formula/win-keys.rb) 由網址的版本標籤推導 0.1.0。

- 以 macOS 27.3 arm64、Rust 1.93.1 重建，36 項 release 測試通過。匿名取回兩份附件，逐位元組比對通過。壓縮檔 SHA-256 為 `bea29f99810f20b84cb2950ae36779dca16e4fb5abf0920f7694e22d49d8d73c`。
- Homebrew 7.0.21 正式安裝、重裝、style、audit 和 test 通過。實體路徑為 `/opt/homebrew/Cellar/win-keys/0.1.0/bin/win-keys`。執行檔與下載內容相同，arm64、ad hoc 簽章、版本及兩份授權聲明均已核對。
- [本機升級實測](../PUBLICATION.md)使用相同 0.1.0 執行檔和服務設定，由 RC 升級後需重新授權。已測 Finder、鎖定、單例、重啟和移除。首版尚無兩個正式版本可測跨正式版本升級。

## v0.2.0 正式發布紀錄

2026-12-22，[GitHub Release v0.2.0](https://github.com/andrew0928/win-keys/releases/tag/v0.2.0) 對應 `2bcefb4`。[正式 Formula](https://github.com/andrew0928/homebrew-tools/blob/c0457f1fda8b22fcaeda0b8a166e334c2a09f8e1/Formula/win-keys.rb) 已更新。

- macOS 27.3 arm64、Rust 1.93.1、Apple Clang 21.0.0、SDK 27.3。一般與 release 模式各 46 項測試通過。兩次乾淨建置的 ad hoc 簽章執行檔相同。匿名下載安裝包與校驗檔並逐位元組比對通過。安裝包 SHA-256 為 `d204ac53c17853ef5d74a697328f607e269287ba7a3bec9b42d9056b14b06860`。
- Homebrew 7.0.21 臨時 tap 使用正式 0.1.0 套件升級至本機 0.2.0 候選版。兩版均通過 brew test。新版可列出兩台螢幕。開發版運作時第二份服務被拒絕，暫停開發版後，未授權的 Homebrew 服務只啟動一次、提示授權並以 1 退出。測完停止該服務，恢復開發版。
- 正式 Formula 的 style、audit、安裝與 test 通過，執行檔與封存檔相符。已移除本次試裝套件及臨時 tap。依維護者選擇，正式版手動授權、授權後服務啟停與完整跨機操作留給 [S-17](../.project-ledger/stories/S-17.yaml)。

## v0.3.0 系統快捷鍵驗證

在 macOS 27.3 arm64 使用 Rust 1.93.1。測試左右 Option、額外修飾鍵、長按、配對放鍵與中斷後不重播。測試以替身接收睡眠請求，避免中斷機器。另以 AppKit 橋接程式連續開啟兩次系統設定，確認都在前景且 PID 相同。

以以下指令離線驗證 Apple 選單目標辨識，不需額外授權。

```sh
mkdir -p target
clang -Wall -Werror -fobjc-arc -framework AppKit -framework Carbon tests/apple-menu.m -o target/menu-test
target/menu-test
```

[Apple 選單 POC](design/apple-menu-poc/README.md) 曾在 cmux、Edge 通過。正式版實機驗收時再測 ⌥A 展開、方向鍵、Esc、單按 Option 與 ⌥I。只在方便時測 ⌥S，核對系統睡眠與喚醒後沒有再次觸發。

### v0.3.0 發布紀錄

2026-12-22 已發布 [GitHub Release](https://github.com/andrew0928/win-keys/releases/tag/v0.3.0) 與 [Homebrew Formula](https://github.com/andrew0928/homebrew-tools/blob/edca78d59a099284bffa5b45cd9fa045448488ba/Formula/win-keys.rb)。公開下載的 arm64 壓縮檔與本機封裝一致，SHA-256 為 `c594324e4c7e41d36a3c9802f10a20678e8b5881f4ad87f4e72b05584bf4cfea`。

Homebrew 實測從 0.2.0 升級至 0.3.0，通過 `brew style`、`brew audit`、`brew test` 和簽章檢查。安裝後的執行檔與發布包內的檔案逐位元組相同。未啟動 Homebrew 服務，正式版快捷鍵實機驗收仍待進行。

## v0.3.1 與 v0.3.2

[v0.3.1](https://github.com/andrew0928/win-keys/releases/tag/v0.3.1) 和 [Formula](https://github.com/andrew0928/homebrew-tools/commit/9e6f253) 已發布。下載內容與封裝相同，Homebrew 新安裝、測試及簽章檢查通過。雙螢幕提示見[驗證紀錄](design/space-indicator.md)，排程延遲見[離線重播](design/space-latency/README.md)。

v0.3.2 採用 clap。首次建置先執行 `cargo fetch --locked`，封裝保留離線雙重建置檢查。Formula 需一併安裝壓縮檔內的 THIRD-PARTY.txt。驗證 `--skill` 和 `--skill index` 相同，從專案外讀取每個主題，檢查錯誤參數結束碼 2。正式服務授權與按鍵操作另做跨機驗收。

[v0.3.2](https://github.com/andrew0928/win-keys/releases/tag/v0.3.2) 與 [Formula](https://github.com/andrew0928/homebrew-tools/commit/9144ee8) 已發布。50 項 debug 與 release 測試通過。兩次建置一致，公開下載 SHA-256 為 `4fcfd11ff4555a77db97e540e195b4415657002f9899bf603ffe94a0431f335d`。六份指南輸出與封裝來源相符。Homebrew 從 0.3.1 升級至 0.3.2，通過 style、audit、test、簽章及執行檔比對。未啟動正式服務，手動授權及跨機實測待 S-17。
