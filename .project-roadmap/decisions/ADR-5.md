---
schema_version: 1
kind: decision
id: ADR-5
title: 快捷鍵對應固定工作流程，設定最多開放功能分組開關
status: accepted
description: ''
refs:
- RM-1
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
created_at: 2026-12-22T03:15:39.987Z
updated_at: 2026-12-22T03:15:40.154Z
data:
  acceptance_class: attributed_decision
  accepted_by: Andrew
---

Andrew 指定 win-keys 維持精簡、單檔，讓使用者和 Agent 依同一套規則操作。每個快捷鍵封裝一個預先設計的工作流程，包含觸發條件、動作及結束方式。README、CLI --help 與 --skill 都要明示此定位。最多考慮整組功能啟停，參數與分組另議。不提供自訂綁鍵、巨集或腳本。需要自行定義快捷鍵和動作時，建議使用 Hammerspoon 等工具。
