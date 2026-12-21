# win-keys v0.1.0 公開前核對

2026-12-21，Andrew 選擇保留原庫 `andrew0928/win-keys`，用 Git 整理歷史後再公開。依 ADR-3，原創程式和文件採 MIT，署名 Andrew Wu。本文是候選版檢查紀錄。切換可見性、正式 Release 與更新 tap 各自需要核准。

## 公開範圍

- 檢查時 GitHub 為 private，預設分支 main。遠端共三個分支，含 main、develop 和原 S-5 候選分支。沒有標籤、Releases、議題、PR、議題或程式碼留言、Actions runs 和 artifacts。未把本機 stash、其他工作目錄、快取、未追蹤檔案或備份納入。
- 保留 Git 父子關係、合併、原始碼、Cargo 設定、發行腳本、測試、實驗與教學圖片、LICENSE、README、AGENTS、AEP 設定、規則、計畫、執行紀錄及經核對的專案路徑。兩張 PNG 已目視核對，只顯示 S-3 計數視窗。
- 三個遠端分支共 23 筆提交。17 筆的作者或提交者信箱須改為 GitHub noreply。整理所有版本的實機螢幕型號、解析度、排列資料和游標座標，保留測試動作與結果。保留舊視窗內的版本標示，校對重跑文件的提交對照。
- 在獨立 Git 副本以 git-filter-repo 重寫後，核對分支、合併與檔案清單，執行 git fsck、AEP 結構檢查、Gitleaks 8.30.1 歷史與工作目錄掃描及本機路徑、信箱、主機與顯示器資料複查。初次合併演練的 183 個追蹤檔案、68 個相對連結均已檢查，未檢出金鑰或殘留的目標資料。新增驗收紀錄後須再掃最後版本。
- 替換遠端前先備份，逐支核對遠端原始 SHA，任何一支有新提交即停止。只更新核准分支。保留私有對照表供查驗原始證據。其他電腦須重新同步乾淨歷史，避免重新推入舊提交。GitHub 端舊物件與快取可能保留，應在公開前核對舊提交的可見性。

## 單例測試

在 macOS 27.3 arm64、Rust 1.93.1，執行 `cargo test --release --locked --offline --bin win-keys --no-run`，直接重跑產生的測試執行檔。

| 操作 | 失敗輪數 |
| --- | --- |
| 原版，預設平行 | 4 / 250 |
| 原版，排除 killed_owner | 0 / 250 |
| 原版，--test-threads=1 | 0 / 250 |
| 隔離 spawn 後，預設平行 | 0 / 1000 |

原版在八個競爭者釋放持有者後立即取鎖，偶爾得到 already running。另一個測試同時啟動子程序時可能短暫持有檔案描述。只在測試中互斥 spawn 和競爭至重新取鎖的區段，保留八個競爭者、強制結束子程序和立即取鎖斷言。對照結果支持測試干擾，沒有改產品鎖定邏輯，也沒有用延遲或重試掩蓋錯誤。

## 發行候選

- macOS 27.3、Apple Clang 21.0.0、SDK 27.3、Rust 1.93.1。合併演練副本的 fmt、clippy -D warnings、debug 和 release 各 36 項測試通過。重跑工具 build 通過 S-1 六項與 S-3 十項測試，僅建置實驗 App。
- 兩個空目錄重建並比較 arm64 執行檔，ad hoc 簽章識別碼 `io.github.andrew0928.win-keys`，版本 0.1.0。另從整理後的 Git 副本重建相同封存檔。封存內容為 win-keys、LICENSE、RUST-LIBRARY-COPYRIGHT.html，兩份聲明均與來源逐位元組比對。
- 執行檔 SHA-256 為 `e23541aa222b51e1ea57e2f482203881232fd0179b35402385e35aa6de41b636`。
- 封存檔 SHA-256 為 `bea29f99810f20b84cb2950ae36779dca16e4fb5abf0920f7694e22d49d8d73c`。
- 預定附件為 `https://github.com/andrew0928/win-keys/releases/download/v0.1.0/win-keys-v0.1.0-macos-arm64.tar.gz` 與同名 `.sha256`。公開後以匿名下載重驗。
- 外部 andrew0928/homebrew-tools 草稿新增 Formula/win-keys.rb。先前未推送的草稿在這台 Mac 無法取得，依 C-4 重建。穩定版明訂版本，標示 MIT，限定 Apple Silicon macOS，安裝單一 binary 及兩份聲明，服務執行 win-keys run，停用 keep_alive。測試版本及說明。

## Homebrew 驗收

2026-12-21，macOS 27.3 arm64、Homebrew 7.0.21、Rust 1.93.1。外部 Formula 本機草稿 bee685f。臨時 tap 測試包只換為 file URL，RC 另改版本和雜湊。

| 項目 | 觀察 |
| --- | --- |
| RC 0.1.0-rc.1 | 未授權時啟動一次，退出碼 1。Andrew 確認 Terminal 未授權，手動只授權 win-keys 後 PID 80260 的 accessibility、post 均為 true，tap 為 active。連按兩次 E 新增兩個視窗，長按只開一次，鎖定與解鎖後開啟 Finder 均通過。 |
| 版本判斷 | RC 的網址可推導版本。穩定版省略 version 時，brew outdated 將 arm64 判成 64，在安裝前中止。Formula 明訂 0.1.0 後成功由 RC 升級，準備腳本已拒絕缺少穩定版版本的草稿。 |
| 安裝包 | 兩版的 brew test、audit、簽章、執行檔與封存檔比對、MIT 和 Rust 聲明比對均通過。穩定版 Formula 通過 brew style。 |
| 升級後首次啟動 | CDHash 從 b6087c50cc3fd2c7a038b17f62256b5641f25246 變為 fa2b0b7d8faaf262b206765da7e6161af5190024。PID 82537 的 accessibility、post 均為 false，啟動一次後以 1 退出。這次升級沒有沿用原授權。 |
| 0.1.0 重新授權 | Andrew 手動授權新版後，PID 84953 正常。停止再啟動後 PID 85255 仍取得兩項權限並啟用攔截。兩版運行時，第二份前景 run 均以 already running 和退出碼 1 拒絕，服務 PID 不變。 |
| 0.1.0 實機 | Andrew 確認重啟後連按及長按 E、編輯器 Option 左右鍵、鎖定及解鎖後再次開啟 Finder 均通過。停止後 Running、Loaded 皆為 false，無程序及登入啟動項目。 |
| 清理 | Andrew 確認移除授權且 Option + E 恢復原行為。兩個測試版本及臨時 tap 均已移除，無殘留命令、程序或登入項目，Homebrew 開發模式已還原。 |

正式下載、正式 tap 安裝及跨正式版本升級須分別記錄。本機 RC 測試只驗證本機安裝和升級流程。

## S-6 結案紀錄

2026-12-21，Andrew 確認完成公開前檢查。原庫維持 private，尚未建立 Release 或更新正式 tap。正式公開及發行交由 S-5 另行確認。

- 原庫三支已同步至整理後的 main `182988e`、develop `6e2e3be` 和原 S-5 分支 `29f06b6`。本段記錄重寫當下的版本。
- 從 GitHub 全新 clone，三支可達的 35 筆提交均使用 GitHub noreply，277 個 Git 檔案物件未檢出目標信箱、主機名稱或實機顯示器資料。Git 完整性、Gitleaks 和 AEP 檢查通過。乾淨候選版 36 項測試通過。
- 已登入且有權限的帳號仍可經 GitHub API 讀取 17 筆舊提交。抽查兩筆舊提交仍包含舊信箱，私有狀態下匿名請求均回傳 404。此結果無法預測公開後的舊物件可見性。發布前應決定是否接受此風險。
- 後續工作以新歷史為準。保留的舊工作分支及其他電腦的舊副本不可直接合併回來。S-5 應從整理後的 develop 接續。
