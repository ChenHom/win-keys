# single-instance Specification

## Purpose
Andrew 在確認前景與 Homebrew 可以重複啟動後，要求 S-4 加上單一執行個體並合併。兩種 run 模式在權限檢查與鍵盤操作前取得同一使用者的非阻塞獨占鎖，重複者立即失敗，不影響既有程序。正常或異常結束都能再啟動。診斷與說明指令獨立可用。

## Requirements

### Requirement: 同一帳號只有一個執行中的 run
win-keys MUST 在權限檢查、建立攔截與送鍵前，讓同一 macOS 帳號的所有 run 共用一個非阻塞獨占鎖。不同帳號各自獨立。
#### Scenario: 重複或同時啟動
- **GIVEN** 同一使用者從 Terminal 或 Homebrew 啟動一份或多份 run 或 run --probe
- **WHEN** 多份程序競爭同一把鎖
- **THEN** 只有取得鎖的程序可以繼續。其餘程序立即輸出 win-keys: already running 到標準錯誤並以 1 結束，不檢查權限、不攔截、不送鍵、不終止持有者
#### Scenario: 結束後再啟動
- **WHEN** 持有者啟動失敗、正常停止或遭強制結束
- **THEN** 下一份 run 可重新取得鎖，毋須刪除檔案或重設服務
#### Scenario: 無法使用鎖
- **WHEN** 無法取得使用者目錄、開啟鎖檔或執行鎖定
- **THEN** 顯示有別於重複執行的錯誤並以 1 結束，不啟動監聽
#### Scenario: 保留其他指令
- **GIVEN** 一份 run 已持有鎖
- **WHEN** 呼叫 doctor、--help、--version 或傳入不合法的參數
- **THEN** 每份指令仍依原本規則回報結果與結束碼，不受 run 的鎖影響
