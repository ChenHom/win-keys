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
- 外部 andrew0928/homebrew-tools 草稿新增 Formula/win-keys.rb。先前未推送的草稿在這台 Mac 無法取得，依 C-4 重建。從網址推導版本，標示 MIT，限定 Apple Silicon macOS，安裝單一 binary 及兩份聲明，服務執行 win-keys run，停用 keep_alive。測試版本及說明。

## Homebrew 驗收

本機 tap 的 RC 0.1.0-rc.1 已完成 brew test、簽章及內容比對。移除多餘版本欄位後 brew style 與 audit 通過。未授權時服務只執行一次，退出碼 1，停止後 Running 與 Loaded 均為 false。

正式下載、正式 tap 安裝及跨正式版本升級須分別記錄。本機 RC 測試只驗證本機安裝和升級流程。
