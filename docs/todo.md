# AHC066 TODO: A - Macro Controller

## 位置づけ

このドキュメントは、AHC066の実装タスクを管理する。

- Implementerは未完了TODOの先頭だけを実装する。
- Strategistは実験結果を分析し、TODOの追加・並べ替え案を出す。
- 人間がローカルでビルド、実行、提出、コミットを行う。
- 実験結果は`docs/log.md`、提出結果は`docs/scoreboard.md`へ反映する。
- 現在渡されたファイルを唯一の正とし、古い会話中の実装を基準にしない。
- 現在は高速化より、時間制限を無視した大幅改善の本命探索を優先する。
- 本命構造が決まった後に提出可能化・高速化を行う。

---

## 未完了TODO

### [実装中] C探索後bestへ真DP best insertionを適用する

目的:

- 現在のC 30,000反復がinsert局所最適にどの程度近いか測る。
- A順序ではなく、C探索後best順序からさらに改善できる上限を確認する。
- N・M・T帯別に順序探索の弱いケースを特定する。

実装内容:

1. C探索後best順序を初期解にする。
2. 各タスクを1つ除去する。
3. 全挿入位置を真の向き4状態DPで評価する。
4. 全候補中の最良insertを厳密改善時だけ採用する。
5. 改善がなくなるまで反復する。
6. 探索中はscore評価だけを行う。
7. 最終順序だけ経路復元・固定マクロ適用・safe確認する。
8. baselineとは別の分析候補として比較する。

初回設定:

- full true DP recomputation
- max passes: 32目安
- strict improvement
- deterministic tie-break
- C best 1候補だけ
- 高速化・差分評価は行わない

確認観点:

- daily gain
- 改善seed数
- first pass gain
- 反復後追加gain
- accepted / passes / trials
- N帯別gain
- M帯別gain
- T / slack帯別gain
- predicted / actual一致
- mismatch / fallback / parent failure / unreachable
- 実行時間

判断:

- gain 200以上なら順序探索を主要ボトルネック候補とする。
- gain 20〜200なら補助施策として保持し、交換チェインや交互最適化と比較する。
- gain 20未満ならCはinsert局所最適に近いと判断し、B再設計を優先する。

---

### task-local proxy Bを実装し、広いマクロ空間からC候補を生成する

目的:

- 現在のA順序全体B評価だけでは落とすマクロを、必ず通るball→basket区間から発見する。
- Bを最終score予測器ではなく、Cへ強いマクロを供給する候補生成器へ再設計する。
- 回転2個を含む広いマクロ空間を探索する。

基本構造:

```text
広いマクロ空間
  -> task-local proxyで粗選別
  -> 上位候補だけ全体B評価
  -> 上位6をCへ渡す
```

proxy:

```text
local_score(m)
  = 全タスクのball->basketコスト合計

connection_score(m)
  = 基準順序におけるbasket->next ballコスト合計

proxy_score(m)
  = local_score(m)
  + lambda * connection_score(m)
```

初回比較:

- `lambda = 0`
- `lambda = 1 / M`
- `lambda = 1 / sqrt(M)`
- `lambda = 1`

マクロ空間:

- 0回転: `F^a`
- 1回転:
  - `F^a R F^b`
  - `F^a L F^b`
- 2回転:
  - `F^a R F^b R F^c`
  - `F^a R F^b L F^c`
  - `F^a L F^b R F^c`
  - `F^a L F^b L F^c`

初回制約:

- 総長 `2..=20`
- Fを1個以上含む
- 回転0〜2
- 冗長表現を除去
- 同一文字列を重複評価しない
- 時間制限は無視
- まず全列挙を優先

task-local集計:

- local gain合計
- 改善タスク数
- task top1 / top3回数
- 改善方向ペア数
- 最大gain
- N・M・T帯別gain
- macro length
- rotation count
- prefix / middle / suffix F-run

全体Bへ渡す候補:

- 各lambdaのtop候補
- 現行N帯別B top6
- 重複除去
- 上位30〜100候補を全体B評価
- 最終上位6をCへ渡す

確認観点:

- 各proxy由来候補のC best採用数
- proxy順位とC後順位の相関
- 回転2個候補の採用数
- ball→basket gain
- basket→ball gain
- N・M・T帯別勝率
- 現行Bとのunion gain
- train / validation一貫性
- 実行時間

判断:

- `lambda=1/M`等がC後に安定して勝つなら新Bへ昇格する。
- 回転2個が頻繁に勝つなら候補空間制約が主要ボトルネックと判断する。
- task-local候補がCで弱ければ、connection重み・全体B二次選別を強める。

---

### C上位6すべてへ真の向き4状態DPを適用する

目的:

- 近似評価で2位以下になったC候補が、真DP後に逆転するか確認する。

実装内容:

- B上位6それぞれのC探索後候補へ真DP評価・経路復元を適用する。
- 真DP後scoreでbestを再選択する。
- 同一候補のキャッシュを再利用する。
- strict improvement + safe確認を維持する。

確認観点:

- 現行C best 1件適用との差
- 逆転seed数
- gain合計
- N・M・T帯別gain
- 追加時間

---

### B/C交互最適化を時間無視で行う

目的:

- Cで順序が変わった後、その順序に適したマクロを再選択し、再び順序探索する。
- 以前のmacro_reselectが弱かった原因が「再選択後に再探索しなかったこと」か確認する。

初回案:

1. 現行B top6でC探索
2. C best順序に対して広いマクロ集合を評価
3. 新B top候補で再度C探索
4. 1〜2ラウンド反復
5. 各ラウンドで真DP仕上げ

候補集合:

- N帯別45
- 回転0〜1の285候補
- task-local proxy上位
- 必要に応じ回転2個候補

確認観点:

- ラウンド別gain
- マクロ変更率
- 順序変更率
- N・M・T帯別gain
- 既存macro_reselectとの差
- 収束性

---

### 交換チェイン・複数タスク移動を分析する

目的:

- 単一insertやsegment relocateで抜けられない局所解を崩す。

初回案:

- best insertionで1タスクを移動
- 影響位置周辺の別タスクをさらに移動
- 長さ2〜3のチェインを全評価
- 全体でstrict improvementのときだけ採用
- 真DP全再計算で上限確認

確認観点:

- best insertion後の追加gain
- M大ケースでの効果
- 一時悪化を必要とする改善数
- 交換チェイン長

---

### 経路近傍biased insertionを分析する

目的:

- task i終了→task i+1開始の移動経路付近にあるタスクを優先して挿入する。
- best insertionで見つかった改善を、少数候補で再現できるか確認する。

候補:

- pickupが現在経路に近い
- 追加距離下界が小さい
- 高コスト境界を改善する
- マクロ一致を増やす

前提:

- best insertion結果を分析してから実施する。

---

### 真DPをC探索中へ限定導入する

目的:

- 近似評価では見落とす順序を、真DP評価で探索する。

段階:

1. C best周辺だけ真DP追加探索
2. 最終数千反復だけ真DP
3. B順位1位だけ
4. 上位2候補
5. 全6候補

初回は時間制限を無視して上限を測る。

---

### 回転2個マクロを全体Bで直接評価する

目的:

- task-local proxyに依存せず、回転2個候補の全体score上限を確認する。

候補:

- `F^aRF^bRF^c`
- `F^aRF^bLF^c`
- `F^aLF^bRF^c`
- `F^aLF^bLF^c`

task-local proxy Bの結果を見て、必要な範囲に絞る。

---

### 複数マクロ・区間DPを分析する

目的:

- 単一マクロを全経路で使う制約を外す。
- 最上位を狙う構造変更の本命。

候補:

- 2種類マクロ
- 前半 / 後半で別マクロ
- task群ごとに別マクロ
- pickup区間 / connection区間で別マクロ
- 区間DPでmacro A / macro B / raw操作を選択
- 区間ごとの再登録

判断材料:

- taskごとの最良マクロ分布
- task-local proxyで候補が分散するか
- 単一マクロのgain上限
- 登録コストを含めたbreak-even

---

## 本命決定後の高速化TODO

以下は大幅改善の本命を選んだ後に実施する。

### fixed macro Dijkstra高速化

- 状態グラフ事前構築
- start state一括計算
- 同型マクロ間の再利用
- cache key圧縮
- 再初期化削減
- unreachable早期終了

### 真DP best insertion高速化

- prefix 4状態DP
- suffix DP
- 変更位置以降だけ再計算
- 高コスト境界優先
- 経路近傍候補絞り込み
- N・M・T別条件付き実行

### 候補集合圧縮

- task-local proxy上位だけ
- N・M・T別候補集合
- 盤面特徴別候補集合
- Small / Medium / Largeで候補数変更

### 時間制御

- 残り時間で候補数・反復数を調整
- Large / M highへ重点配分
- strict fallback
- safe版を常時保持

---

## 保留TODO候補

### マクロ適用後scoreによるSA

現行30,000反復の単純山登りは飽和している。真DP・新B・交互最適化の結果を見て再検討する。

### マクロ境界・近似一致

あと1〜2操作でマクロ一致する経路、区間境界をまたぐ一致を評価する。

### 限定的なS入りマクロ

pickup・delivery直前など、安全なタスク境界に限定して分析する。

### 個別配送制約を外す

ball kを拾ってbasket kへ置く前に別ballを扱う交換チェイン・同時搬送構造を検討する。

### 再帰的・多層マクロ

複数マクロ・複数フェーズの結果を見て再検討する。

---

## 完了TODO（直近）

### N帯別Full 45候補を通常モードへ採用

結果:

- local daily: `33,567`
- 50ケース換算: `11,189.00`
- submit score: `11,856`
- submit time: `1,966 ms`
- rank: `310`
- relative score: `38,356,611,870`
- baseline `34,394`から827改善
- 全N帯で改善
- train / validationとも約2.4%改善

### 動的固定マクロ285候補を全列挙

結果:

- fixed-only: `34,394`
- dynamic-only: `33,566`
- union: `33,518`
- union gain: `876`
- train / validationとも改善
- suffix F-run 3以上を含むseed: `141/150`

### 真の向き4状態DP候補をC bestへ追加

結果:

- local daily: `34,554 -> 34,394`
- submit: `12,101 -> 12,045`
- selected: `85/150`
- gain: `160`
- predicted / actual完全一致
- mismatch / fallback / parent failure / unreachable: 0

### macro_reselectを無効化

結果:

- local悪化: 3
- submit: `12,213 -> 12,101`
- submit time: `1,990ms -> 1,543ms`
- 低寄与処理の削除に成功

### B上位6へC探索対象を置換

結果:

- fixed6: `34,916`
- B top6: `34,600`
- gain: `316`
- union改善の95.2%を候補6件で維持

### macro_greedy_searchを30,000反復へ増加

結果:

- ITER20: `36,178`
- ITER30,000: `34,916`
- gain: `1,262`
- 10,000→30,000は45改善で飽和傾向
