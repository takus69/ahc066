# AHC066 TODO: A - Macro Controller

## 位置づけ

- Implementerは未完了TODOの先頭だけを実装する。
- Strategistは実験結果を分析し、TODOの追加・並べ替えを行う。
- 人間がローカルでビルド、実行、提出、コミットを行う。
- 現在渡されたファイルを唯一の正とする。
- 最終目標は最上位。
- まず時間を無視して大幅改善の本命を探し、その後に提出可能化する。

---

## 未完了TODO

### [先頭] C上位6すべてへ真の向き4状態DPを適用する

目的:

- 現在は近似評価で選んだC best 1件だけに真DPを適用している。
- 近似評価で2位以下の候補が真DP後に逆転するか確認する。
- 現在のB/C選抜で失っている改善上限を測る。

実装内容:

1. B上位6それぞれについてmacro_greedy_search後候補を保持する。
2. 各候補へ真の向き4状態DP評価・経路復元を適用する。
3. predicted / actual一致、safe、completedを確認する。
4. 真DP後scoreで6候補を再選択する。
5. 現行の「近似best 1件だけ真DP」と別系列で比較する。
6. 通常モードは変更せず、専用分析モードで実行する。
7. 同一マクロのDijkstra・遷移行列・復元データを可能な範囲で再利用する。

確認:

- baseline daily
- 6候補真DP daily
- gain
- 逆転seed数
- 真DP適用候補数
- selected数
- N/M/T帯別gain
- wall density / corner帯別gain
- mismatch / fallback / parent failure / unreachable
- 追加時間

判断:

- gain 50以上なら通常候補化・高速化を検討する。
- gain 10〜50なら補助施策として保持する。
- gain 10未満なら次のB/C交互最適化を優先する。

---

### B/C交互最適化を時間無視で行う

目的:

- Cで順序が変わった後、その順序に適したマクロを再選択し、再び順序探索する。
- 以前のmacro_reselectが弱かった理由が「再選択後に再探索しなかったこと」か確認する。

初回案:

1. Balanced 45のB上位6でC探索
2. C best順序に対して候補集合を再評価
3. 新しい上位マクロを選ぶ
4. 新マクロでmacro_greedy_searchを再実行
5. 1〜2ラウンド反復
6. 各ラウンドで真DP仕上げ

候補集合:

- Balanced 45
- 回転2個追加候補を含む65候補
- 必要ならtask-localで見つけた頻出候補

確認:

- ラウンド別gain
- マクロ変更率
- 順序変更率
- 収束率
- N/M/T/壁特徴別gain
- 現行macro_reselectとの差
- 実行時間

---

### 回転3個マクロをオフライン探索する

目的:

- 回転2個候補が大幅改善したため、回転3個に残る候補空間を探索する。
- 実行時全列挙ではなく、オフライン候補発見器としてtask-local proxyを利用する。

候補例:

- `F^a R F^b R F^c R F^d`
- `F^a R F^b R F^c L F^d`
- `F^a R F^b L F^c R F^d`
- `F^a R F^b L F^c L F^d`
- L開始を含む8種類

初回:

- 総長上限を限定
- F-run上限を限定
- task-local proxyで粗選別
- 上位候補だけ全体B→C評価
- N/M/壁密度/corner別に分析

---

### 交換チェイン・複数タスク移動を分析する

目的:

- 単一insertやsegment relocateで抜けられない局所解を崩す。

初回案:

- C best順序から開始
- 1タスク移動後、影響位置周辺の別タスクを追加移動
- 長さ2〜3のチェイン
- 真DP全再計算
- strict improvementのみ受理

確認:

- best insertion後の追加gain
- M大ケースでの効果
- 一時悪化が必要な改善数
- チェイン長別gain

---

### 真DPをC探索中へ限定導入する

段階:

1. C best周辺だけ真DP追加探索
2. 最終数千反復だけ真DP
3. B順位1位だけ
4. 上位2候補
5. 全6候補

目的:

- 近似評価では見落とす順序を探索する。
- 時間無視で上限を確認してから差分DP・条件付き適用を考える。

---

### 複数マクロ・区間DPを分析する

目的:

- 単一マクロ制約を外す。
- 最上位を狙う長期本命。

候補:

- 2種類マクロ
- task群ごとに別マクロ
- pickup→delivery / connectionで別マクロ
- 前半 / 後半で別マクロ
- 区間DPでmacro A / macro B / raw操作を選択
- 区間ごとの再登録

確認:

- taskごとの最良マクロ分散
- 登録コストを含むbreak-even
- 単一マクロとのgain
- N/M/壁特徴別gain

---

## 本命決定後の高速化TODO

### Dijkstra・transition再利用

- 同一macro・start stateの共有
- cost-onlyとpath復元の責務分離
- state graph事前構築
- flat cache
- capacity事前確保
- unreachable早期終了

### 条件付き候補集合

- N帯
- M帯
- wall density
- corner count

過学習を避け、分割は必要最小限にする。

### 時間制御

- 残り時間で候補数・反復数調整
- Large / high M / high cornerへ重点配分
- safe fallbackを常時保持

---

## 保留

- 真DP best insertion高速化
- 経路近傍biased insertion
- マクロ適用後scoreによるSA
- マクロ境界・近似一致
- S入りマクロ
- 個別配送制約を外す構造
- 再帰的・多層マクロ

---

## 完了TODO（直近）

### Balanced 45通常版をスリム化・高速化

結果:

- local daily: `32,150`
- 50ケース換算: `10,716.67`
- submit score: `11,406`
- submit time: `1,883ms`
- rank: `274`
- relative score: `39,617,163,523`
- 内部total: `1,158,744us -> 836,958us`
- fixed macro Dijkstra: `810,428us -> 527,501us`
- コード: `9,615 -> 5,921行`
- score完全維持

### N帯別Balanced 45候補を通常採用

結果:

- local daily: `32,150`
- 旧Full 45 baseline `33,567`から`1,417`改善
- train gain: `1,036`
- validation gain: `381`
- 全N帯・全M帯で改善
- min slack: `20`

### 65候補からN帯別45候補へ再選定

結果:

- Balanced 45分析: `32,135`
- expanded 65: `32,139`
- 45候補で65候補改善を100%以上維持
- Small: rot2 13枠
- Medium / Large: rot2 18枠

### 回転2個固定候補20件を追加

結果:

- baseline: `33,567`
- expanded 65: `32,139`
- result union: `32,134`
- union gain: `1,433`
- 追加候補が120/150 seedでB top6
- 追加候補が88/150 seedでC best
- wall density・corner数とgainに強い相関

### task-local proxy B

結果:

- 回転0〜2、長さ2〜16の3,001候補を探索
- 実行時利用には重い
- 回転2個の強候補発見に成功
- 今後はオフライン候補発見器として利用

### 真DP best insertion

結果:

- daily gain: `17`
- 改善seed: `13/150`
- 最大gain: `3`
- 単一insert不足は主要ボトルネックではない

### 真の向き4状態DP候補をC bestへ追加

結果:

- local gain: `160`
- submit: `12,101 -> 12,045`
- predicted / actual完全一致
- mismatch / fallback / parent failure / unreachable: 0
