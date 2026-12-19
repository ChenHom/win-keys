---
schema_version: 1
kind: lesson
id: LL-1
title: 同一路徑更換 ad hoc 簽章檔後，須由新服務確認實際授權
status: pending
description: ''
refs:
- S-4
- S-5
- ADR-1
paths: []
depends_on: []
layer: null
wave: null
release: null
change: null
changes: []
owner: null
required_checks: []
required_gates: []
risk: standard
created_at: 2026-12-19T10:10:40.824Z
updated_at: 2026-12-19T10:10:40.824Z
data: {}
---

2026-12-19 在 Apple Silicon macOS 27.2.1 (26B131) 使用臨時 Formula local/win-keys-s4/win-keys-s4。實體路徑 /opt/homebrew/Cellar/win-keys-s4/0.1.0-dev/bin/win-keys 與簽章識別碼 local.win-keys.s4 相同。fa132b1 的 CDHash 是 ac975916b7225d3830d894e543d58d2603155037，使用者授權後背景服務 PID 32696 取得兩個權限。
以 brew reinstall 換成 6832081，CDHash 改成 03f067a45275b2198381713f7135e75b5820b4a1，使用者確認舊開關仍開著且未重新加入。前景 doctor 回報 true，背景服務 PID 38197 和 39180 都回報 accessibility=false post=false，各啟動一次即退出 1。TCC 判定的對象是已安裝的 win-keys 實體路徑，結果為 authValue=0。
macOS 明確記錄舊的簽章條件不符。Andrew 移除舊項目並重新加入同一路徑後，PID 39954 在 18:09:44.66（台北時間）檢查時仍未獲授權，系統在 18:09:45.53 才寫入 Allowed。停止再執行同一份檔案後 PID 40246 得到 accessibility=true post=true、tap=active mode=shortcuts。
S-5 驗證發行檔時應對照實體路徑、簽章與新 PID 的權限結果。若舊開關仍亮但簽章條件不符，先停止測試服務，讓使用者在設定頁移除該測試項目並重新加入新版，待權限生效再啟動。前景 doctor 的呼叫環境不同，無法替代服務驗收。這是相同版本路徑的臨時套件重裝觀察，正式升級仍須另測。
