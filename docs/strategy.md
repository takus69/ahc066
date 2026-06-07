# AHC066 strategy: A - Macro Controller

## 位置づけ

- 問題事実は`docs/problem.md`を正とする。
- 実装タスクは`docs/todo.md`で管理する。
- 実験記録は`docs/log.md`、提出履歴は`docs/scoreboard.md`で管理する。
- 現在渡されたコード・ログ・評価結果を唯一の正とする。
- 最終目標は安全圏ではなく最上位である。
- 小改善や高速化を目的化せず、まず時間を無視して大幅改善の本命を見つけ、後から提出可能化する。

---

## 現在の立ち位置

### 提出ベスト

- submit score: `11,406`
- submit time: `1,883 ms`
- rank: `274`
- relative score: `39,617,163,523`

### 現在の構成

- N帯別Balanced 45候補
  - Small: 回転1個32、回転2個13
  - Medium / Large: 回転1個27、回転2個18
- B評価上位6
- macro_greedy_search 30,000反復
- swap / insert / segment relocate = `4 : 4 : 2`
- macro_reselect無効
- C探索後bestへ真の向き4状態DP候補
- マクロ文字列由来の独立RNG
- lean cache高速化版

### ローカル

- daily: `32,150`
- 50ケース換算: `10,716.67`
- mean: `214.33`
- train: `21,183`
- validation: `10,967`
- min slack: `20`
- completed: `150/150`
- simulator平均: `1.7007s`
- 内部total平均: `836,958us`

---

## 現在の解生成フロー

### A: 通常経路ベース

1. 向き込みpickup + delivery貪欲
2. swap / insert山登り
3. 通常SA
4. route_bias候補
5. 1マクロ後処理圧縮
6. 通常候補比較

Aの順序はB評価の入力になるが、Cではマクロごとに順序を作り直すため、A順序が最終まで固定されるわけではない。

### B: N帯別Balanced 45候補

- A探索後順序に対して45候補を評価
- score昇順、同点は候補定義順
- 上位6をCへ渡す

Bは最終score予測器ではなく、Cへ有力マクロを供給するスクリーナーである。

### C: 固定マクロ前提の順序探索

B上位6それぞれについて:

1. macro_greedy順序生成
2. macro_greedy_search 30,000反復
3. 6候補中のbest選択
4. safe候補として最終比較

近傍:

- swap
- insert
- segment relocate `len=2..4`

比率:

- `4 : 4 : 2`

### 真の向き4状態DP仕上げ

C探索後best 1件について、方向4状態を保持した真DPで評価・復元し、predicted / actual一致とsafeを確認して厳密改善時だけ採用する。

---

## 直近で得た重要な理解

### 1. 回転2個候補が主要な改善源

task-local proxyで回転0〜2・総長2〜16の3,001候補を探索し、回転2個候補を発見した。

20候補を現行45へ追加した65候補版:

- baseline: `33,567`
- expanded 65: `32,139`
- result union: `32,134`
- gain: `1,433`
- 改善 / 同値 / 悪化: `87 / 63 / 0`

追加20候補は120/150 seedでB top6へ入り、88/150 seedでC bestになった。

### 2. 回転2個候補は高N・高M・壁やcornerが多い盤面で強い

65候補版のgain:

- N=10..12: `182`
- N=13..16: `626`
- N=17..20: `625`
- M=5..11: `217`
- M=12..19: `319`
- M=20..40: `897`

壁特徴との相関:

- wall densityとgain: 約`0.51`
- wall countとgain: 約`0.65`
- corner countとgain: 約`0.65`
- straight corridor countとgain: 約`0.43`
- dead end countとgain: 約`0.33`

回転2個マクロは曲がりの多い盤面で特に有効である。

### 3. 65候補から45候補へ圧縮しても改善を維持

Frequency / Gain / BalancedのN帯別45候補を作成したところ、3系列は150seedすべてで同scoreとなった。

- Balanced 45分析: `32,135`
- expanded 65: `32,139`
- 45候補で65候補改善を100%以上維持

通常単独版は`32,150`で分析版との差15。提出でも`11,406`へ改善した。

### 4. task-local proxyは実行時選抜器よりオフライン候補発見器として有効

task-local proxy自体は重いが、そこで見つけた候補を固定集合へ落とし込むことで大幅改善を再現できた。

今後は、回転3個・複数マクロ・新しい構造候補のオフライン発見器として使う。

### 5. 真DP best insertionは補助的

C bestへ全タスク・全挿入位置best insertionを真DPで適用:

- daily gain: `17`
- 改善seed: `13/150`
- 最大gain: `3`

単一insert不足は主要ボトルネックではない。交換チェインや一時悪化を伴う探索は別途検討する。

### 6. B top6は依然有効

65候補版とresult unionの差は5だけだった。B上位6スクリーニングは概ね機能している。

### 7. 高速化でscoreを完全維持

- コード: `9,615 -> 5,921行`
- 内部total: `1,158,744us -> 836,958us`
- fixed macro Dijkstra: `810,428us -> 527,501us`
- simulator平均: `2.0719s -> 1.7007s`
- submit time: `1,883ms`

---

## 次の研究方針

現行の小改善ではなく、単一マクロ・1回のB→Cという構造を超える。

### 最優先: C上位6すべてへ真DPを適用

現在は近似評価で選んだC best 1件だけに真DPを適用している。

B上位6それぞれのC探索後候補へ真DPを適用し、真DP後scoreでbestを再選択する。

確認:

- 逆転seed数
- gain
- N/M/T/壁特徴別gain
- 追加時間
- 同一マクロの遷移・Dijkstra再利用

実装規模が比較的小さく、現在の近似選抜ミスを直接測れる。

### 本命: B/C交互最適化

現在:

```text
A順序でB選抜
-> Cで順序探索
-> 終了
```

次:

```text
B候補選抜
-> C順序探索
-> C best順序でマクロ再評価
-> 新マクロで再C探索
-> 1〜2ラウンド
```

以前のmacro_reselectが弱かったのは、再選択後に順序を再探索しなかったためである可能性がある。

候補母集団:

- Balanced 45
- 回転2個追加候補
- 必要時のみ広域候補

### 次点: 回転3個候補のオフライン探索

task-local proxyまたは構造化全列挙で、回転3個候補を探索する。

例:

- `F^a R F^b R F^c R F^d`
- `F^a R F^b L F^c R F^d`
- その他8種類の回転列

最初は長さ・F-run範囲を限定し、候補発見後に固定集合へ圧縮する。

### 複数マクロ・区間DP

単一マクロ制約を外す最上位向け本命。

- 2種類マクロ
- task群ごとのマクロ
- pickup→deliveryとconnectionで別マクロ
- 前半 / 後半で別マクロ
- 区間DPでmacro A / macro B / raw操作を選択
- 再登録コストを含めたbreak-even評価

---

## 優先ロードマップ

1. C上位6すべてへ真DP適用
2. B/C交互最適化を時間無視で検証
3. 回転3個候補のオフライン探索
4. 交換チェイン・複数タスク移動
5. 真DPをC探索中へ限定導入
6. 複数マクロ・区間DP
7. 本命決定後に高速化・条件付き適用

---

## N・M・T・盤面特徴の扱い

全実験で全体gainだけでなく、次を併記する。

### N

- Small: `10..12`
- Medium: `13..16`
- Large: `17..20`

### M

- low: `5..11`
- medium: `12..19`
- high: `20..40`

### T / slack

- T帯
- T/M
- T/N
- min slack
- expanded余裕

### 盤面

- wall count / density
- corner count
- straight corridor count
- dead end count
- open edge count

特に回転数の多いマクロはwall density・corner数との関係を重視する。

---

## 安全性・再現性

- Solver内部seedを固定する。
- C探索はマクロ文字列由来の独立RNG。
- stdoutは提出形式のみ。
- result JSONはstderr最後の1個。
- 新候補はsafe確認後、厳密改善時のみ採用。
- `completed=true`、`V==M`、`A<=T`、`expanded<=T`を確認。
- dailyは150seed、train `0..99`、validation `100..149`。
- 10,000 seedは大きな構造変更の最終安全確認に限定する。
