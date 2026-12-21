# 在本機用 Homebrew 驗證 win-keys

目前暫不公開。這裡用本機安裝包和專案外的臨時 tap，無須建立 GitHub Release。**只想試快捷鍵，準備和安裝後直接到第 4 節授權，測完依第 6 節清理。** 要驗證升級，請在第 2 節選 RC，並在清理前做第 5 節。

## 1. 準備

在 Apple Silicon Mac 上用一般帳號開一個新的 Terminal 分頁。全程在同一分頁操作，保持 Terminal 未授權，不用 `sudo`。在有 `scripts/package-release.py` 的候選版根目錄操作。

```sh
export HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_INSTALL_CLEANUP=1
brew list --versions win-keys
command -v win-keys
pgrep -x win-keys
brew tap | grep -Fx local/win-keys-s5
```

最後四行都應沒有輸出，找不到項目時傳回非零是正常的。若已有安裝、程序、服務、授權或同名 tap，請先釐清來源，不要套用下面的清理步驟。

需要 Python 3 和兩份本機檔案。

- **Formula** 使用專案外的 `andrew0928/homebrew-tools` 副本。確認 `Formula/win-keys.rb` 的版本、MIT、SHA-256、服務設定及正式下載網址後，在本機提交草案。預設讀取已安裝 tap 的 HEAD，其他副本請在準備指令加上 `--repo /path/to/homebrew-tools --commit <已核對的提交>`。測試會執行該提交的 Ruby 程式，僅使用已審查的來源。
- **安裝包** 從下列指令產生 0.1.0 及其 SHA-256。測試 RC 時沿用相同工具鏈。

```sh
export PATH="$(brew --prefix rustup)/bin:$PATH"
export RUSTUP_TOOLCHAIN=1.93.1-aarch64-apple-darwin
rustc -V
python3 scripts/package-release.py
```

以上使用本機已安裝的 Homebrew rustup、Rust 1.93.1 含 `rust-docs` 和 Xcode Command Line Tools。重建環境見[發行流程](release.md)。校驗不符時請核對工具鏈與 Formula 來源，保留原檔，不要跳過雜湊檢查。

## 2. 安裝到本機

選一個起始版本。預設直接測 0.1.0，若要測升級，改執行 `python3 scripts/prepare-local-tap.py --with-rc`。

```sh
python3 scripts/prepare-local-tap.py
```

看到 `Ready for brew install` 再安裝。若準備失敗，先處理錯誤，避免 Homebrew 嘗試從網路尋找不存在的 tap。

```sh
brew install local/win-keys-s5/win-keys
brew test local/win-keys-s5/win-keys
win-keys --version
```

[準備腳本](../scripts/prepare-local-tap.py)會比對安裝包、校驗檔和 Formula 的 SHA-256。0.1.0 的 Formula 只將下載網址換成本機 `file://`。RC 在暫存副本建置為 `0.1.0-rc.1`，替換雜湊並由 RC 網址推導版本。穩定版必須明訂 `version "0.1.0"`，Homebrew 7.0.21 曾將穩定版檔名末尾的 arm64 誤判成版本 64。過程中請保留安裝包及臨時 tap。

`brew test` 檢查版本和說明。確認顯示所選版本，再核對已安裝的單檔。

```sh
exe="$(realpath "$(brew --prefix win-keys)/bin/win-keys")"
echo "$exe"
file "$exe"
codesign --verify --strict "$exe"
codesign -dv --verbose=4 "$exe" 2>&1 | grep -E '^(Identifier|Signature|CDHash)='
```

預期架構是 `arm64`，識別碼為 `io.github.andrew0928.win-keys`，簽章為 `adhoc`。記下實體路徑及 CDHash。安裝 0.1.0 後，再比對執行檔與本機安裝包。`codesign --verify` 和 `cmp` 成功時沒有輸出。RC 請等第 5 節升級後再執行這一行。

```sh
tar -xOf target/dist/win-keys-v0.1.0-macos-arm64.tar.gz win-keys | cmp - "$exe"
```

## 3. 服務啟停與未授權檢查

還未授權時執行下列指令。後續每次要**啟動並查看結果**，都用同一組指令。[Homebrew services](https://docs.brew.sh/Manpage#services-subcommand) 的 `run` 只在本次登入執行。測試期間避免使用會註冊登入自啟的 `start` 或 `restart`。

```sh
brew services run win-keys
sleep 3
brew services info win-keys
tail -n 5 "$(brew --prefix)/var/log/win-keys.log"
launchctl print "gui/$(id -u)/sh.brew.win-keys" | grep -E 'runs =|last exit code =|pid ='
```

未授權時應看到 `Running: false`、`access unavailable`、`runs = 1`、`last exit code = 1`。即使 `Loaded: true`，服務也已退出。看最新一次的 PID 和路徑，舊日誌會保留。`win-keys doctor` 只檢查前景程序的權限。

每次要**停止服務**，都執行下列指令。未授權退出後也要先停，才可重跑。

```sh
brew services stop win-keys
brew services info win-keys
```

確認 `Running` 和 `Loaded` 都是 `false`。

## 4. 只授權 win-keys，實測快捷鍵

1. 複製第 2 節 `realpath` 印出的實體路徑。打開「系統設定 → 隱私權與安全性 → 輔助使用」，部分版本顯示 **Device Control and Data Access**。
2. 按「＋」再按 ⌘⇧G，貼上路徑，按 Return 後選「打開」。只開啟這份 `win-keys`，保持 Terminal 未授權。
3. 等幾秒，再執行第 3 節的啟動指令。確認 `Running: true`，最新 PID 的路徑、`accessibility=true post=true` 和 `tap=active mode=shortcuts` 均正確。

| 操作 | 通過條件 |
| --- | --- |
| 按住 ⌥，按放 E 兩次，最後才放開 ⌥ | Finder 增加兩個獨立視窗。長按一次 E 只開一個。 |
| 在編輯器試 ⌥← 和 ⌥→ | 游標照常移動，快捷鍵未留下多餘字元。 |
| 在方便解鎖時按 ⌥L | 畫面真的鎖定，解鎖後仍能使用快捷鍵。 |
| 服務執行時在前景執行 `win-keys run`，接著 `echo $?` | 顯示 `win-keys: already running`，結束碼為 1。原服務 PID 不變。 |
| 依第 3 節停止，再啟動一次 | 停止後原 PID 消失且按鍵恢復原生行為。重啟出現新 PID，快捷鍵再次生效。 |

測完先執行 `brew services stop win-keys`。

## 5. 選測從 RC 升級到 0.1.0

只適用於第 2 節選了 `--with-rc` 的測試。確認服務已停止，將臨時 tap 的 Formula 切換至候選版。

```sh
tap="$(brew --repository local/win-keys-s5)"
cp "$tap/assets/win-keys.rb.next" "$tap/Formula/win-keys.rb"
brew outdated --verbose win-keys
```

看到 `(0.1.0-rc.1) < 0.1.0` 再繼續。指定套件的 `brew outdated` 在發現可升級版本時會傳回 1。

```sh
brew upgrade local/win-keys-s5/win-keys
brew test local/win-keys-s5/win-keys
win-keys --version
```

重做第 2 節的單檔比對，確認版本、實體路徑與 CDHash 已更新。若 RC 曾授權，先啟動並檢查新版實際權限。若出現 `access unavailable`，先停服務，即使設定頁的舊開關仍亮著，也要按「−」移除舊項目，再依第 4 節加入新版並複測。

## 6. 移除這次測試

先執行 `brew services stop win-keys`。若曾授權，在輔助使用清單選取本次的 `win-keys`，按「−」移除。接著核對安裝來源。

```sh
brew list --formula --full-name | grep '/win-keys$'
brew list --versions win-keys
```

只在來源為 `local/win-keys-s5/win-keys` 且版本都是本次安裝時移除。

```sh
brew uninstall local/win-keys-s5/win-keys
brew list --versions win-keys
```

若升級後仍剩本次的 `0.1.0-rc.1`，再執行一次上面兩行。確認沒有剩餘版本後移除臨時 tap。若只建立了 tap 而未安裝，直接從這裡開始。

```sh
brew untap local/win-keys-s5
brew tap | grep -Fx local/win-keys-s5
command -v win-keys
pgrep -x win-keys
test ! -e "$HOME/Library/LaunchAgents/sh.brew.win-keys.plist"
```

移除後的查詢應無輸出，最後一行應成功。不要移除 `andrew0928/tools` 或手動刪除[單例鎖檔](design/single-instance.md)。Homebrew 可能保留下載快取和 `$(brew --prefix)/var/log/win-keys.log`。關閉測試分頁即可還原這次的環境變數。

這套流程可驗證本機套件和服務。專案已採 MIT，原庫公開與發布仍須依 S-6 核對。待核准並發布後，再依[發行流程](release.md)驗證匿名下載和正式 tap 安裝。
