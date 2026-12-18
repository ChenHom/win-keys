# service Specification

## Purpose
以同一個 ad hoc 簽章的 Rust 執行檔提供 run、doctor、--help、--version。以本機 Formula 實測一般帳號在 Terminal 未授權下，僅授權 win-keys 能否主動攔截與送鍵。記錄環境、限制及失敗原因。

## Requirements

### Requirement: CLI 診斷範圍
win-keys MUST 以同一檔案提供前景 run、doctor、--help、--version。doctor 只回報當次程序的權限預檢。
#### Scenario: 查詢用法與版本
- **WHEN** 執行 --help 或 --version
- **THEN** 顯示對應用法或版本、成功結束，不啟動服務
#### Scenario: 診斷不冒充服務驗收
- **WHEN** 在前景執行 doctor
- **THEN** 顯示實體路徑、目前程序的輔助使用及送鍵預檢結果與診斷限制，缺權限時回傳非零，不宣稱背景服務可用

### Requirement: 一般帳號的單檔服務授權
服務 MUST 在 Terminal 未獲授權時，僅靠手動授權 win-keys 即可建立主動 session 事件攔截及送鍵。實驗只攔截自己標記的測試事件，不記錄鍵盤內容。
#### Scenario: 缺少權限
- **GIVEN** Terminal 及測試執行檔皆未授權
- **WHEN** 以一般帳號透過 brew services run 啟動
- **THEN** 服務留下可操作的權限診斷並以非零狀態結束，不宣稱就緒，不反覆重啟
#### Scenario: 只授權執行檔
- **GIVEN** Terminal 維持未授權，手動授權已安裝的 win-keys 後停止舊服務
- **WHEN** 透過 brew services run 啟動同一個執行檔的測試模式
- **THEN** 由服務主動攔截自己送出的測試按下與放開，兩者都收到才記錄成功，其他事件原樣放行
#### Scenario: 測試未完成
- **WHEN** 建立事件攔截失敗、攔截被停用或測試逾時
- **THEN** 明確報告失敗並結束，不將權限預檢或程序存活當成測試成功
#### Scenario: 停止與重新執行
- **GIVEN** 已成功啟動測試服務
- **WHEN** 使用 brew services stop 再以 run 啟動
- **THEN** 原程序退出，新程序能再次完成測試，不啟用登入自動啟動
