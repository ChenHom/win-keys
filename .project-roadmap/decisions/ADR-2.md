---
schema_version: 1
kind: decision
id: ADR-2
title: Option + E 每次按下新增一個獨立 Finder 視窗
status: accepted
description: ''
refs:
- S-4
- C-3
- C-2
- ADR-1
paths:
- docs/design/finder-windows.md
- docs/requirements.md
- docs/poc.md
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
created_at: 2026-12-19T10:01:51.989Z
updated_at: 2026-12-19T10:01:52.141Z
data:
  acceptance_class: attributed_decision
  accepted_by: Andrew
---

Andrew 於 2026-12-19 實測 S-4 初版後確認，按住 Option，按下 E、只放開 E 再按一次，應開兩個 Finder 視窗。這補充 C-3 的切到 Finder 行為。已有視窗時也要增開，不能只啟用舊視窗或增加分頁。沿用 C-2 的每次按下只觸發一次，沒有雙擊時限，也不要求先放開 Option。

以原生「新增 Finder 視窗」命令實現，沿用 Finder 設定的預設位置。命令僅送往系統 Finder，不向不確定的前景程式廣播。保留鎖定、權限及安全放行要求。
