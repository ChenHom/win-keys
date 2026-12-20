---
schema_version: 1
kind: decision
id: ADR-3
title: 採用 MIT，保留可回溯的開發歷史與實驗
status: accepted
description: ''
refs:
- S-6
- S-5
- S-1
- S-3
paths:
- LICENSE
- Cargo.toml
- README.md
- docs/design/replay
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
created_at: 2026-12-20T15:56:51.887Z
updated_at: 2026-12-20T15:56:52.054Z
data:
  acceptance_class: attributed_decision
  accepted_by: Andrew Wu
---

Andrew Wu 希望公開開發過程，讓讀者可以對照部落格文章，查看當時的需求、實驗、失敗和修正。2026-12-20 確認以下範圍。

- 比照 [fit-fusion](https://github.com/andrew0928/fit-fusion/blob/main/LICENSE) 和 [WebServerClock](https://github.com/andrew0928/WebServerClock/blob/master/LICENSE)，原創程式碼與隨附文件採用 [MIT](../../LICENSE)，署名 `Copyright (c) 2026 Andrew Wu`。GitHub 帳號為 [andrew0928](https://github.com/andrew0928)。第三方元件與聲明沿用各自的授權。
- 保留分支、提交、合併、開發紀錄、工作環境與核對過的本機路徑。保留的內容會隨 Git 歷史公開。提交使用 GitHub noreply，所有歷史版本都要移除私人信箱及實機螢幕配置。引用時使用整理後的提交編號。實驗畫面裡原有的版本標記保留，另列對照。
- 保存 S-1 的左 Option 加螢幕編號與方向鍵實驗，以及 S-3 的前景 Option + E／L 計數視窗。兩者均為開發實驗，不隨常駐服務啟動。

本項決定只確定授權和公開內容。發行時要將 LICENSE 與第三方聲明一併納入套件，核對 Homebrew Formula 的授權、下載網址和校驗碼。公開庫位置、改變可見性、推送、建立 Release 和正式 Formula 仍依 S-6 另行確認。
