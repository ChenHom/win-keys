# S-16 螢幕編號兩側的 Space 提示（草稿）

按住左 Option + 1 時，使用者希望從方框看出還能往哪裡切換。例如第一台螢幕有三個 Space，左右各有一個時，顯示 `□ [1] □`，按 → 可往右切一格。[1] 固定在第一台螢幕中央，數字沿用 `win-keys monitors` 的快捷鍵編號。空框只描述該螢幕上的其他 Space。

## 顯示示意

以下先以每格代表一步示意。同側有多個 Space 時，另一個選項是每側最多一格，只表示能否往該方向切換。

```text
最左側       [1] □ □
中間       □ [1] □
最右側   □ □ [1]
只有一個     [1]
```

按住左 Option 和數字期間，方向鍵放開後仍顯示。以目標螢幕實際完成的切換更新方框，邊界、延遲或切換失敗時不可根據送鍵次數提前移動。放開左 Option 或數字即移除整組提示。只看提示時不移動游標、不搶焦點。

## 可行性與驗收

- [既有實驗](space-poc/README.md)透過 SkyLight 讀過清單和目前的 Space。正式版仍需評估相容性。[獨立 Spaces 設定](https://developer.apple.com/documentation/appkit/nsscreen/screenshaveseparatespaces)及[切換通知](https://developer.apple.com/documentation/appkit/nsworkspace/activespacedidchangenotification)本身不足以算出左右格數。優先做唯讀驗證，不改變原生切換方式。
- 比對左右邊界、僅一個 Space、全螢幕 App、不同螢幕各有不同數量、快速連按，以及從觸控板切換或在 Mission Control 重排後的結果。以實際可用方向鍵到達的順序為準。
- 編號先顯示，查詢不得阻塞快捷鍵。資料無法確認時保留原編號，清掉舊框。切換目標、放鍵或拔插螢幕後，遲到的結果不得重新顯示。
