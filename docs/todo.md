# AHC066 TODO: A - Macro Controller

## 位置づけ

このドキュメントは、AHC066 の実装タスクを管理するためのファイルである。

- Implementer は、未完了の先頭タスクのみを実装する。
- TODO は人間が最終判断して追加・並べ替え・完了欄への移動を行う。
- Strategist は TODO 候補を提案できるが、実装はしない。
- 実装後は、人間がローカルで `cargo build --release`、quick 評価、daily 評価を実行する。
- 実験結果は、共有後に Strategist が `docs/log.md` / `docs/scoreboard.md` の更新案へ整理する。
- TODO の状態は、未完了TODO / 保留TODO候補 / 完了TODO の置き場所で管理する。各項目に `状態: 完了` などの状態行は書かない。

---

## 未完了TODO



### 固定マクロ候補の派生を追加して比較する

目的:

* 固定マクロプリミティブ候補の採用が提出でも大きく有効だったため、候補マクロを拡張して追加改善を狙う。
* 現在強かった `FFFFFFFFR`, `FFFFFFR`, `FFFFRF`, `FFFFLF` 周辺の派生を追加し、より良い固定マクロを探す。

背景:

* 現在の固定マクロ最良は、長めの直進 + 回転系に集中している。
* 特に `FFFFFFFFR`, `FFFFFFR`, `FFFFRF`, `FFFFLF` が強かった。
* `F` が壁で止まる仕様を活かした `F^kR`, `F^kRF`, `F^kL`, `F^kLF` 系が有望。

実装内容:

* 現在の固定マクロ候補に派生候補を追加する。
* 候補例:

  * `FFFFFR`
  * `FFFFFFFR`
  * `FFFFFFFFFR`
  * `FFFFFRF`
  * `FFFFFFRF`
  * `FFFFFFFRF`
  * `FFFFFFFFRF`
  * `FFFFFL`
  * `FFFFFFFL`
  * `FFFFFFLF`
  * `FFFFFFFLF`
* 追加候補を含めて固定マクロ best を比較する。
* 初回は分析のみでも、候補比較採用でもよい。
* 候補数が増えすぎる場合は、強い候補セットと派生候補セットを分けて比較する。

確認観点:

* daily 合計 `38,086` より改善するか。
* どの派生候補が採用されるか。
* 実行時間が許容範囲か。
* 候補数を増やしたことでTLEリスクが出ないか。

### route_bias の派生優先順を比較する

目的:

* 現在の route_bias は、最短距離を保てる次マスの中から「直進、右折、Uターン、左折」の順で優先している。
* この優先順が最適とは限らないため、複数の tie-break 派生を比較して追加改善を狙う。
* route_bias が有効だったため、同系統の小変更でさらに改善できる可能性がある。

実装内容:

* タスク順序・探索ロジックは変更しない。
* 複数の経路復元優先順を候補として生成する。

  * 例:

    * `F, R, B, L` 現在採用
    * `F, R, L, B`
    * `F, L, R, B`
    * `R, F, B, L`
    * `F` 継続をさらに強くする候補
* 各候補に1マクロ後処理圧縮を適用し、scoreを比較する。
* 初回は分析のみでもよい。
* 有望なら、現行候補・route_bias候補・派生候補の良い方を採用するアンサンブルへ進む。

追加 result JSON 候補:

* `route_variant_best_id`
* `route_variant_best_score`
* `route_variant_gain_vs_current`
* `route_variant_candidate_count`
* `route_variant_selected`

確認観点:

* 現在の route_bias 採用版 daily 合計 `44,046` より改善する候補があるか。
* 改善 seed / 悪化 seed の分布。
* 実行時間が増えすぎないか。
* 候補数を増やした場合でも提出時間が安全か。

### 提出用に重い分析ログを無効化する

目的:

* 実装過程で追加した分析処理が多くなっており、局所的に実行時間が 2 秒を超えるケースもあった。
* 提出用コードでは、スコアに影響しない重い分析処理を無効化し、実行時間を安全側に戻す。
* 次の提出候補を作る前に、不要な分析ログを切れる状態にする。

実装内容:

* コード内定数で分析ログの有効/無効を切り替えられるようにする。
* 提出用では、以下のようなスコアに影響しない分析処理を無効化する。

  * `macro2_*` 追加分析
  * `multi_macro_*` 分析
  * `macro2_safe_*` 分析
  * `macro2_switch_*` 分析
  * `r_only_*` 分析
  * 詳細な `route_bias_*` パターン分析
* スコアに必要な処理は残す。

  * 現行候補生成
  * route_bias候補生成
  * 各候補への1マクロ後処理圧縮
  * 候補比較と採用
  * 採用後の `score`, `A`, `expanded`, `completed`, `slack`
* result JSON は、提出前確認に必要な最小限を維持する。

確認観点:

* daily 合計が新 baseline `44,046` から変わらないこと。
* completed 150/150。
* `V == M`, `A <= T`, `expanded <= T` が全 seed で成立すること。
* 実行時間が十分安全になること。
* stdout が提出用操作列のみであること。

### 区間分割型2マクロ圧縮を実適用する

目的:
- 区間分割型の複数マクロ候補分析で有望性が確認できた場合に、まず `MAX_MACRO_PHASES = 2` に限定して実際に出力列を短縮する。
- 2個目マクロを単純に後付けするのではなく、各マクロの有効区間を分けて、後続 `P` の参照先破壊を避ける。

実装内容:
- 分析で選ばれた2つのマクロフェーズを時系列順に並べる。
- 各フェーズの先頭で `M + pattern + M` を出力し、そのフェーズ内の非重複出現を `P` に置換する。
- 次フェーズのマクロ登録後は、前フェーズの `P` を使わない構造にする。
- 圧縮後の出力列に対して、`A`, `expanded`, `completed`, `score` を再計算する。
- 不安全な場合は既存の1マクロ圧縮結果へフォールバックする。
- stdout / result JSON / simulator.py の仕様は維持する。

確認観点:
- daily 150ケースで `completed` 全 true。
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true。
- 現在ベスト daily 合計 `47,069` より改善するか。
- 1マクロ圧縮結果と比べた追加 saving が、分析値と整合するか。
- 既存 `P` の参照先破壊による異常がないか。
- 実行時間が安全か。

### 複数マクロ圧縮を `MAX_MACRO_PHASES = 3, 4` に拡張する

目的:
- 区間分割型2マクロ圧縮が有効な場合に、同じ構造を3個目・4個目のマクロへ拡張する。
- 2個目専用の特殊実装ではなく、フェーズ数を定数で制御できる形にする。

実装内容:
- `MAX_MACRO_PHASES` を定数化する。
- 区間DPまたは候補組合せ選択を、任意のフェーズ数に対応させる。
- 選ばれたフェーズを時系列順に出力へ反映する。
- 圧縮後の出力列を再シミュレーションし、安全な場合のみ採用する。
- 実行時間が厳しい場合は、候補数・pattern 長・フェーズ数を制限する。

確認観点:
- `MAX_MACRO_PHASES = 2` から 3, 4 に増やしたとき、daily score がさらに改善するか。
- 追加フェーズの効果が実行時間と実装複雑度に見合うか。
- `completed`, `A <= T`, `expanded <= T` を維持できるか。
- 提出時間に十分な余裕があるか。

### 再帰的・多層マクロ構築を分析する

目的:
- 記録中に `P` を使い、既存マクロを素材として新しい長いマクロを短く登録する余地を調べる。
- 区間分割型の完全一致圧縮だけでは回収できない繰り返しを圧縮できるか検討する。

実装内容:
- 既存マクロを `P` で再生しながら、新マクロを登録するパターンを分析する。
- 例: 既存マクロが `abc` のとき、`M P P d M` により `abcabcd` のような新マクロを短く構築できるかを見る。
- まずは分析のみで、stdout は変更しない。
- 展開後基本操作列と登録マクロ内容が壊れない検証方法を整理する。

確認観点:
- 再帰的構築により、通常の区間分割型より大きい saving が見込めるか。
- 実装・検証コストに見合うか。
- `P` の参照先変更を安全に追跡できるか。

### マクロを意識したタスク順序・経路設計を検討する

目的:
- 単純に短い操作列を作るだけでなく、マクロで短縮しやすい操作列を意図的に作る。
- 後処理マクロ圧縮の限界が見えた後に、生成側をマクロに寄せてスコア上限を上げる。

実装内容:
- 局所探索の評価関数に、マクロ候補の推定削減量や圧縮後出力長を入れることを検討する。
- 少し遠回りしてでも、同じ操作列パターンが増える順序や経路を評価する。
- 同じ最短距離経路が複数ある場合、マクロ候補を増やす経路選択を検討する。
- 実装前に、複数マクロ候補分析と複数マクロ圧縮の結果を確認する。

確認観点:
- 基本操作列長だけを最小化する場合より、マクロ圧縮後の出力列長が短くなるか。
- マクロ候補の数や推定削減量が増えるか。
- 実行時間と実装複雑度に見合う改善があるか。

### 距離貪欲と向き込み貪欲の良い方を採用する

目的:
- 距離貪欲と向き込み貪欲は seed によって優劣が分かれる。
- 両方の候補解を生成し、実際の `score` または `A` が小さい方を採用する。
- ただし、これは本質的改善ではなくアンサンブルであるため、提出前の最後の一手として扱う。

実装内容:
- 距離ベース pickup + delivery 貪欲で候補操作列を生成する。
- 向き変更込み pickup + delivery 貪欲で候補操作列を生成する。
- 各候補について `score`, `completed`, `A`, `expanded`, `slack` を計算する。
- `completed` を優先し、両方 completed なら `score` が小さい方を採用する。
- 同点なら距離貪欲を採用する。
- stdout / result JSON / simulator.py の仕様は維持する。

確認観点:
- daily 150ケースで `completed` が全て true。
- `A <= T`, `expanded <= T` が全て true。
- 現在ベストに対して安定改善するか。
- 提出直前の安定改善として有効か。

---

## 保留TODO候補

以下は現時点では未採用。上記 TODO の結果を見てから、人間が追加判断する。

### reverse / rotate / 小区間再配置の局所探索

- `swap` / `insert` 局所探索の効果を確認した後に検討する。
- `reverse(l, r)`, `rotate(l, r)`, 小区間 shuffle などで、タスク順序の改善幅が増えるか確認する。
- 評価が重い場合は探索回数制限や差分評価を検討する。

### 未完了 seed の原因分析

- 配送やマクロ圧縮で `V < M` が出た場合のみ優先度を上げる。
- `T` 不足なのか、実装バグなのか、`S` の扱いなのかを切り分ける。

### 手持ち交換を使った配送短縮

- 単純配送・順序改善・向き改善・マクロ圧縮で baseline を作った後に検討する。
- 正しいかご上のボールを壊すリスクがあるため、初期段階では扱わない。

### 段階的・再帰的マクロ拡張

- 1マクロ後処理圧縮で効果が見えた後に検討する。
- 記録中 `P` を用いて長いマクロをさらに短く登録する方向。
- 実行される基本操作列と出力列長の関係が壊れやすいため、検証手順を明確にしてから扱う。

### マクロ前提のルート設計・斜め周期移動

- 後処理マクロ圧縮で限界が見えた後に検討する。
- 配送制約と `T` 制約への影響が大きいため、低優先とする。

---

## 完了TODO

### 提出用に重い分析ログを無効化・整理する

目的:

* 固定マクロプリミティブ候補の採用により、提出 score は `13,325` まで改善した。
* 一方で、これまでの検証過程で `macro2_*`, `multi_macro_*`, `macro2_safe_*`, `macro2_switch_*`, `r_only_*`, 詳細な `route_bias_*`, 詳細な `fixed_macro_*` などの分析コードが増えている。
* 今後の改善を安全に進めるため、スコアに影響しない重い分析処理を無効化し、提出用 baseline を軽くする。
* スコアを維持したまま、実行時間・コード複雑度・バグリスクを下げる。

背景:

* 現在の提出結果は `score = 13,325`, `time = 627 ms`, `rank = 331`, `relative score = 36,185,258,595`。
* local daily は `38,086`, 50ケース換算は `12,695.33`。
* 固定マクロプリミティブは 145/150 seed で採用され、主戦略になった。
* 次に固定マクロ派生や固定マクロ前提探索へ進むためには、不要な分析ログを整理しておく方がよい。

実装内容:

* コード内定数で、分析ログの有効/無効を切り替えられるようにする。
* 提出用では、スコアに影響しない分析処理を無効化する。
* 無効化候補:

  * `macro2_*` 追加分析
  * `multi_macro_*` 分析
  * `macro2_safe_*` 分析
  * `macro2_switch_*` 分析
  * `r_only_*` 分析
  * 詳細な `route_bias_*` パターン分析
  * 詳細な `fixed_macro_*` 分析のうち、採用に不要なもの
* 残すべき処理:

  * baseline 候補生成
  * route_bias 候補生成
  * baseline と route_bias の候補比較
  * 固定マクロプリミティブ候補生成
  * baseline と fixed_macro の候補比較
  * 採用候補の `score`, `A`, `expanded`, `completed`, `slack`, `V`
  * `fixed_macro_selected`
  * `fixed_macro_selected_name`
  * `candidate_baseline_score`
  * `candidate_fixed_macro_score`
* stdout は採用候補の操作列のみを維持する。
* result JSON は提出前確認に必要な最小限を維持する。
* スコアに影響する候補生成・採用ロジックは変更しない。

確認観点:

* daily 合計が現在 baseline `38,086` から変わらないこと。
* 50ケース換算が `12,695.33` 付近で変わらないこと。
* completed 150/150。
* `V == M`, `A <= T`, `expanded <= T` が全 seed で成立すること。
* `fixed_macro_selected` の seed数が 145/150 付近で変わらないこと。
* 実行時間が改善すること。
* stdout が提出用操作列のみであること。
* result JSON が最低限の確認に十分であること。

次の判断:

* スコア維持かつ実行時間が改善すれば、この整理版を新 baseline とする。
* その後、固定マクロ候補の派生追加、候補セット比較、固定マクロ前提の探索強化へ進む。

### 固定マクロプリミティブ候補を採用する

目的:

* 固定マクロプリミティブによる経路生成分析で、固定マクロ候補が daily 合計 38,088 相当まで改善することが分かった。
* baseline と固定マクロ候補の良い方を採用すれば、推定 daily 合計は 38,086 となる。
* この候補を実際に stdout に採用できるようにする。

実装内容:

* 現在の SA8000 + route_bias baseline 候補を生成する。
* 固定マクロプリミティブ候補を生成する。
* 各候補について `score`, `A`, `expanded`, `completed`, `slack` を計算する。
* `completed && A <= T && expanded <= T` を満たす safe 候補だけを採用対象にする。
* baseline と fixed_macro 候補の両方が safe なら、score が小さい方を採用する。
* 同点なら baseline を採用する。
* stdout には採用候補の操作列のみを出力する。
* result JSON の `score`, `A`, `expanded`, `completed`, `slack` は採用候補に対する値にする。
* result JSON に `fixed_macro_selected`, `candidate_fixed_macro_score`, `candidate_baseline_score` などを追加する。

追加 result JSON 候補:

* `fixed_macro_selected`
* `fixed_macro_selected_gain`
* `candidate_baseline_score`
* `candidate_fixed_macro_score`
* `candidate_baseline_completed`
* `candidate_fixed_macro_completed`
* `candidate_baseline_A`
* `candidate_fixed_macro_A`
* `candidate_baseline_expanded`
* `candidate_fixed_macro_expanded`
* `candidate_baseline_slack`
* `candidate_fixed_macro_slack`
* `fixed_macro_selected_name`

確認観点:

* daily 合計が baseline `43,871` より大きく改善すること。
* 目安として daily 合計 `38,086` 付近になること。
* completed 150/150。
* `V == M`, `A <= T`, `expanded <= T` が全 seed で成立すること。
* 実行時間が提出可能な範囲に収まること。
* 重ければ、固定マクロ候補を強いものに絞る。

  * 優先候補: `FFFFFFFFR`, `FFFFFFR`, `FFFFRF`, `FFFFLF`, `FFFFR`, `FFFFFF`, `FFFF`
* stdout が採用候補の操作列のみであること。

### 固定マクロプリミティブによる経路生成を分析する

目的:
- 後処理でマクロ候補を探すのではなく、先に使うマクロ形を決め、そのマクロを使いやすい経路を生成できるか確認する。
- 固定マクロを `P` として扱い、各移動を `F/R/L/P` で構成した場合に、出力長 `A` を短縮できるか分析する。
- 壁にぶつかった `F` は移動しない仕様を利用し、長い `F^k` や `F^kR` 系マクロが汎用的な移動プリミティブになるか検証する。

背景:
- route_bias 採用版は local daily `43,871`、提出 score `15,454` まで改善した。
- しかし、1位推定は50ケース平均 A 約 `206` 程度であり、現状とはまだ大きな差がある。
- 後処理マクロ追加、2フェーズ切替、安全区間2マクロなどは改善幅が小さく、後処理だけでは限界が見えている。
- 次は、マクロを前提に経路生成する方向を検証する。

実装内容:
- まずはタスク順序は現行の最良順序を使う。
- 候補マクロを手作りで複数定義する。
- 候補には、直進のみの `F^k` 系と、直進後に右折する `F^kR` / `F^kRF` 系を含める。
  - 例: `FF`, `FFF`, `FFFF`, `FFFFFF`, `FFFFFFFF`
  - 例: `FFFR`, `FFFFR`, `FFFFRF`, `FFFFFFR`, `FFFFFFFFR`
  - 比較用に `FFFL`, `FFFFL`, `FFFFLF` も候補に入れてよい。
- 各候補マクロについて、最初に `M macro M` を登録したと仮定する。
- 各移動 `current -> target` を、基本操作 `F/R/L` と `P` を使って、出力長が短くなるように生成する。
- 状態は `(位置, 向き)` とし、`P` はマクロを展開実行した後の状態へ遷移する。
- `P` 遷移では、マクロ内の `F` が壁に当たった場合は移動せず、その場に留まる仕様を正しく反映する。
- 生成した候補解について、`A`, `expanded`, `completed`, `score` を計算する。
- 今回は分析または別候補評価のみで、現行出力を置き換えない。
- result JSON に候補ごとの最良値を出す。

追加 result JSON 候補:
- `fixed_macro_best_name`
- `fixed_macro_best_score`
- `fixed_macro_best_A`
- `fixed_macro_best_expanded`
- `fixed_macro_best_completed`
- `fixed_macro_best_slack`
- `fixed_macro_gain_vs_current`
- `fixed_macro_candidate_count`
- `fixed_macro_best_use_count`
- `fixed_macro_best_def_len`

確認観点:
- 固定マクロ経路候補が、route_bias + SA8000 baseline daily 合計 `43,871` に近づくか、または一部 seed で改善するか。
- `F^k` 系と `F^kR` 系のどちらが有効か。
- `expanded <= T` を満たせるか。
- `P` 使用回数が十分あるか。
- 壁にぶつかって止まる `F^k` が汎用プリミティブとして効くか。
- 有効なら、次に候補比較採用またはタスク順序探索への統合を検討する。

### route_bias 採用版を baseline として探索強化する

目的:

* 右回り・直進継続寄せ候補の採用により、提出 score が `16,406 -> 15,454` に改善した。
* 実行時間は提出で `421 ms` とまだ余裕があるため、新 baseline 上で局所探索・焼きなましの強化余地を確認する。
* route_bias 採用後の評価で、タスク順序探索をもう少し強めることで追加改善できるか検証する。

背景:

* 現在の新 baseline は、現行候補と route_bias 候補を両方生成し、良い方を採用する方式。
* local daily 合計は `44,046`、50ケース換算は `14,682.00`。
* 提出 score は `15,454`、実行時間は `421 ms`。
* 以前の探索パラメータは、route_bias 採用前の評価に対して調整されていた。
* route_bias 採用後は候補生成・評価の性質が変わっているため、探索強化を再評価する価値がある。

実装内容:

* まずは実装変更を小さくし、探索パラメータだけを調整する。
* 候補:

  * SA iter を増やす。
  * SA 温度を route_bias 採用後のスコア差に合わせて再調整する。
  * swap / insert 比率を再確認する。
  * LOCAL_SEARCH_MAX_PASSES を増やす。
* stdout、result JSON、simulator.py の仕様は壊さない。
* Solver内部seedは変更しない。
* 変更は1回につき1〜2パラメータに留め、dailyで比較できるようにする。

確認観点:

* daily 150ケースで `completed` 全 true。
* `V == M`, `A <= T`, `expanded <= T` が全 seed で成立すること。
* 新 baseline daily 合計 `44,046` より改善するか。
* 50ケース換算 `14,682.00` より改善するか。
* 実行時間が提出安全圏に収まるか。
* 改善 seed / 悪化 seed の分布。
* route_bias 採用数が大きく変わるか。

次の判断:

* 探索強化で改善するなら、提出候補にする。
* 改善が小さい、または時間が重い場合は撤退し、固定マクロプリミティブ経路生成へ進む。

### 右回り・直進継続寄せ候補を採用する

目的:

* 右回り・直進継続寄せ経路候補が、現行候補より daily 合計で 3,001 相当改善することが分かった。
* ただし少数 seed では悪化するため、現行候補と右回り寄せ候補を比較し、良い方を採用する。
* 安全性を保ちながら、経路生成時点でマクロ化しやすい操作列を使う。

実装内容:

* 現行候補と右回り・直進継続寄せ候補を両方生成する。
* それぞれに既存の1マクロ後処理圧縮を適用する。
* 各候補について `score`, `A`, `expanded`, `completed`, `slack` を計算する。
* `completed` を優先し、両方 completed なら `score` が小さい方を採用する。
* 同点なら現行候補を採用する。
* stdout には採用した候補の操作列を出力する。
* result JSON に、どちらを採用したかを出す。

追加 result JSON 候補:

* `route_bias_selected`
* `route_bias_selected_gain`
* `candidate_current_score`
* `candidate_route_bias_score`
* `candidate_current_completed`
* `candidate_route_bias_completed`

確認観点:

* daily 150ケースで `completed` 全 true。
* daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true。
* daily 合計が現行 `47,069` より改善すること。
* 目安として、daily 合計 `44,046` 付近になること。
* 実行時間が安全であること。
* stdout が採用候補の操作列のみになっていること。

### 経路生成時点で右回り・直進継続に寄せる

目的:
- 後処理で `L -> RRR` に変換するR縛りは悪化したが、`FFR`, `FFFR`, `FFFFR`, `FFFFRF` 系のパターンは多く出現していた。
- そこで、既存経路を後から変換するのではなく、経路生成時点で直進継続・右回りに寄せ、マクロ化しやすい操作列を作れるか確認する。
- 基本操作列長を大きく悪化させず、マクロ候補の一致率を上げることを狙う。

実装内容:
- まずはタスク順序・探索ロジックは変更しない。
- 各移動の経路生成または経路復元の tie-break を変更する。
- 同じ距離または同程度の操作数の経路が複数ある場合に、以下を優先する。
  - 直進が長く続く経路
  - `L` より `R` を使う経路
  - `FFR`, `FFFR`, `FFFFR` 系が増えやすい経路
- 既存の `append_move()` や BFS 復元部分を最小差分で変更する。
- stdout は変更後の候補解を出してよいが、必ず既存版との比較ログを出す。
- 不安がある場合は、まず現行解と右回り寄せ解の両方を生成し、score が良い方を採用する候補比較方式にする。

追加 result JSON 候補:
- `route_bias_enabled`
- `route_bias_base_len`
- `route_bias_output_len_after_macro`
- `route_bias_macro_best_len`
- `route_bias_macro_best_occ`
- `route_bias_macro_best_saving`
- `route_bias_gain_vs_current`
- `route_bias_pattern_ffr_occ`
- `route_bias_pattern_fffr_occ`
- `route_bias_pattern_ffffr_occ`
- `route_bias_pattern_ffffrf_occ`
- `route_bias_completed`
- `route_bias_expanded`
- `route_bias_slack`

確認観点:
- daily 150ケースで `completed` 全 true。
- `V == M`, `A <= T`, `expanded <= T` が全 seed で成立すること。
- 現行の daily 合計 `47,069` より改善するか。
- 悪化する seed が多すぎないか。
- `macro_best_saving` や `FFFFR` 系出現回数が増えるか。
- 基本操作列長が大きく悪化していないか。
- 実行時間が安全か。

次の判断:
- 改善するなら、右回り・直進継続寄せを採用する。
- 一部 seed のみ改善するなら、現行経路と右回り寄せ経路の良い方を採用するアンサンブルを検討する。
- ほぼ効果がない場合は、固定マクロプリミティブ経路生成へ進む。

### R縛り操作列のマクロ圧縮効果を分析する

目的:
- 現在の基本操作列では `R` / `L` が混在しているため、曲がりを含むマクロ候補が分散している可能性がある。
- `L` を `RRR` に置換して右回りに統一することで、`FFR`, `FFFR`, `FFFFR` などのマクロ一致率が上がるか確認する。
- 基本操作列は長くなるが、マクロ圧縮後の出力長が短くなる可能性を検証する。

実装内容:
- 現在の最終基本操作列を生成する。
- その列に対して `L -> RRR` の変換を行い、R縛り基本操作列を作る。
- R縛り基本操作列に対して、既存の `macro_best_*` 分析を行う。
- 可能なら、既存の1マクロ後処理圧縮も適用し、出力長を比較する。
- 今回はまず分析または候補評価のみで、現行出力を置き換えるかは安全確認後に判断する。
- stdout、既存の現行解、既存 result JSON は壊さない。

追加 result JSON 候補:
- `r_only_base_len`
- `r_only_len_increase`
- `r_only_macro_best_len`
- `r_only_macro_best_occ`
- `r_only_macro_best_saving`
- `r_only_output_len_after_macro`
- `r_only_gain_vs_current`
- `r_only_completed`
- `r_only_expanded`
- `r_only_slack`

確認観点:
- `L -> RRR` による基本操作列の増加量がどの程度か。
- `r_only_macro_best_saving` が現行の `macro_best_saving` よりどれだけ増えるか。
- `r_only_output_len_after_macro` が現在の1マクロ圧縮後スコアより改善する seed があるか。
- daily 合計で改善するか。
- `expanded <= T` を満たすか。
- R縛りで `FFFFR` 系・`FFFR` 系の候補が強くなるか。

### 既存1マクロの使用区間を打ち切る2フェーズ再構成を分析する

目的:

* 1マクロ適用後の出力列全体には追加マクロ候補が残っているが、最後の既存 `P` より後ろだけでは安全区間が短すぎて効果がなかった。
* そこで、既存1マクロの使用を途中で打ち切り、それ以降の区間を2個目マクロで再圧縮する方式を分析する。
* いきなり2個目マクロを適用せず、切替位置ごとの推定 saving をログで確認する。

背景:

* 1マクロ適用後の追加分析では、`macro2_best_saving` 合計が `5,434`、`macro2_basic_best_saving` 合計が `4,993` 残っていた。
* しかし、最後の既存 `P` より後ろだけを安全区間にした分析では、`macro2_safe_best_saving` 合計は `9` に留まった。
* つまり、2個目マクロ候補は主に既存 `P` が残っている途中区間にある。
* 既存 `P` を壊さず末尾だけを使う方式では不十分であり、既存1マクロの使用区間を途中で終了して2個目マクロへ切り替える必要がある。

実装内容:

* 1マクロ後処理圧縮後の出力列を対象にする。
* ある切替位置 `cut` を決める。
* `cut` より前では既存1マクロ圧縮後の出力列をそのまま使う。
* `cut` 以降では、既存 `P` をそのまま使わず、対応する基本操作列に展開して扱う。
* その後半区間に対して、`F/R/L/S` の基本操作のみを候補として2個目マクロ候補分析を行う。
* 各 `cut` について、以下を見積もる。

  * `cut` 以降の既存 `P` を展開に戻すことで失う saving
  * 後半区間で2個目マクロにより得られる saving
  * 差し引きの net saving
* 今回は分析のみで、stdout は変更しない。
* score、A、expanded、completed、既存1マクロ圧縮処理は変更しない。

追加 result JSON 候補:

* `macro2_switch_best_net_saving`
* `macro2_switch_best_cut`
* `macro2_switch_second_saving`
* `macro2_switch_lost_p_saving`
* `macro2_switch_best_len`
* `macro2_switch_best_occ`
* `macro2_switch_candidate_count`
* `macro2_switch_profitable_count`
* `macro2_switch_eval_count`

確認観点:

* daily 合計スコアが現在ベスト `47,069` から変わらないこと。
* daily 150ケースで `completed` 全 true。
* daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true。
* `macro2_switch_best_net_saving` がどの程度あるか。
* `macro2_switch_best_net_saving > 0` の seed がどれくらいあるか。
* 既存 `P` を捨てる損失より、2個目マクロで得られる saving が上回るケースがあるか。
* net saving が十分大きければ、次に2フェーズ再構成を実適用する。
* net saving が小さい場合は、再帰的・多層マクロ構築またはマクロを意識した経路設計へ進む。

次の判断:

* `macro2_switch_best_net_saving` が十分大きければ、2フェーズ再構成の実適用へ進む。
* 小さい場合は、2個目マクロの単純切替では不十分と判断し、再帰的・多層マクロ構築候補を分析する。

### 安全区間に限定した2個目マクロ候補を分析する

目的:

* 1マクロ後処理圧縮後の出力列に残っている追加マクロ候補を、安全に回収できるか確認する。
* 既存の1マクロ `P` の参照先を壊さない範囲に限定した場合、2個目マクロでどの程度 saving が見込めるか分析する。
* いきなり2個目マクロを適用せず、まず安全区間制約を入れた分析ログだけを追加する。

背景:

* 1マクロ適用後の追加分析では、`macro2_best_saving` 合計が `5,434`、`macro2_basic_best_saving` 合計が `4,993` 残っていた。
* 一方で、圧縮前の基本操作列に対する区間分割型の複数マクロ候補分析では、既存1マクロ候補からの追加 gain は daily 合計で最大 `+16` 程度に留まった。
* そのため、次は圧縮前の基本操作列ではなく、1マクロ適用後の `M` / `P` を含む最終出力列を対象にする。
* ただし `P` は最後に登録されたマクロを再生するため、2個目マクロ登録後に既存 `P` が残ると参照先が変わり、出力の意味が壊れる可能性がある。

実装内容:

* 1マクロ後処理圧縮後の最終出力列を解析する。
* 既存の1マクロ登録区間 `M ... M` と、その後の `P` の位置を把握する。
* 新しい2個目マクロを登録しても、既存 `P` の参照先を壊さない安全区間を定義する。
* 初回は、安全性重視で候補部分列を `F`, `R`, `L`, `S` の基本操作のみで構成されるものに限定する。
* 安全区間内だけを対象に、既存の `macro_best_*` と同じ非重複出現回数・saving式で2個目マクロ候補を分析する。
* 今回は分析のみで、stdout は変更しない。
* score、A、expanded、completed、既存1マクロ圧縮処理は変更しない。
* result JSON に安全候補用の項目を追加する。

安全区間の考え方:

* 2個目マクロを登録した後に、既存1マクロを再生するための `P` が残っていない区間を安全とみなす。
* つまり、2個目マクロ登録後に既存 `P` の意味が変わっても、それを使わないなら安全とする。
* 最初はこの強い制約で分析し、削減余地が十分あるかを見る。
* 必要なら次段階で、既存 `P` を壊しても出力列全体を再構成する方式を検討する。

追加 result JSON 候補:

* `macro2_safe_best_len`
* `macro2_safe_best_occ`
* `macro2_safe_best_saving`
* `macro2_safe_best_start`
* `macro2_safe_candidate_count`
* `macro2_safe_profitable_count`
* `macro2_safe_region_count`
* `macro2_safe_region_len`
* `macro2_safe_basic_only`

確認観点:

* daily 合計スコアが現在ベスト `47,069` から変わらないこと。
* daily 150ケースで `completed` 全 true。
* daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true。
* `macro2_safe_best_saving` がどの程度あるか。
* `macro2_best_saving` 合計 `5,434`、`macro2_basic_best_saving` 合計 `4,993` と比べて、安全区間制約でどの程度削減余地が残るか。
* 安全区間が短すぎて候補がほぼ出ない seed が多いか。
* 実行時間が大きく悪化しないか。

次の判断:

* `macro2_safe_best_saving` が十分大きければ、次TODOで安全区間限定の2個目マクロ圧縮を実適用する。
* `macro2_safe_best_saving` が小さい場合は、安全区間限定では不十分と判断し、既存1マクロの使用区間を打ち切って2個目マクロへ切り替える再構成方式を検討する。
* `M` / `P` を含む候補の方が明らかに強い場合は、再帰的・多層マクロ構築の分析へ進む。


### 区間分割型の複数マクロ候補分析を行う

目的:
- 既存の1マクロを固定せず、基本操作列から複数マクロ候補を同時に選ぶ方針を検証する。
- マクロを「有効区間を持つ圧縮候補」として扱い、区間が重ならない候補の組合せでどの程度 saving が見込めるか確認する。
- 2個目だけでなく、3個目・4個目にも拡張できる圧縮設計にする。

背景:
- 1マクロ後処理圧縮により、daily 合計は `70,563 -> 47,069` と大幅改善した。
- 1マクロ適用後にも、`macro2_best_saving` 合計 `5,434`、`macro2_basic_best_saving` 合計 `4,993` の余地が残っている。
- ただし `P` は最後に登録されたマクロを再生するため、単純に2個目マクロを挿入すると既存 `P` の参照先を壊す。
- そのため、マクロごとの有効区間を分け、区間内でのみそのマクロを使う方式を検討する。

実装内容:
- 圧縮前の基本操作列を対象に、マクロ候補を列挙する。
- 各候補を `[start_pos, end_pos)` の有効区間、pattern、非重複出現位置、推定 saving を持つものとして扱う。
- 同じ pattern について、全出現を使う候補だけでなく、出現列の prefix / suffix / 一部区間を使う候補も生成する。
- 候補数が増えすぎないように、saving が正の候補、または上位 K 個に絞る。
- 候補同士の区間重複を避ける組合せ最適化を行い、`MAX_MACRO_PHASES = 2, 3, 4` それぞれで最大推定 saving を分析する。
- 最初は重み付き区間スケジューリングまたはそれに準じる DP でよい。
- 今回は分析のみで、stdout は変更しない。
- score、A、expanded、completed、既存1マクロ圧縮処理は変更しない。

追加 result JSON 候補:
- `multi_macro_candidate_count`
- `multi_macro_profitable_count`
- `multi_macro_best_saving_2`
- `multi_macro_best_saving_3`
- `multi_macro_best_saving_4`
- `multi_macro_best_phase_count_2`
- `multi_macro_best_phase_count_3`
- `multi_macro_best_phase_count_4`
- `multi_macro_best_uses_split_interval`
- `multi_macro_best_max_phase_len`

確認観点:
- daily 合計スコアが現在ベスト `47,069` から変わらないこと。
- daily 150ケースで `completed` 全 true。
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true。
- `multi_macro_best_saving_2/3/4` がどの程度出るか。
- 現在の1マクロ実適用 saving 合計 `23,494` と比べ、複数マクロ同時選択で追加余地がどの程度あるか。
- `macro2_best_saving` 合計 `5,434` と比べて、区間分割型の見積もりがどの程度改善するか。
- 実行時間が許容範囲か。

次の判断:
- `MAX_MACRO_PHASES = 2` で十分大きな saving が出るなら、区間分割型2マクロ圧縮の実適用へ進む。
- `MAX_MACRO_PHASES = 3, 4` でさらに大きく伸びるなら、一般化した複数フェーズ圧縮を実装する。
- 推定 saving が小さい場合は、後処理複数マクロよりも、マクロを意識した経路・タスク順序設計へ進む。

### 1マクロ適用後の追加マクロ候補分析を行う

目的:
- 1マクロ後処理圧縮後の出力列に、さらにマクロ化できる繰り返しが残っているか確認する。
- 複数マクロ圧縮や再帰マクロに進む価値を判断する。

確認観点:
- 1マクロ適用後の出力列に対して、追加の `macro_best_saving` がどの程度あるか。
- 2個目のマクロで削減できる余地が大きいか。
- 既存の1マクロと干渉しない形で圧縮できそうか。
- `M` / `P` を含む出力列をさらに扱う設計が必要か。

### 1マクロ後処理圧縮を導入する

目的:
- 操作列のマクロ候補分析で見つかった最良候補を使い、実際に `M...M` / `P` による出力列短縮を行う。
- 推定削減量が実際の score 改善につながるか確認する。

実装内容:
- 既存の最終基本操作列を生成する。
- マクロ候補分析で選んだ最良候補を取得する。
- 最初の非重複出現を `M + pattern + M` として記録する。
- 2回目以降の非重複出現を `P` に置換する。
- それ以外の操作はそのまま出力する。
- 圧縮後の出力列に対して、`A`, `expanded`, `completed`, `score` を再計算する。
- 圧縮により `completed` が崩れる場合は採用しない。
- `A <= T`, `expanded <= T` を必ず確認する。
- 既存の `macro_best_*` に加えて、実際の圧縮結果も result JSON に出す。

追加候補:
- `macro_applied`
- `macro_actual_saving`
- `macro_output_len_before`
- `macro_output_len_after`
- `macro_expanded_len_after`

確認観点:
- daily 150ケースで `completed` 全 true。
- 圧縮前 score 70,563 より改善するか。
- 推定 `macro_best_saving` と実際の `macro_actual_saving` が一致または近いか。
- `expanded` が元の基本操作列長と一致するか。
- `T` 制約を満たすか。

### 操作列のマクロ候補分析を追加する

目的:

- 局所探索後の操作列に、マクロで短縮できる繰り返しがどの程度あるか確認する。
- いきなりマクロ出力を変更するのではなく、まずは分析情報を出して有望性を判断する。

実装内容:

- 生成済みの基本操作列に対して、頻出する部分操作列を探索する。
- 部分列長、出現回数、推定削減量を集計する。
- 損益式 `2 < x(n - 1)` を満たす候補を重視する。
- まずは出力操作列を変更しない。
- 必要なら result JSON または stderr のデバッグ情報に、最良候補の情報を出す。
- stdout の提出形式は壊さない。

確認観点:

- 頻出部分列がどの程度あるか。
- 1マクロで十分な削減見込みがあるか。
- どの seed でマクロ候補が強いか。
- 実行時間が大きく増えないか。

### タスク順序に焼きなましを導入する

目的:
- swap / insert 山登りで到達した局所最適から抜け、さらに短いタスク順序を探索する。
- 山登り後の順序を初期解として、悪化遷移も確率的に許すことで探索範囲を広げる。

実装内容:
- まず既存の向き込み貪欲 + swap / insert 山登りを実行する。
- その結果のタスク順序を焼きなましの初期解とする。
- 近傍は `swap(i, j)` と `insert(i, j)` を使う。
- 近傍は固定seedの乱数で選ぶ。
- 新しい順序をフル評価し、改善なら採用する。
- 悪化でも温度に応じて確率採用する。
- 探索中は最良順序 `best_order` を保持し、最後は最良順序を出力する。
- Solver内部seedは固定する。
- stdout / result JSON / simulator.py の仕様は維持する。

確認観点:
- daily 150ケースで `completed` が全て true。
- `A <= T`, `expanded <= T` が全て true。
- 現在ベスト daily 合計 `71,097`、50ケース換算 `23,699.00`、提出スコア `25,321` より改善するか。
- 実行時間が安全か。
- 焼きなましの改善量を result JSON で確認できるか。

追加ログ候補:
- `sa_initial_score`
- `sa_final_score`
- `sa_gain`
- `sa_iter_count`
- `sa_accept_count`
- `sa_improve_count`
- `sa_best_update_count`

### LOCAL_SEARCH_MAX_PASSES を増やして追加改善を確認する

目的:
- 局所探索ログにより、144/150 seed が pass 2 まで到達し、137/150 seed で改善回数が上限に達していることが分かった。
- `LOCAL_SEARCH_MAX_PASSES` を増やすことで、追加改善が得られるか確認する。

実装内容:
- `LOCAL_SEARCH_MAX_PASSES` を 2 から 4 に変更する。
- 局所探索のアルゴリズム自体は変更しない。
- stdout / result JSON / simulator.py の仕様は維持する。
- Solver内部seedは変更しない。
- 既存の局所探索ログ項目を維持する。

確認観点:
- daily 150ケースで `completed` が全て true。
- `A <= T`, `expanded <= T` が全て true。
- 現在ベスト daily 合計 `76,241`、50ケース換算 `25,413.67`、提出スコア `27,369` より改善するか。
- `ls_gain` 合計が増えるか。
- `ls_passes_used` が 4 に張り付く seed が多いか。
- 実行時間が安全か。

### 局所探索の効果ログを result JSON に追加する

目的:
- swap / insert 山登りがどの程度効いているかを daily で分析できるようにする。
- pass 数を増やすべきか、近傍を追加すべきか、差分評価へ進むべきかを判断する。
- スコア改善そのものではなく、次の探索強化方針を決めるための計測基盤を作る。

実装内容:
- result JSON に、局所探索の効果を表す補助指標を追加する。
- 追加候補:
  - `ls_initial_score`
  - `ls_final_score`
  - `ls_gain`
  - `ls_improve_count`
  - `ls_swap_count`
  - `ls_insert_count`
  - `ls_passes_used`
- `score`, `V`, `M`, `A`, `T`, `expanded`, `slack`, `completed` は維持する。
- stdout は提出用操作列のみを維持する。
- simulator.py は変更しない。
- Solver内部seedは変更しない。
- 局所探索の挙動自体は変えない。
- スコアが変わらない計測追加に留める。

確認観点:
- `result.csv` に局所探索ログ列が追加される。
- daily 150ケースで `completed` が全て true。
- `A <= T`, `expanded <= T` が全て true。
- daily 合計スコアが現在ベスト `76,241` と変わらないこと。
- `ls_gain` の合計が、局所探索前後の改善量と整合すること。
- `ls_swap_count` と `ls_insert_count` から、どちらの近傍が効いているか確認できること。
- `ls_passes_used` から、`LOCAL_SEARCH_MAX_PASSES = 2` で打ち切られている seed がどれくらいあるか確認できること。

### タスク順序の swap / insert 局所探索を導入する

目的:

- 現在の貪欲解は局所的なタスク選択に基づいており、タスク順全体としては改善余地がある。
- pickup-delivery タスク列に対して局所探索を行い、マクロなし操作列長 `A` を短縮する。
- 今後のマクロ圧縮に入る前に、基本操作列そのものを強くする。

実装内容:

- 現在の最良貪欲解のタスク順序を初期解とする。
- タスクは `ball_k -> basket_k` を1単位として扱う。
- `swap(i, j)` と `insert(i, j)` を近傍として実装する。
- 近傍適用後の順序から操作列を生成し、`score` または `A` を評価する。
- 改善する場合のみ採用する。
- 最初は差分評価ではなく、フル再評価でよい。
- 探索回数を定数で制限する。
- Solver内部seedは固定する。
- stdout / result JSON / simulator.py の仕様は維持する。

確認観点:

- daily 150ケースで `completed` が全て true。
- `A <= T`、`expanded <= T` が全て true。
- 現在ベスト daily 合計 `78,181`、50ケース換算 `26,060.33`、提出スコア `27,971` より改善するか。
- 悪化 seed / 改善 seed の分布。
- 実行時間が安全か。

### 向き変更込みの移動コスト評価を導入する

目的:

- pickup + delivery 距離貪欲の評価を、実際の `F/R/L` 操作数に近づける。
- `R` / `L` が多くなるタスク順を避け、マクロなし操作列長 `A` をさらに短縮できるか確認する。

実装内容:

- 候補タスク `k` の評価を、現在位置だけでなく現在向きも考慮したコストに変更する。
- 評価対象は以下。
  - `(current_pos, current_dir)` から `ball_pos[k]` までの操作数
  - ボール到着後の向きから `basket_pos[k]` までの操作数
- 既存の BFS 復元経路を使い、現在向きから目的地までの回転数 + 前進数を計算した。
- pickup 到着時の向きを delivery 評価にも引き継いだ。
- 実際の移動生成 `append_move()` は変更せず、result JSON と simulator.py も維持した。

結果:

- daily 合計: `78,369 -> 78,181`
- 50ケース換算: `26,123.00 -> 26,060.33`
- 平均スコア: `522.46 -> 521.21`
- completed: `150/150`
- 提出スコア: `28,027 -> 27,971`
- 悪化 seed も多いため、単独改善としては小幅。次はタスク順序探索を優先する。

### pickup + delivery コスト貪欲を比較候補として実装する

目的:

- 種類順 baseline より短いタスク順序を得る。
- ボール・かごの空間配置を考慮した初期解へ改善する。

実装内容:

- 未処理タスク `k` について、以下のコストを評価する。
  - 現在位置からボール `k` までの移動コスト
  - ボール `k` からかご `k` までの移動コスト
- 合計コストが最小のタスクを順に処理する。
- 距離ベースで評価した。
- 同点は種類番号 `k` が小さいものを選ぶ決定的 tie-break とした。

結果:

- daily 合計: `100,370 -> 78,369`
- 50ケース換算: `33,456.67 -> 26,123.00`
- 平均スコア: `669.13 -> 522.46`
- completed: `150/150`
- 提出スコア: `35,443 -> 28,027`
- 種類順配送より明確に改善した。

### result JSON に補助情報を追加する

目的:

- 初期解の余裕と失敗原因を分析できるようにする。
- daily 評価で、全完了率・`T` 余裕・実行時間を確認できるようにする。
- daily 全 seed で `V = M`、`A <= T`、展開後基本操作回数が安全かを機械的に確認できるようにする。

実装内容:

- `src/main.rs` の result JSON に `V`, `M`, `A`, `T`, `expanded`, `slack`, `completed` を追加。
- `score` は従来通り必須項目として維持。
- stdout は提出用操作列のみを維持し、simulator.py は変更なし。
- 現時点ではマクロ未使用のため、`expanded = min(A, T)` とした。
- result JSON 出力前に、操作列を最大 `T` 手まで簡易シミュレーションして `V` を計算した。

結果:

- daily 150ケースで `completed` は全て true。
- `V == M`、`A <= T`、`expanded <= T` は全 seed で成立。
- 最小 `slack` は seed 149 の 130。
- daily 合計スコアは 100,370、50ケース換算は 33,456.67。

### simulator.py の集計表示に 50 ケース換算スコアを追加する

目的:

- daily 評価の実行ケース数は 150 ケースのまま維持する。
- AtCoder 暫定テストの提出スコアは 50 ケースであるため、ローカルの daily 結果を提出スコアと比較しやすいように、sum スコアを 50 ケース換算で表示する。

実装内容:

- `simulator.py` の集計表示に `score_sum * SCORE_EQUIVALENT_CASES / trial` による換算スコアを追加。
- `SCORE_EQUIVALENT_CASES = 50` を追加し、換算ケース数をファイル先頭で変更できるようにした。
- `DAILY_TRIAL = 150`、`result.csv`、Solver本体、result JSON 形式は変更なし。

結果:

- `python .\simulator.py` は従来どおり 150 ケースを実行。
- `result.csv` は従来どおり出力。
- 標準出力に `score 50eq: ...` が表示されるようになった。

### 種類順配送の最小合法解を実装する

目的:

- AHC066 の最小合法解を作り、以後の baseline とする。

実装内容:

- AHC066 の入力形式に対応。
- 壁情報からグラフを構築し、全マス始点 BFS で経路復元用 parent を作成。
- `k = 0..M-1` の順に、ボール位置へ移動して `S`、対応かごへ移動して `S` を出力。
- stdout は提出用操作列のみ、stderr は `{"score":...}` のみ。

結果:

- quick: seed=0000(壁なし), seed=0001(壁あり)で OK。
- daily: seed=0..149 の 150 ケースで実行 OK。
- daily 合計: `100,370`
- 50ケース換算: `33,456.67`
- 提出スコア: `35,443`
