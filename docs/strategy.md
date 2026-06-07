# AHC066 strategy: A - Macro Controller

## 位置づけ

このドキュメントは、AHC066における現在採用中の戦略、実験で得た重要な理解、今後の研究順序を整理する。

- 問題事実は`docs/problem.md`を正とする。
- 実装タスクは`docs/todo.md`で管理する。
- 実験記録は`docs/log.md`、提出履歴は`docs/scoreboard.md`で管理する。
- 現在渡されたコード・ログ・評価結果を唯一の正とし、古い会話中の方針を基準にしない。
- 最終目標は安全圏への到達ではなく、最上位を狙える構造的改善を見つけることである。
- 大幅改善の本命を先に特定し、その後で提出可能化・高速化を行う。

---

## 現在の立ち位置

### 提出ベスト

- 方針:
  - N帯別Full-size固定マクロ45候補
  - B評価上位6をC探索対象へ渡す
  - macro_greedy_search 30,000反復
  - swap / insert / segment relocate = 4 : 4 : 2
  - macro_reselect無効
  - C探索後bestへ真の向き4状態DP経路復元候補を追加
  - C探索はマクロ文字列由来の独立RNG
- submit score: `11,856`
- submit time: `1,966 ms`
- current rank: `310`
- current relative score: `38,356,611,870`

### 順位目安

| 順位 | 相対スコア |
|---:|---:|
| 1 | 47,758,426,133 |
| 20 | 45,031,207,731 |
| 100 | 43,177,097,519 |
| 200 | 41,384,935,780 |
| 300 | 38,680,467,456 |
| current 310 | 38,356,611,870 |

現在は300位目前だが、最上位には現行構造の小改善だけでは届かない。数十点単位ではなく、数百〜千単位の改善を生む構造変更が必要である。

---

## 現在のローカル主力

N帯別Full-size 45候補を通常モードへ採用した版:

- daily sum: `33,567`
- 50ケース換算: `11,189.00`
- mean: `223.78`
- median: `194.5`
- min / max: `58 / 691`
- completed: `150/150`
- `V == M`: `150/150`
- `A <= T`: `150/150`
- `expanded <= T`: `150/150`
- min slack: `42`
- train `0..99`: `22,219`
- validation `100..149`: `11,348`

N帯別Full分析版`33,550`との差は17で、140/150 seedが完全一致した。

---

## 現在の解生成構造

現在はA・B・Cと真DP仕上げ候補からなる。

### A: 通常経路ベース

1. 向き込みpickup + delivery貪欲
2. swap / insert山登り
3. 通常SA
4. route_bias候補
5. 1マクロ後処理圧縮
6. 通常候補比較

Aの最終採用寄与は小さいが、Aで得た通常探索後順序はB評価の入力になる。

### B: N帯別固定マクロ候補によるスクリーニング

入力Nに応じて45候補を切り替える。

- Small: `N = 10..12`
- Medium: `N = 13..16`
- Large: `N = 17..20`

Aの通常探索後順序を固定し、45マクロを評価する。

- score昇順
- 同点は候補定義順
- B上位6をCへ渡す

Bは最終scoreの完全な予測器ではなく、Cへ強いマクロ候補を供給する一次スクリーナーである。

### C: 固定マクロ前提の主力順序探索

B上位6それぞれについて:

1. macro_greedy順序を生成
2. macro_greedy_searchを実行
3. 6候補中のbestを選択
4. safe候補として最終比較

現在の設定:

- `MACRO_GREEDY_SEARCH_ITER = 30000`
- `FIXED_ORDER_SEARCH_ITER = 20`
- 近傍:
  - swap
  - insert
  - segment relocate
- 比率: `4 : 4 : 2`
- segment relocate長: `2..=4`
- 厳密改善時のみ受理
- macro_reselectは無効

Cでは順序を作り直しているため、A順序がそのまま固定されているわけではない。一方、C探索はランダム近傍と近似評価に依存しており、局所最適に留まる可能性がある。

### 真の向き4状態DP仕上げ

C探索後best 1候補について:

- pickup方向4状態
- タスク終了方向4状態
- 前タスク終了方向4状態

を保持する真の順序DPを行う。

その後:

- parent復元
- 基本操作列復元
- 固定マクロ適用
- predicted / actual一致確認
- safe判定
- 厳密改善時だけ採用

この追加でlocal dailyを160、submit scoreを56改善した。

---

## 現在までに得た重要な理解

### 1. B上位6はC候補選抜器として有効

固定6からB上位6へ置き換えた結果:

- fixed6 daily: `34,916`
- B top6 daily: `34,600`
- 改善: `316`
- fixed6 + B top6 unionの改善の約95.2%を6候補で維持

B順位とC探索後bestには強い相関があるが、B 5位・6位が勝つseedもあり、上位1〜2だけでは不十分である。

### 2. 単純反復増加は飽和

macro_greedy_search:

| 反復数 | daily |
|---:|---:|
| 20 | 36,178 |
| 100 | 36,059 |
| 300 | 35,828 |
| 1,000 | 35,463 |
| 3,000 | 35,132 |
| 10,000 | 34,961 |
| 30,000 | 34,916 |

20→30,000で1,262改善したが、10,000→30,000は45改善だけである。同じ近傍を増やすだけでは上限が近い。

### 3. 真の4状態DPには広い改善余地があった

比較用評価では、seed 0・1の24候補中21候補で真DPが改善し、悪化は0だった。

C best 1件へ経路復元付きで適用した結果:

- local daily: `34,554 -> 34,394`
- submit: `12,101 -> 12,045`
- predicted / actual完全一致
- mismatch / fallback / parent failure / unreachableすべて0

### 4. マクロ候補の末尾F-run 3以上は重要

回転0〜1個、長さ2〜16の285候補全列挙:

- fixed-only: `34,394`
- dynamic-only: `33,566`
- union: `33,518`
- union gain: `876`
- top6内suffix F-run 3以上: `593/900`
- suffix F-run 3以上を含むseed: `141/150`

従来の末尾F 0〜2には大きな探索漏れがあった。

### 5. N帯別候補集合は有効

全列挙結果をN帯別45候補へ圧縮:

- analysis Full: `33,550`
- 通常単独版: `33,567`
- baseline `34,394`から827改善
- train / validationとも約2.4%改善
- 全N帯で改善
- Large帯のgainが特に大きい

### 6. 固定マクロDijkstraが最大ボトルネック

B評価とC遷移行列構築を横断して、固定マクロDijkstraが主要時間を占める。ただし現在は、高速化より先に時間無視で大幅改善の本命を見つける。

---

## 現在実行中の研究

### C探索後bestへの真DP best insertion

C best順序に対して:

1. 各タスクを1つ除去
2. 全挿入位置を真DPで全評価
3. 全候補中の最良insertを厳密改善時だけ採用
4. 改善がなくなるまで反復
5. 最終順序だけ経路復元・safe確認

目的:

- Cの30,000反復ランダムinsertがどの程度局所最適に留まっているか測る
- N・M・T帯別に順序探索の弱いケースを特定する
- biased insertion、交換チェイン、高速best insertionへ進む価値を判断する

---

## 次の本命: task-local proxy B

現在のBはA順序全体に対する固定マクロ評価である。次の本命は、Bを「Cへ強い候補を供給する広域候補生成器」へ再設計することである。

### 基本思想

各タスクで必ず通る:

```text
ball -> basket
```

区間を主評価対象とし、順序依存の:

```text
basket -> next ball
```

区間を弱い正則化として加える。

候補マクロ`m`の代理評価例:

```text
local_score(m)
  = 全タスクのball->basketコスト合計

connection_score(m)
  = 基準順序におけるbasket->next ballコスト合計

proxy_score(m)
  = local_score(m)
  + lambda * connection_score(m)
```

初回比較候補:

- `lambda = 0`
- `lambda = 1 / M`
- `lambda = 1 / sqrt(M)`
- `lambda = 1`

`lambda=0`は完全なtask-local、`lambda=1`は全体接続重視、`1/M`はユーザー提案の弱い接続重みである。

### 位置づけ

task-local proxyだけで最終マクロを決めない。

```text
広いマクロ空間
  -> task-local proxyで候補生成
  -> 上位候補だけ全体B評価
  -> 上位6をCへ渡す
```

という二段スクリーニングにする。

### マクロ探索空間

初回は構造化全列挙:

- 0回転: `F^a`
- 1回転:
  - `F^a R F^b`
  - `F^a L F^b`
- 2回転:
  - `F^a R F^b R F^c`
  - `F^a R F^b L F^c`
  - `F^a L F^b R F^c`
  - `F^a L F^b L F^c`

初回候補:

- 総長 `2..=20`
- Fを少なくとも1個含む
- 回転0〜2個
- 冗長表現を除去
- 同一文字列を重複評価しない

### task-local集計

候補ごとに:

- local gain合計
- 改善タスク数
- task top1 / top3回数
- 改善方向ペア数
- 最大gain
- N・M・T帯別gain
- macro length
- rotation count
- prefix / middle / suffix F-run

を記録する。

### Cで評価すべきこと

各proxy方式のtop6を重複除去してCへ渡し、最終的に見るのはproxy順位ではなくC後の勝率である。

- proxy種別
- proxy順位
- 回転数
- ball->basket gain
- basket->ball gain
- C探索後score
- 真DP後score
- C best採用数
- N・M・T帯別勝率

この結果からBの新しい目的関数を決める。

---

## N・M・T別分析方針

全体gainだけでなく、必ず帯別に見る。

### N

- Small: `10..12`
- Medium: `13..16`
- Large: `17..20`

Largeでは悪い順序・長距離・長マクロの影響が大きい。

### M

Mが大きいほど:

- 順序空間が広い
- random 30,000反復が不足しやすい
- best insertion・交換チェインの価値が高い

daily分布に基づきlow / medium / highの3帯で評価する。

### T・slack

T絶対値だけでなく:

- T / M
- T / N
- min slack
- expanded余裕

を見る。Tが厳しいケースでは迂回や長いマクロがsafeにならない可能性がある。

### 盤面・経路特徴

将来候補:

- pickup-delivery平均距離
- basket-next-ball平均距離
- 直線移動率
- 回転率
- 壁密度
- 最短路長分布
- 水平 / 垂直偏り
- A/C出力のF-run分布

---

## 優先ロードマップ

高速化は本命構造の選定後に行う。

### Phase 1: 上限確認

1. 実行中: C bestへの真DP best insertion
2. task-local proxy B + 回転0〜2候補探索
3. C上位6すべてへの真DP適用
4. B/C交互最適化
5. 交換チェイン
6. 回転2個候補の全体B評価
7. 複数マクロ・区間DP

### Phase 2: 本命選定

各手法について:

- total gain
- N帯別gain
- M帯別gain
- T / slack帯別gain
- 採用seed数
- 他手法との重複gain
- 計算時間

を比較し、最も大きい2〜3本を主軸にする。

### Phase 3: 提出可能化

本命決定後に:

- Dijkstra高速化
- 候補数削減
- 条件付き実行
- 差分4状態DP
- biased候補絞り込み
- 時間制御
- N・M・T別適用

を行う。

---

## 長期の構造変更

最上位を狙うため、単一マクロ・個別配送単位の制約を最終的に超える。

- B/C交互最適化
- 真DPをC探索中へ導入
- 交換チェイン
- 複数タスク同時移動
- 2マクロ
- 区間ごとのマクロ再登録
- 区間DP
- S入りマクロ
- 再帰的・多層マクロ

---

## 安全性・再現性方針

- Solver内部seedを固定する。
- マクロ文字列由来RNGを決定的にする。
- 通常実行と分析実行で、分析ログ以外を完全一致させる。
- stdoutは提出形式だけを出す。
- result JSONはstderr最後の1個だけにする。
- 新候補はsafe確認後、厳密改善時のみ採用する。
- `completed = true`、`V == M`、`A <= T`、`expanded <= T`を必ず確認する。
- 150ケースはtrain `0..99`、validation `100..149`に分けて見る。
- 10,000 seedは毎回行わず、大きな構造変更の安全確認・最終確認時に限定する。
