# hotkey-actions Specification

## Purpose
將已測試的辨識器接到主動事件攔截，執行固定動作，不阻塞回呼、不記錄輸入、不繞過安全輸入。

## Requirements

### Requirement: 安全放行
服務 MUST 遵守系統輸入保護，不記錄鍵盤內容，停止後不再攔截。
#### Scenario: 安全輸入與攔截中斷
- **WHEN** 啟用安全輸入或事件攔截因權限、睡眠等原因中斷
- **THEN** 不繞過保護、不重放舊動作，恢復後沒有殘留按鍵狀態
#### Scenario: 啟停服務
- **WHEN** 服務停止再執行
- **THEN** 停止時系統接手所有按鍵，重新執行後兩組基本快捷鍵可用，有效的螢幕組合依第二階段規格處理，無效組合與未選螢幕的 Option 加方向鍵放行

### Requirement: 開啟 Finder 及鎖定
服務 MUST 將基本快捷鍵轉為固定系統動作，且前景程式收不到額外字元。
#### Scenario: Finder 有或沒有視窗
- **WHEN** 在其他應用程式按 Option + E
- **THEN** 已有 Finder 視窗時切到 Finder，沒有時開啟可見的檔案視窗
#### Scenario: 鎖定登入工作階段
- **WHEN** 按 Option + L
- **THEN** 工作階段鎖定且必須解鎖才能繼續，原生 Control + Command + Q 仍可用
