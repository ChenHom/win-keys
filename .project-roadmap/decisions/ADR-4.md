---
schema_version: 1
kind: decision
id: ADR-4
title: 先發布可安裝版本，再跨機驗收與修正
status: accepted
description: ''
refs:
- RM-3
- S-10
- S-17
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
created_at: 2026-12-22T02:53:53.112Z
updated_at: 2026-12-22T02:53:53.292Z
data:
  acceptance_class: attributed_decision
  accepted_by: Andrew
---

Andrew 調整 RM-3 發布順序。個人工具以方便在其他機器安裝、回報及快速修正為優先。S-10 先做版本、文件、打包、Homebrew 驗證與正式發布。S-17 獨立追蹤完整實機驗收，未測項目照實列出，不阻擋發布。已知問題保留後續工作，收到回報可另發修正版。
