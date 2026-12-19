# 同一帳號只執行一份 win-keys

Andrew 在討論前景與 Homebrew 同時執行後確認「補上 S4 對 singleton 支援，完成後合併」。從任一入口啟動後，第二份必須立即指出已有程序在跑。第一份結束後就能重開，期間可以查詢診斷。[C-6](../../.project-ledger/changes/C-6/specs/single-instance/spec.md) 將這項要求加入 S-4。

## 啟動與釋放

同一個 macOS 帳號的 `run` 和 `run --probe` 在權限檢查之前，先對同一個本機檔案取得非阻塞的獨占鎖。持有鎖的檔案涵蓋整段監聽生命週期。第二份程序立即結束，避免它在第一份停止後突然接手鍵盤。

| 依據 | 設計與驗收 |
| --- | --- |
| [Homebrew 服務](https://docs.brew.sh/Manpage#services-subcommand) | Homebrew 管理登錄的服務。手動啟動和服務都要經過同一個檢查。 |
| 使用者目錄，macOS `confstr(3)` | `_CS_DARWIN_USER_CACHE_DIR` 由系統依帳號提供。2026-12-19 在 macOS 27.2.1 上同時更改 HOME 和 TMPDIR，兩次 `getconf DARWIN_USER_CACHE_DIR` 得到同一路徑。 |
| 檔案識別，macOS `flock(2)` | 共用固定檔名 `win-keys.run.lock`。不鎖可執行檔，讓不同路徑和版本也會競爭同一把鎖。 |
| [獨占鎖](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock) | 交由核心裁決同時啟動的競爭。先查 PID 再啟動有時間差，兩份可能都通過。 |
| [非阻塞取得](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock) | 只有 `WouldBlock` 代表已有持有者。其他錯誤單獨回報並停止啟動。 |
| [開檔選項](https://doc.rust-lang.org/std/os/unix/fs/trait.OpenOptionsExt.html) | 新檔僅限本人讀寫，不跟隨末端符號連結，不寫入 PID、按鍵或其他資料。 |
| [檔案描述符生命週期](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock) | 正常返回或程序遭終止時，最後一個描述符關閉即解鎖。保留空檔，避免刪檔重建後兩份程序鎖住不同檔案。 |
| [診斷範圍](../../.project-ledger/changes/C-1/specs/service/spec.md) | `doctor` 只檢查當次執行環境，說明與版本查詢不經過鎖。 |

服務監督和輸入去重是另外兩件事。依 [ADR-1](../../.project-roadmap/decisions/ADR-1.md) 保留 Homebrew 啟停管理，依 [C-5](../../.project-ledger/changes/C-5/specs/finder-windows/spec.md) 保留按鍵配對。此鎖協調遵守同一規則的程序，無法約束舊版或防止使用者在執行期間手動移除鎖檔。
