---
schema_version: 1
kind: roadmap
id: RM-1
title: win-keys 開發順序
status: accepted
description: ''
refs: []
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
created_at: 2026-12-18T08:06:37.541Z
updated_at: 2026-12-18T08:06:51.423Z
data:
  acceptance_class: attributed_decision
  accepted_by: Andrew
---

依序完成以下三個階段。
1. 基本發布與常駐服務管理。使用者能安裝、啟停服務，並用 Option + E 開啟 Finder、Option + L 鎖定畫面。此階段放行多螢幕組合鍵。
2. 多螢幕 Space 切換。CLI 偵測各螢幕並顯示對應的快捷鍵編號 N，讓使用者確認 ID。左 Option + N + ←／→ 只切換指定螢幕，放鍵時依操作規格還原游標與焦點。
3. Agent Skill 支援。具體操作與介面待定。
