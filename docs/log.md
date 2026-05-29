# Log

## 2026-05-30 TODO 1: 種類順配送の最小合法解

### 変更内容

- AHC066 の入力形式 `N M T / v / h / b c d e` に対応。
- 壁情報からグラフを構築し、全マス始点 BFS で経路復元用 parent を作成。
- `k = 0..M-1` の順に、ボール位置へ移動して `S`、対応かごへ移動して `S` を出力。
- stdout は提出用操作列のみ、stderr は `{"score":...}` のみ。

### 評価

- quick: seed=0000(壁なし), 0001(壁あり)両方でOK
- daily: 実行OK

### 確認予定

- `cargo build --release` => OK
- quick seed で panic なし => OK
- `A <= T` => OK
- `V = M` => OK
- `simulator.py` が result JSON を読める => OK
