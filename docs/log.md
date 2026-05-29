# Log

## 2026-05-30 TODO 3: result JSON に補助指標を追加

### 変更内容

- `src/main.rs` の result JSON に `V`, `M`, `A`, `T`, `expanded`, `slack`, `completed` を追加。
- `score` は従来通り必須項目として維持。
- stdout は提出用操作列のみを維持し、simulator.py は変更なし。

### 実装メモ

- 現時点ではマクロ未使用のため、`expanded = min(A, T)` とした。
- result JSON 出力前に、操作列を最大 `T` 手まで簡易シミュレーションして `V` を計算する。
- `score` は `V == M` なら `A`、そうでなければ `T * (M - V)`。

### 確認予定

- `cargo build --release` => OK
- quick seed で stderr JSON を確認 => OK
- `python .\simulator.py` => OK
- `result.csv` に補助列が追加されること => OK
- daily 150ケースで `completed` 全 true、`A <= T` 全 true、`expanded <= T` 全 true => OK
- `score 50eq` が引き続き表示されること => OK

### 結果

- daily 150ケースで `completed` は全て true。
- `V == M`、`A <= T`、`expanded <= T` は全 seed で成立。
- 最小 `slack` は seed 149 の 130。
- daily 合計スコアは 100,370、50ケース換算は 33,456.67。

## 2026-05-30 TODO 2: simulator.py に50ケース換算スコアを追加

### 変更内容

- `simulator.py` の集計表示に `score_sum * SCORE_EQUIVALENT_CASES / trial` による換算スコアを追加。
- `SCORE_EQUIVALENT_CASES = 50` を追加し、換算ケース数をファイル先頭で変更できるようにした。
- `DAILY_TRIAL = 150`、`result.csv`、Solver本体、result JSON 形式は変更なし。

### 確認予定

- `cargo build --release` => OK
- `python .\simulator.py` => OK
- 150ケース実行されること => OK
- `result.csv` が従来通り出力されること => OK
- 標準出力に `score 50eq: ...` が表示されること => OK

## 2026-05-30 TODO 1: 種類順配送の最小合法解

### 変更内容

- AHC066 の入力形式 `N M T / v / h / b c d e` に対応。
- 壁情報からグラフを構築し、全マス始点 BFS で経路復元用 parent を作成。
- `k = 0..M-1` の順に、ボール位置へ移動して `S`、対応かごへ移動して `S` を出力。
- stdout は提出用操作列のみ、stderr は `{"score":...}` のみ。

### 評価

- quick: seed=0000(壁なし), 0001(壁あり)両方でOK
- daily: seed=0..149, 150ケースで実行OK

### 確認状況

- quick では `A <= T` と `V = M` を確認済み。
- daily は 150 ケースで実行成功し、ざっと確認では問題なさそう。
- ただし、daily 全 seed の `A <= T` / `V = M` は現時点では機械的に確認できていない。
- 次の result JSON 補助指標追加で、daily 全 seed の `V`, `A`, `T`, `expanded`, `slack`, `completed` を確認する。

### daily結果

- ケース数: 150
- 合計スコア: 100,370
- 平均スコア: 669.13
- 50ケース換算スコア: 33,456.67
- 中央値: 550.5
- 最小スコア: 132
- 最大スコア: 2314
- 平均時間: 0.9530s
- 中央時間: 0.9008s
- 最大時間: 1.9202s
- 95パーセンタイル時間: 1.3407s

### 提出結果

- 提出スコア: 35,443
- 実行時間: 3 ms
- 暫定順位: 360 位
- 相対スコア: 15,464,051,338
- 暫定テストケース数: 50

### スコアが大きいseed

| seed | score | time |
|---:|---:|---:|
| 130 | 2314 | 1.1516s |
| 32 | 2306 | 1.4616s |
| 82 | 2104 | 1.2877s |
| 63 | 2072 | 0.7795s |
| 60 | 1997 | 0.8588s |
| 14 | 1865 | 1.5973s |
| 71 | 1777 | 1.2569s |
| 75 | 1703 | 0.8849s |
| 136 | 1697 | 0.9430s |
| 138 | 1691 | 0.7777s |

### スコアが小さいseed

| seed | score | time |
|---:|---:|---:|
| 37 | 132 | 0.8387s |
| 86 | 135 | 0.9388s |
| 25 | 142 | 0.8844s |
| 149 | 152 | 0.4870s |
| 9 | 160 | 0.7919s |
| 141 | 165 | 0.6826s |
| 121 | 167 | 1.1696s |
| 10 | 170 | 0.8690s |
| 85 | 176 | 0.7560s |
| 23 | 178 | 1.0763s |

### 考察

- 初回 baseline として、種類順配送の最小合法解は成立した。
- 提出も通っているため、有効提出として最低限の土台は確保できた。
- baseline 比較対象がまだないため、改善seed/悪化seedは未定義である。
- 今回の score が大きい seed は、今後の改善で重点的に見る候補とする。
- daily は 150 ケースで評価し続けるが、提出は 50 ケースであるため、scoreboard では 50 ケース換算スコアを併記して比較しやすくする。
- result.csv の列が `i,score,time` のみのため、`V`, `A`, `T`, 展開後基本操作回数, `T` 余裕の分布は分析できない。

### 継続/撤退判断

- 継続。
- TODO 1 は baseline 作成として成功。
- 次は TODO 2 として、simulator.py の集計表示に 50 ケース換算スコアを追加する。
- その次に、result JSON に補助指標を追加して daily 全 seed の全完了と `T` 余裕を確認する。
