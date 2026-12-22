# Rust P0 驗證計畫

以下保留原型驗證流程。v0.3.4 起按住數字即可定位，現行規則見[需求](requirements.md)。

[手動實驗](design/space-poc/README.md)已驗證指定螢幕換頁及計時還原游標，前景 App 隨換頁改變。雙螢幕單次換頁後，未點擊即回到原前景 App，目標螢幕保留新頁。自動送鍵左右各一次均通過，測試探針可重新啟用原 App。[實體熱鍵測試](design/space-poc/README.md#poc-4-實測結果2026-12-17-18401841)已完成左 Option + 2 單次與三次換頁，兩輪放鍵後均還原游標及原前景視窗。尚未驗證快速連按、三螢幕及熱插拔。

## 實作順序

依 [RM-1](../.project-roadmap/plans/RM-1.md) 分階段驗證。第三階段的 Agent Skill 介面另訂。

### 第一階段：基本發布、服務管理與 Windows 風格快捷鍵

先驗證 [ADR-1 的單檔服務方案](../.project-roadmap/decisions/ADR-1.md)。先前的 Space 實驗使用獨立 App。S-2 的[服務授權實驗](design/service-probe/README.md)先測試攔截與送鍵。正式 Formula 與服務設定由 `andrew0928/homebrew-tools` 統一管理，以下完整驗收使用正式發布產物。

| 步驟 | 實機驗收 |
| --- | --- |
| 安裝 | 在終端機未獲輔助使用權限的測試帳號執行 `brew install andrew0928/tools/win-keys`。確認版本、執行檔實體路徑與簽章。 |
| 未授權 | 用 `brew services run win-keys` 啟動。若缺權限，服務須提供可診斷的原因，不能誤報就緒或反覆重啟。 |
| 只授權 win-keys | 手動授權後停止並重新執行服務。由服務本身確認能建立主動事件攔截及送鍵，並實測 Finder 與鎖定。Terminal 維持未授權。前景 doctor 與 brew services info 都不能單獨證明快捷鍵可用。 |
| 停止與重啟 | 用 `brew services stop win-keys` 確認按鍵恢復原行為，再用 `run` 啟動並複測。確認未註冊登入啟動。 |
| 升級與移除 | 先停服務，再執行 `brew upgrade win-keys`，核對新版路徑、簽章與權限。若失效，手動重新授權後複測。最後停服務並執行 `brew uninstall win-keys`，確認無殘留程序與指令。 |

S-5 的[發布與實機核對步驟](release.md)涵蓋建置、簽章、雜湊、正式 Formula 和移除。測試用的本機封存檔可驗證升級行為。正式發布後還要用公開的下載網址重新安裝，檢查真正發給使用者的版本。

### 第一階段快捷鍵實作

1. 建立 Rust CLI，將按鍵辨識寫成可單元測試的狀態機。只攔截符合規格的 Option + E、Option + L，測試長按重複、額外修飾鍵及其他按鍵放行。
2. 用 session 級主動 CGEventTap 和 CFRunLoop 接收按下、放開及修飾鍵變更。成對處理已攔截的按下與放開，避免誤吞其他按鍵。回呼內不等待動畫，合成事件不能再次觸發快捷鍵。不記錄原始輸入。
3. 新增 Finder 視窗時只對 Finder 送出 Command + N。鎖定使用 Control + Command + Q。檢查權限不足、Secure Input、事件監聽失效與睡眠喚醒時的行為。不可繞過安全輸入，保留原生鎖定鍵。
4. 提供基本發布產物及安裝、啟停服務的操作說明。從發布產物安裝後，確認啟動時兩組快捷鍵可用，停止後不再攔截，重新啟動後恢復。

#### S-3 按鍵判斷

在專案根目錄執行 `cargo test --locked --offline --test hotkeys`，以[合成測資](../tests/hotkeys.rs)驗證 [C-2](../.project-ledger/changes/C-2/specs/hotkey-matching/spec.md)。測試不需輔助使用權限，不會攔截或送出系統按鍵。

[狀態機](../src/hotkeys.rs)使用 macOS 的 E、L 虛擬鍵碼和事件當下的旗標。左右 Option 都適用。依「僅有 Option」判斷，若另有 Command、Control、Shift、Caps Lock、Fn 等鍵盤旗標，首次按下會放行。

- E 和 L 各自記住首次按下是否命中。命中時回傳 `Trigger`，代表消耗按下並要求一次動作。後續重複與放開回傳 `Suppress`，即使先放開 Option 也不會漏出字母。
- 未命中時整次按鍵都回傳 `Pass`，中途加按 Option 也不觸發動作。修飾鍵變更、其他按鍵及呼叫端標記的合成事件直接放行，不改變配對。
- 事件流中斷而可能遺失放鍵時，呼叫 `reset()` 清除兩鍵狀態。沒有配對的重複與放開一律放行。

S-3 只驗證判斷結果。S-4 將它接到 `win-keys run`。獨立的 `run --probe` 仍只攔截啟動時自身標記的 F20 測試事件。

#### S-4 基本快捷鍵

依 [C-3](../.project-ledger/changes/C-3/specs/hotkey-actions/spec.md) 和 [C-5](../.project-ledger/changes/C-5/specs/finder-windows/spec.md) 驗收一般 `run`。在候選工作目錄執行 `cargo test --locked --offline`。[Quartz 測試](../src/macos/tests.rs)只在記憶體建立事件，驗證配對、合成輸入、Finder 目標、鎖定組合鍵、過期事件、Secure Input 與攔截中斷，不送鍵、不鎖定。

- [事件回呼](../src/macos.rs)交給 S-3 判斷，放行有來源程序的合成事件。只暫存要做的動作與時間，回呼返回後才執行，不保留鍵盤內容。
- [AppKit](../src/macos/finder.m) 核對系統 Finder 的識別碼與應用程式路徑，啟用後只對該 PID 送一組 Command + N。不指定家目錄，也不需要查詢使用者的視窗。若 Finder 不可用，不改送至其他程式。見[開窗實驗](design/finder-windows.md)。
- 鎖定使用美式鍵位 Q 的虛擬鍵碼，按下與放開都只帶 Control、Command，不更改實體 Option 狀態。其他鍵盤配置或改過的系統快捷鍵須另測。送出事件無法證明已鎖定，必須實際確認需要解鎖。
- [中斷處理](../src/macos/shortcuts.rs)會在收到事件、取出動作及閒置時檢查安全輸入與睡眠時間變化，觀察到中斷就清除配對及待執行動作。超過 250 毫秒的舊按鍵不再觸發。攔截被停用或偵測到權限撤回時停止程序，恢復權限後手動停掉再執行。

實機測試沿用 [S-2 的安裝與清理流程](design/service-probe/README.md)，專案外另建臨時 Formula `local/win-keys-s4/win-keys-s4`。只執行 `opt_bin/"win-keys", "run"`，不加 `--probe`。使用 `brew services run win-keys-s4`，不註冊登入啟動。操作前先儲存工作，離開密碼欄位。只在方便解鎖時由使用者測試鎖定。

| 步驟 | 觀察 |
| --- | --- |
| 尚未授權 | Terminal 與測試執行檔都未授權時，確認服務提示權限、只啟動一次且以 1 退出。 |
| 只授權安裝的 win-keys | 停止後重新執行。核對新 PID、實體路徑與 `tap=active mode=shortcuts`，測試期間不授權 Terminal。 |
| 單一執行個體 | 服務就緒時在前景執行 `win-keys run`，先確認標準錯誤只有 `win-keys: already running`、結束碼為 1、原 PID 不變。再用 `run --probe` 確認相同結果且不送 F20。`doctor` 仍回報當次程序的狀態。 |
| Finder | 從空白編輯器開始，按住 Option，按 E、只放 E、再按 E，最後放開兩鍵。可見視窗應從 N 個變成 N+1、N+2 個，且能獨立移動。N 為零及已有視窗各測一次。位置和 Finder 原生 ⌘N 相同。長按 E 只新增一個，先放 Option 也不應漏出字元或在編輯器新增文件。 |
| 放行與中斷 | 核對上方放行清單。以 Terminal 的 Secure Keyboard Entry 測試，不輸入密碼，測後還原原設定。若方便讓 Mac 睡眠，喚醒後確認不補做舊動作，首次新按鍵可用。 |
| 鎖定 | 按 Option + L 後須解鎖才能繼續，回到原程式沒有額外字元。分開測試原生 Control + Command + Q。 |
| 停止再執行 | 停止後確認原 PID 消失、按鍵恢復原行為。重新執行再測兩組快捷鍵。停止服務，移除臨時授權、套件、信任紀錄、tap 和日誌。 |

另在前景已有權限的測試環境，以兩個路徑同時啟動 `run`，只允許一份進入 `tap=active`。前景持有鎖時啟動測試服務，檢查服務日誌與 launchd 結束碼，確認第二份先於權限預檢退出。停止測試服務，在前景按 Control + C，重新啟動應可取得鎖。若尚未授權，此時應看見權限提示。無需為此授權 Terminal。自動測試在隔離目錄驗證同時競爭、強制結束後再取得鎖和不安全的檔案路徑。

### 第二階段：多螢幕 Space 切換與 CLI 偵測

1. 讓 CLI 列出偵測到的螢幕、排列位置與快捷鍵編號 N，確認編號與操作規格一致。
2. 狀態機加入螢幕清單與左 Option + N + 方向鍵。按住左 Option + N 就顯示[螢幕編號](design/monitor-poc/README.md)，確認目標後直接接按方向鍵。測試兩種放鍵順序、數字不存在、長按重複、額外修飾鍵與顯示器熱插拔。
3. 在獨立 Spaces 環境驗證游標定位方案。第一次按方向鍵時保存原座標與原 App、視窗焦點，將游標移到目標螢幕內。每次合成只有 Control 的左右鍵。左 Option 或數字先放開時觸發一次還原，檢查最後一次切換動畫結束後的焦點。實測左 Option 仍按住時的旗標與時序。拖曳時跳過，使用者已移動滑鼠時不搶回游標。處理快速連按及中途拔線。

## 實機驗收

第一階段驗收發布與服務啟停、Finder、鎖定及按鍵放行。第二階段重測上述項目，並在各種螢幕排列及拔插後核對 CLI 編號與實際切換目標。

| 情境 | 通過條件 |
| --- | --- |
| 只按左 Option + 2 再放開 | 只有第二台中央顯示大字 2，游標、焦點和 Space 都不變。先放任一鍵都立即消失。無效編號及右 Option 不顯示。 |
| 左側編輯器有焦點，按住左 Option + 2，依序按 → → ← | 右側有足夠桌面時，三次都切右側，動畫和按鍵間隔持續顯示 2，期間不還原。分別測先放 2、先放 Option。首次放開組合鍵之一立即隱藏且只還原一次，全部放開後輸入仍進入左側原視窗，右側停在起始位置的下一頁。 |
| 兩台螢幕各有多個 Space | 指定 1 和 2 分別左右切換，其他螢幕不動。測邊界和全螢幕 App。 |
| 三台螢幕 | 游標在 1、編輯器在 2、切換 3。確認游標還原，繼續打字仍進入 2 的原視窗。 |
| 一台或拔除外接螢幕 | 有效編號更新，不存在的編號不被攔截，無殘留編號或按鍵狀態。 |
| 編輯器、終端機、瀏覽器與 ZoomIt | 逐項核對操作規格的放行清單，確認命中時前景 App 沒收到多餘字元。 |
| Finder 與鎖定 | 有、無 Finder 視窗各測一次按住 Option 連按兩次 E。確認新增兩個獨立視窗。在使用者方便解鎖時測試鎖定，確認回到工作階段需解鎖。 |

記錄 macOS 版本、鍵盤配置、螢幕排列、權限、重現步驟、預期與實際結果。缺少設備的案例標成未測。量測 release binary 大小、閒置記憶體、CPU 及程序數。先前討論的 2 MB binary、10 MB 閒置記憶體與接近零閒置 CPU 是參考目標，尚未定為硬性門檻。
