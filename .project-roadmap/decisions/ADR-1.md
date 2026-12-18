---
schema_version: 1
kind: decision
id: ADR-1
title: 以單一 Rust 執行檔搭配 Homebrew Formula 管理服務
status: accepted
description: ''
refs:
- RM-1
paths:
- docs/poc.md
- docs/requirements.md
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
created_at: 2026-12-18T10:23:59.520Z
updated_at: 2026-12-18T10:23:59.705Z
data:
  acceptance_class: attributed_decision
  accepted_by: Andrew
---

Andrew 確認以自用為主並公開分享，優先維持單檔、低維護成本。Phase 1 透過 GitHub Release 發布 Apple Silicon macOS 的 ad hoc 簽章執行檔，由 andrew0928/tools 的 win-keys Formula 安裝、升級及移除。無需付費 Developer ID、Cask、App bundle 或額外 helper。

同一個 win-keys 提供 run、doctor、--help、--version。run 在前景執行，背景服務交給一般使用者的 brew services run / stop / info。第一版不自行管理 daemon、不做異常自動重啟。選單列與登入自動啟動延後。

使用者手動在 macOS 輔助使用授權 win-keys，接受更新後重新授權。服務必須在 Terminal 未獲授權時正常攔截快捷鍵及送鍵。此為待驗證的驗收條件。前景 doctor 只能說明當次執行環境，不可據此斷言服務已獲授權。若單檔方案不成立，先回報實測限制再討論替代方案。
