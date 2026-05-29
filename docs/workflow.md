# docs/workflow.md

## 目的

このドキュメントは、AHC参加中の実運用手順を定義する。

AGENTS.md はプロジェクト全体の基本ルールを定義する。  
workflow.md は、ChatGPT UIで考察・実装案作成・レビューを行い、人間がローカル環境で実行する前提で、実際の進め方を定義する。

---

## 前提

ChatGPT UI上のAIは、ローカル環境でのビルド・実行・提出を行わない。

AIが行うこと:

- 問題分析
- 戦略検討
- 実装案作成
- コードレビュー
- 実験結果の分析
- docs更新案の作成

人間が行うこと:

- Rustコードの反映
- cargo build --release
- ローカル実行
- simulator.py の実行
- result.csv の生成
- visualizer の確認
- git add / commit
- AtCoderへの提出

AIは、人間が実行するための手順・確認観点・更新案を提示する。

---

## 基本サイクル

通常の改善サイクルは以下の順で行う。

1. Strategist が現状を分析する
2. Strategist が次のTODO候補を提案する
3. 人間が docs/todo.md に実装するTODOを追加する
4. Implementer が docs/todo.md の先頭TODOのみ実装案を提示する
5. 人間がコードを反映する
6. 人間がローカルでコンパイル・実行する
7. 人間が simulator.py を実行して result.csv を生成する
8. 人間が result.csv や実行ログを共有する
9. Strategist が実験結果を分析する
10. Strategist が docs/log.md / docs/scoreboard.md の更新案を作る
11. 必要なら Reviewer が安全性を確認する
12. 人間がdocs更新・コミット・提出を判断する

---

## 開始直後の流れ

コンテスト開始直後は、問題理解と最小実行環境の構築を優先する。

1. 人間が問題文・制約・スコア式・提供ツールを取得する
2. Strategist が docs/problem.md のたたき台を作る
3. Strategist または Reviewer が docs/problem.md をレビューする
4. Implementer が最小合法解のコード案を作る
5. 人間がローカルでコンパイル・実行する
6. 人間が simulator.py または提供testerでスコアを確認する
7. 人間が visualizer で出力を確認する
8. Strategist が初期仮説を docs/hypotheses.md に整理する
9. Strategist が初期戦略を docs/strategy.md に整理する
10. Strategist が初期TODO候補を提案する
11. 人間が docs/todo.md に最初のタスクを追加する

開始直後は、スコアの高さよりも以下を優先する。

- 入出力が正しい
- 制約違反しない
- ローカル評価が動く
- result.csv が作れる
- visualizerで挙動を確認できる
- 最小の改善サイクルが回る

---

## Strategist サイクル

Strategist は、考察・分析・方針決定を担当する。

### 入力

基本的に以下を渡す。

- AGENTS.md またはその要約
- docs/problem.md
- docs/strategy.md
- docs/log.md の直近部分
- docs/scoreboard.md
- result.csv

必要に応じて以下も渡す。

- docs/hypotheses.md
- docs/evaluation.md
- visualizer結果
- 失敗ケースの入力・出力
- 上位者スコアや提出状況

### 出力

Strategist は以下を出力する。

- 現状分析
- スコア差分の解釈
- 弱点分析
- 次の改善案
- TODO候補
- docs更新案
- 継続・撤退判断
- コミットメッセージ案とコミット対象候補

### 注意

Strategist は直接コードを書かない。  
議論中の案はそのまま実装に流さず、実装する内容だけをTODOまたはImplementer向け指示に整理する。

---

## Implementer サイクル

Implementer は、docs/todo.md の先頭タスクのみ実装案を作成する。

### 入力

基本的に以下を渡す。

- AGENTS.md またはその要約
- docs/problem.md
- docs/strategy.md
- docs/todo.md
- docs/evaluation.md
- src/main.rs 全文

必要に応じて以下も渡す。

- simulator.py
- docs/log.md の直近部分

### 出力

Implementer は以下を出力する。

- 変更内容の3行以内の要約
- 実装方針
- 修正後コードまたは差分
- 人間が実行する確認手順
- 期待される確認観点
- 変更リスク
- docs/log.md の記録案
- コミットメッセージ案とコミット対象候補

### 禁止事項

Implementer は以下をしてはいけない。

- TODO以外の機能を実装する
- 現在渡された src/main.rs 以外をベースにする
- 古い会話のコードに戻す
- 入出力形式を勝手に変える
- result JSON の形式を勝手に変える
- Solver内部seedを勝手に変える
- 実験結果を確定情報として記録する

---

## 人間のローカル実行サイクル

Implementer のコード案を受け取った後、人間が以下を行う。

1. src/main.rs に変更を反映する
2. cargo build --release を実行する
3. コンパイルエラーがあればエラー全文を共有する
4. quick seedで軽く確認する
5. 問題なければ daily seedで評価する
6. result.csv を生成する
7. 必要なら visualizer で確認する
8. result.csv と気づいた点を共有する

コンパイルエラーが出た場合は、Implementer に以下を渡す。

- 最新の src/main.rs
- エラー全文
- 直前のTODO
- どこまで反映したか

スコアや実行時間が悪化した場合は、Strategist に以下を渡す。

- result.csv
- baselineのスコア
- 変更内容
- 気になるseed
- 実行時間の状況

---

## 実験結果分析サイクル

人間が result.csv を共有した後、Strategist が分析する。

### Strategist が見る観点

- 平均スコアは改善したか
- 合計スコアは改善したか
- median / min / max に異常はないか
- 悪化seedはどれか
- 改善seedはどれか
- 実行時間は安全か
- 改善理由は説明できるか
- 次に続ける価値があるか
- 撤退すべきか

### 出力

Strategist は以下を出す。

- 結果の要約
- 継続/撤退判断
- docs/log.md 更新案
- docs/scoreboard.md 更新案
- 次のTODO候補
- コミットメッセージ案とコミット対象候補

---

## Reviewer サイクル

Reviewer は必要な場合のみ使う。

### Reviewerを使うタイミング

- 提出前
- 大規模変更後
- スコアが急に上がったとき
- スコアが急に下がったとき
- 実行時間がギリギリになったとき
- 制約違反が疑われるとき
- result.csvに異常値があるとき
- 先祖返りや不要な複雑化が疑われるとき

### 入力

基本的に以下を渡す。

- src/main.rs
- 差分または変更内容
- result.csv
- docs/evaluation.md

必要に応じて以下も渡す。

- docs/problem.md
- 提出前チェックリスト
- エラー出力
- 失敗seedの入力・出力

### 出力

Reviewer は以下を出す。

- 潜在バグ
- 制約違反リスク
- 実行時間リスク
- 異常seed
- 提出前の注意点
- 修正が必要かどうか
- コミットメッセージ案とコミット対象候補

Reviewer は戦略変更を主目的にしない。  
戦略変更が必要な場合は、Strategist に戻す。

---

## 大規模変更・再設計サイクル

通常は小さな改善を優先する。  
ただし、既存設計では上位を狙うのが難しいと判断した場合、大規模変更・再設計モードに入る。

### 開始条件

以下のいずれかに当てはまる場合に検討する。

- 現在の戦略が明らかに頭打ち
- 問題構造の理解が変わった
- 状態表現がボトルネック
- スコア計算がボトルネック
- 探索設計がボトルネック
- 上位を狙うには既存設計では拡張困難
- 小改善を続けてもスコア上限が大きく伸びない

### 手順

1. Strategist が大規模変更の目的を説明する
2. Strategist が期待効果・実装コスト・リスクを整理する
3. 人間が実施するか承認する
4. baseline のスコア・速度・提出番号を記録する
5. 既存コードに戻せる状態を確保する
6. docs/todo.md に大規模変更用の最初の小タスクを追加する
7. Implementer が最小骨格の実装案を提示する
8. 人間がローカルでコンパイル・実行する
9. baseline と同じ固定seed集合で比較する
10. Strategist が継続・撤退を判断する
11. 失敗した場合も知見を docs/log.md または docs/hypotheses.md に残す

大規模変更でも、Implementer は一度に大きく書き換えすぎない。  
大規模変更を小さなTODOに分割して進める。

---

## 提出前サイクル

提出前チェックは人間が実行する。  
Reviewer は安全性確認を補助する。  
最終提出判断と提出操作は人間が行う。

### 人間が確認すること

- cargo build --release が成功する
- 制約違反がない
- 実行時間制限内
- メモリ制限内
- stdoutが提出形式のみ
- 不要なデバッグ出力がない
- stderrの出力が提出に影響しない
- result JSONやローカル実験用出力が提出形式を壊していない
- Solver内部seedが意図通り固定されている
- daily固定seedでbaseline以上または提出価値がある
- 必要なら Reviewer 確認済み

### Reviewerに渡すもの

- src/main.rs
- result.csv
- baselineとの比較
- 実行時間情報
- 提出前チェック結果
- 気になる点

### 提出後

提出後は以下を記録する。

- 提出日時
- 提出スコア
- 暫定順位
- ローカルスコア
- ローカルと提出のズレ
- 変更内容
- 次の方針

記録先:

- docs/scoreboard.md
- 必要に応じて docs/log.md

---

## ChatGPT UIでのファイル受け渡し方針

ChatGPT UIでは、毎回すべてのファイルを渡さない。  
現在の判断に必要なファイルだけを渡す。

### Strategist に渡す基本セット

- AGENTS.md または要約
- docs/problem.md
- docs/strategy.md
- docs/log.md の直近部分
- docs/scoreboard.md
- result.csv

### Implementer に渡す基本セット

- AGENTS.md または要約
- docs/problem.md
- docs/strategy.md
- docs/todo.md
- docs/evaluation.md
- src/main.rs 全文

### Reviewer に渡す基本セット

- src/main.rs
- 差分または変更内容
- result.csv
- docs/evaluation.md

### 注意

- 実装時は src/main.rs 全文を渡す
- 古いコードを混ぜない
- 古い会話ログを大量に渡さない
- 現在の docs/strategy.md を優先する
- docs/hypotheses.md は必要なときだけ渡す
- result.csv は実験結果分析やレビュー時に渡す

---

## docs更新の流れ

docs更新は原則として人間が反映する。  
AIは更新案を提示する。

### docs/problem.md

問題文の事実のみを記録する。  
開始直後に作成し、以後は原則として変更しない。

### docs/hypotheses.md

未検証アイデアを記録する。  
毎回読む必要はない。

### docs/strategy.md

現在採用中の戦略を記録する。  
Implementerはこの方針に従う。

### docs/todo.md

人間が最終決定して更新する。  
Implementerは先頭TODOのみ実装する。

### docs/log.md

実験ごとの履歴を記録する。  
人間が実行結果を共有した後、Strategistが更新案を作る。

### docs/scoreboard.md

現在のベスト、提出履歴、順位状況を記録する。  
Strategistが更新案を作る。

---

## コミット運用

AIはコミットを実行しない。  
人間が実行する。

各役割は作業完了時に以下を提示する。

- 変更内容の要約
- コミットメッセージ案
- コミット対象候補

例:

```bash
git add AGENTS.md docs/workflow.md
git commit -m "docs: clarify ChatGPT UI workflow"
```

コミットするかどうかは人間が判断する。
