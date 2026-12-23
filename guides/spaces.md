# 切換指定螢幕的 Space

1. 執行 `win-keys monitors`，使用最左欄的快捷鍵編號 N，別把 Display ID 當成快捷鍵。螢幕按左緣從左至右排列，同位置由上到下。前九台可用，拔插或重排後重查。若只有一台，就用編號 1。
2. 請使用者按住左 Option 和主鍵盤數字 N。編號出現在目標螢幕中央。若游標或作用中視窗在別台螢幕，游標會移至目標中央。左右每個框代表還能切換一步。查詢失敗時也可能只有編號，不能據此斷定只有一個桌面。
3. 保持按住，按放 → 或 L 往右，← 或 J 往左。例如 `[2] □ □` 往右成功後成為 `□ [2] □`。切換期間提示暫時隱藏，查到最新排列後再顯示。邊界不循環。第一次先試一步，再試連按或換向，期間不要移動滑鼠。
4. 預設放開左 Option 或數字即隱藏，送完方向鍵後，只有原作用中螢幕仍在原 Space 才嘗試還原游標及焦點。加按 Shift 的方向鍵則嘗試將焦點轉至目標螢幕最前方視窗，游標留在目標螢幕。已切換 Space 後，仍按住左 Option + N 再按 I，可直接轉移鍵盤焦點（不再切換 Space）。無目標視窗或無法安全確認時不強制轉移焦點。拖曳、移動滑鼠或螢幕配置變更可能中止切換。

有編號但無法切換時，確認該側有其他 Space、「顯示器具有獨立的 Spaces」及 Mission Control 的 Control + ←／→ 已啟用。無編號時確認左 Option、數字有效、沒有 Command、Control 或右 Option，再讀 `win-keys --skill accessibility`。右 Option、無效編號或沒有選螢幕的 Option + 方向鍵及 J 保留原生行為；獨立 Option + L 仍鎖定，Option + E 仍開 Finder、Option + I 仍開啟系統設定。

使用 `win-keys focus-mode` 查看偏好，`win-keys focus-mode follow` 交換 Shift 與預設模式，`win-keys focus-mode preserve` 恢復預設。設定於服務重新啟動後生效。
