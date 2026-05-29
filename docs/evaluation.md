# docs/evaluation.md

## 目的

このドキュメントは、ローカル評価環境・seed方針・simulator.py・result.csv・提出判断の基本方針を定義する。

AGENTS.md はプロジェクト全体の基本ルールを定義する。  
workflow.md は実運用手順を定義する。  
evaluation.md は評価方法と評価結果の扱いを定義する。

---

## 評価の基本方針

ローカル評価では、同じコードを同じ条件で比較できることを重視する。

そのため、以下を固定する。

- テストケースseed
- Solver内部seed
- 評価に使う入力集合
- result.csv の形式
- stderr に出す result JSON の形式

スコア改善の判断は、原則として daily 評価の結果を基準にする。

---

## seed方針

seedは次の2種類を区別する。

1. テストケースseed
2. Solver内部seed

---

## テストケースseed

テストケースseedは、ローカル評価に使う入力ファイルを生成するためのseedである。

通常は以下の2種類を使う。

### quick

quick は、実装後の軽い動作確認に使う。

- seed: 0
- ケース数: 1件
- 入力例: `in/0000.txt`

主な用途:

- コンパイル後の軽い確認
- 入出力形式の確認
- 明らかなpanicや制約違反の検出
- result JSON が出ているかの確認
- 実行時間が極端に悪化していないかの確認

quick はスコア改善の判断には使わない。

### daily

daily は、通常のスコア比較に使う。

- seed: 0..149
- ケース数: 150件
- 入力例: `in/0000.txt` から `in/0149.txt`

主な用途:

- baseline とのスコア比較
- 平均スコアの確認
- 合計スコアの確認
- 実行時間の確認
- 悪化seedの確認
- 提出候補かどうかの判断

通常の改善判断は daily 評価を基準にする。

---

## Solver内部seed

Solver内部seedは、Solver内部の乱数に使うseedである。

対象例:

- 焼きなまし
- 山登りのランダム近傍
- 乱択初期解
- ランダムな候補順序
- ランダムなtie-break

Solver内部seedは、コード内のマジックナンバーで固定する。

例:

```rust
const SOLVER_SEED: u64 = 123456789;
```

基本方針:

- Solver内部seedは固定する
- 同じ入力・同じコードでは同じ出力になることを基本とする
- Solver内部seedを勝手に変更しない
- Solver内部seedの変更は、通常の実装変更とは分ける
- Solver内部seedを変更する場合は、変更理由・seed値・比較方法を明記する
- 提出版では、意図しない非決定性を入れない

---

## 入力seedとSolver内部seedの関係

テストケースseedとSolver内部seedは別物である。

例:

```text
入力seed 0   × Solver内部seed 固定
入力seed 1   × Solver内部seed 固定
入力seed 2   × Solver内部seed 固定
...
入力seed 149 × Solver内部seed 固定
```

入力ケースは変わるが、Solver内部の乱数seedは固定する。

---

## simulator.py の役割

simulator.py は、複数seedに対してSolverを実行し、結果を集計するために使う。

主な役割:

- `in/{seed:04}.txt` を入力としてSolverを実行する
- `out/{seed:04}.txt` にSolverの標準出力を保存する
- Solverのstderrから result JSON を読み取る
- seedごとのスコア・実行時間を集計する
- `result.csv` を出力する

---

## 入出力ディレクトリ

標準的なディレクトリ構成は以下とする。

```text
in/
  0000.txt
  0001.txt
  ...
  0149.txt

out/
  0000.txt
  0001.txt
  ...
  0149.txt

result.csv
```

---

## result JSON

Solverは、ローカル評価用にstderrへ result JSON を1行出力する。

例:

```json
{"score":123456}
```

基本ルール:

- result JSON はstderrへ出す
- stdoutには提出用の解答のみを出す
- result JSON の形式を勝手に変えない
- simulator.py が読み取れる形式を維持する
- 提出形式を壊さない

必要に応じて項目を追加してもよいが、その場合は simulator.py と result.csv の形式も合わせて更新する。

---

## result.csv

simulator.py は `result.csv` を出力する。

基本列:

```text
i,score,time
```

各列の意味:

- `i`: テストケースseed
- `score`: そのseedのスコア
- `time`: そのseedの実行時間

問題によって必要な補助情報が増えた場合は、列を追加してよい。  
ただし、列を追加する場合は result JSON、simulator.py、分析方法も合わせて更新する。

---

## 評価手順

### quick評価

quick評価は、実装後の軽い確認に使う。

確認すること:

- 実行できるか
- panicしないか
- 出力形式が壊れていないか
- result JSON が出ているか
- 実行時間が極端に悪化していないか

quick評価で問題があれば、daily評価に進まない。

### daily評価

daily評価は、通常のスコア比較に使う。

確認すること:

- 平均スコア
- 合計スコア
- seedごとのスコア
- 実行時間
- 悪化seed
- 改善seed
- baselineとの差分

daily評価の結果をもとに、Strategist が継続・撤退・次のTODOを判断する。

---

## スコア比較

スコア比較では、原則として baseline と daily 評価を比較する。

見るべき指標:

- 平均スコア
- 合計スコア
- 実行時間平均
- 実行時間最大
- 悪化seed数
- 大きく悪化したseed
- 大きく改善したseed

平均スコアが改善していても、一部seedで大きく悪化している場合は注意する。

---

## baseline

baseline は比較対象となる既存の安定版である。

baselineとして記録する内容:

- コミットまたは変更名
- daily平均スコア
- daily合計スコア
- 実行時間
- 提出スコア
- 提出順位
- 主な戦略

baselineは docs/scoreboard.md に記録する。

---

## 提出判断

提出は人間が行う。

提出候補の目安:

- daily評価でbaselineより改善している
- 実行時間に余裕がある
- 制約違反がない
- 出力形式が壊れていない
- Solver内部seedが意図通り固定されている
- スコア改善の理由がある程度説明できる

提出を避けるべき場合:

- quick評価で不安がある
- daily評価で大きく悪化するseedが多い
- 実行時間がギリギリ
- 制約違反の可能性がある
- 出力形式に不安がある
- スコア上昇理由が説明できない
- Solver内部seedを意図せず変更している

---

## 実験ログへの記録

実験結果は docs/log.md に記録する。

記録する内容:

- 日時
- 変更内容
- 評価種別
- 評価seed
- 平均スコア
- 合計スコア
- 実行時間
- baselineとの差分
- 悪化seed
- 考察
- 継続/撤退判断

実験結果の確定記録は、人間がローカルで実行し、result.csv を共有した後に行う。

---

## scoreboardへの記録

docs/scoreboard.md には、現在のベストと提出履歴を記録する。

記録する内容:

- 現在のローカルベスト
- 現在の提出ベスト
- 提出日時
- 提出スコア
- 暫定順位
- ローカルスコア
- ローカルと提出のズレ
- 採用中の戦略
- 次の方針

---

## 注意事項

- quickは動作確認用であり、スコア判断には使わない
- dailyを通常の比較基準とする
- Solver内部seedは固定する
- Solver内部seedを勝手に変えない
- result JSON形式を勝手に変えない
- stdoutには提出用出力のみを出す
- stderrのローカル評価用出力が提出形式を壊さないようにする
- 評価条件が変わった場合は、以前の結果と単純比較しない
