# Log

### Large safe add / 時間制限攻め版

* Large safe add final 1.50/1.80 はlocal 1000seedでは小改善したが、提出でTLE。
* さらに攻めた時間制限版もTLEリスクが高いと判断。
* 最終提出は、提出実績のある `nwall + ncorner medium/small safe add` 版へ戻した。
* 最終best: submit score `10,593`, time `1,846ms`, rank `175`, relative score `42,291,331,696`。

## 2026-06-XX TODO: Large safe add final challenge

### 変更内容

* Large向けに以下2候補をbaseline fallback付きで追加評価。
  * `ncorner_large_lowmid_add`
  * `nwall_large_low_add`
* Large用時間制限:
  * start skip: `1,350,000us`
  * soft limit: `1,750,000us`
  * hard limit: `1,900,000us`
* baselineは必ず残し、追加候補がsafeかつ改善した場合のみ採用する設計。

### 1000seed結果

| 系列 | score | 現行提出版との差 |
|---|---:|---:|
| 現行提出版 | `203,089` | - |
| Large safe add版 | `203,087` | `-2` |

### 150seed結果

| 系列 | score | 現行提出版との差 |
|---|---:|---:|
| 現行提出版 | `29,904` | - |
| Large safe add版 | `29,908` | `+4` |

### Large add発動状況

* `large_add_selected`: `0/1000`
* `large_add_best_series`: 全件 `baseline`
* `large_add_gain`: `0`
* ncorner target: `245`
* nwall target: `162`
* ncorner実評価: `10`
* nwall実評価: `0`

### 考察

* Large候補は重く、baseline完成後の時刻ではほとんど評価できなかった。
* ncorner largeでは4seedで改善候補が見えたが、すべてtime fallbackにより不採用。
* nwall largeは実質未評価。
* safetyは問題ないが、score効果がほぼない。

### 判断

* 提出しない。
* 現行提出済みの `nwall + ncorner medium/small safe add` 版へ戻す。

## 2026-06-XX TODO: ncorner small low/mid addを通常採用する

### 変更内容

* Small corner low/mid向けに、10000seed由来 `ncorner_safe.small_corner_lowmid_45` をbaseline込みで通常追加評価。
* 対象条件は `N=10..12 and corner_count<=12`。
* baselineは必ず残し、追加候補がsafeかつ厳密改善した場合のみ採用。
* ncorner small追加評価に時間制限を導入。
  * start skip: `1,600,000us`
  * soft limit: `1,850,000us`
  * hard limit: `1,900,000us`
* 不要な分析コード・未使用候補定数を整理。
* `simulator.py` は変更なし。

### version

* `solver_version`: `v24_safe_add_nwall_ncorner_ms_v1`
* `macro_candidate_set_version`: `small_high_nwall_ncorner_medium_small_v1`
* `optimization_version`: `rot3_top5_safe_add_nwall_ncorner_ms_v1`

### 150seed結果

| 項目 | 前版 | 今回 | gain |
|---|---:|---:|---:|
| daily | `29,923` | `29,904` | `19` |
| 50ケース換算 | `9,974.33` | `9,968.00` | `6.33` |
| train `0..99` | `19,695` | `19,689` | `6` |
| validation `100..149` | `10,228` | `10,215` | `13` |

### 1000seed結果

| 項目 | 前版 | 今回 | gain |
|---|---:|---:|---:|
| score | `203,186` | `203,089` | `97` |

* 改善 / 同値 / 悪化: `42 / 953 / 5`
* 最大改善 / 最大悪化: `7 / 5`

### ncorner small add内訳

| group | 対象seed | gain | selected | start skipped | soft cut | hard cut |
|---|---:|---:|---:|---:|---:|---:|
| Small corner low | `102` | `74` | `26` | `8` | `14` | `2` |
| Small corner mid | `88` | `43` | `16` | `6` | `12` | `2` |
| 合計 | `190` | `117` | `42` | `14` | `26` | `4` |

### safety

* completed: `1000/1000`
* `V == M`: `1000/1000`
* `A <= T`: `1000/1000`
* `expanded <= T`: `1000/1000`
* min slack: `1`
* ncorner small add mismatch / fallback / parent failure / unreachable: `0 / 30 / 0 / 0`
* completed failure / safe failure: `4 / 4`
* baseline fallbackにより最終出力は全件成立。

### 時間

| 項目 | 前版 | 今回 | 差 |
|---|---:|---:|---:|
| simulator平均 | `1.944s` | `2.145s` | `+0.201s` |
| internal total平均 | `1,172,095us` | `1,241,993us` | `+69,898us` |
| ncorner small add平均 / 最大 | - | `43,545us / 566,806us` | - |

### 考察

* ncorner small addは1000seedで97改善し、150seedでも19改善した。
* train / validationとも改善しており、150過学習ではなさそう。
* 悪化seedが5件あるが、最大悪化は5で小さい。
* safetyは全件成立。
* ローカルsimulator平均は重く見えるが、内部total増加は約70msで、時間制限も機能している。
* 提出時間は2秒近くになる可能性があるが、hard limit付きなので許容範囲と判断。

### 判断

* 提出候補。

### 提出結果

* submit score: `10,593`
* submit time: `1,846 ms`
* rank: `175`
* relative score: `42,291,331,696`

### 前回提出との差

* submit score: `10,603 -> 10,593`
* 改善: `10`
* submit time: `1,826ms -> 1,846ms`
* time増加: `20ms`
* rank: `179 -> 175`
* 順位改善: `4`
* relative score: `42,089,043,620 -> 42,291,331,696`
* relative score改善: `+202,288,076`

### 提出後判断

* `nwall + ncorner medium/small safe add` 版は提出でも改善した。
* 1000seedでの改善傾向どおり、Small corner low/mid追加も有効だった。
* submit timeは`1,846ms`でやや重いが、時間制限付きで2秒以内に収まった。
* この版を正式baselineとする。

## 2026-06-XX TODO: ncorner small low/mid addを時間制限付きで分析する

### 変更内容

* `AHC066_NCORNER_SMALL_ADD_ANALYSIS=1` を追加。
* Small corner low/midで、10000seed由来 `ncorner_safe.small_corner_lowmid_45` をbaseline込みで追加評価。
* baselineは必ず残し、追加候補がsafeかつ厳密改善した場合のみ分析上採用。
* ncorner small追加評価に時間制限を導入。
* 不要分析コード・未使用候補集合を整理。

### 150seed結果

| 系列 | score | baseline差 | 改善 / 同値 / 悪化 |
|---|---:|---:|---:|
| baseline | `29,930` | `0` | - |
| small low | `29,920` | `-10` | `3 / 147 / 0` |
| small mid | `29,921` | `-9` | `2 / 148 / 0` |
| small lowmid | `29,911` | `-19` | `5 / 145 / 0` |
| union | `29,911` | `-19` | `5 / 145 / 0` |

### train / validation

* baseline train / validation: `19,700 / 10,230`
* union train / validation: `19,694 / 10,217`
* gain: `6 / 13`

### group別

| group | 対象seed | gain | selected | start skipped | soft cut | hard cut |
|---|---:|---:|---:|---:|---:|---:|
| Small corner low | `14` | `10` | `3` | `0` | `1` | `0` |
| Small corner mid | `13` | `9` | `2` | `3` | `4` | `0` |
| 合計 | `27` | `19` | `5` | `3` | `5` | `0` |

### safety

* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `11`
* ncorner_small_add mismatch / fallback / parent failure / unreachable: `0 / 7 / 0 / 0`
* completed failure / safe failure: `2 / 2`
* baseline fallbackにより最終出力は全件成立。

### 時間

* simulator平均 / 最大: `2.188s / 5.738s`
* internal total平均 / 最大: `1,187,616us / 3,926,951us`
* ncorner small add平均 / 最大: `38,033us / 418,899us`

### 注意

* 直前baselineは `29,923` だったが、今回CSVのbaselineは `29,930`。
* ncorner medium addのgainが前回 `20` から今回 `13` に落ちている可能性がある。
* small add自体は `19` 改善しているが、baseline差分の確認が必要。

### 判断

* ncorner small add自体は有効。
* ただし、まず通常モードでbaselineが `29,923` を再現するか確認する。
* baselineズレがなければ1000seedへ進む。
* baselineが悪化している場合は、ncorner medium add再現を先に修正する。

## 2026-06-XX TODO: ncorner_medium_lowmid_addを通常採用し、不要分析コードを整理する

### 変更内容

* Medium corner low/mid向けに、10000seed由来 `ncorner_safe.medium_corner_lowmid_45` をbaseline込みで通常追加評価。
* 対象条件は `N=13..16 and corner_count<=17`。
* baselineは必ず残し、追加候補がsafeかつ厳密改善した場合のみ採用。
* ncorner追加評価に時間制限を導入。
  * start skip: `1,500,000us`
  * soft limit: `1,800,000us`
  * hard limit: `1,900,000us`
* 不要な分析コード・未使用候補定数を整理。
* `simulator.py` は変更なし。

### version

* `solver_version`: `v23_safe_add_nwall_ncorner_medium_v1`
* `macro_candidate_set_version`: `small_high_nwall_medium_low_ncorner_medium_lowmid_v1`
* `optimization_version`: `rot3_top5_safe_add_nwall_ncorner_medium_v1`

### 150seed結果

| 項目 | baseline | 今回 | gain |
|---|---:|---:|---:|
| daily | `29,943` | `29,923` | `20` |
| 50ケース換算 | `9,981.00` | `9,974.33` | `6.67` |
| mean | `199.62` | `199.49` | `0.13` |
| train `0..99` | `19,703` | `19,695` | `8` |
| validation `100..149` | `10,240` | `10,228` | `12` |

* 改善 / 同値 / 悪化: `5 / 145 / 0`
* 最大改善 / 最大悪化: `10 / 0`

### 1000seed結果

| 項目 | baseline | 今回 | gain |
|---|---:|---:|---:|
| score | `203,270` | `203,186` | `84` |

* 改善 / 同値 / 悪化: `23 / 977 / 0`
* 最大改善 / 最大悪化: `10 / 0`

### group別

| group | 対象seed | gain | selected | start skipped |
|---|---:|---:|---:|---:|
| Medium corner low | `192` | `36` | `9` | `138` |
| Medium corner mid | `100` | `48` | `14` | `45` |
| 合計 | `292` | `84` | `23` | `183` |

### safety

* completed: `1000/1000`
* `V == M`: `1000/1000`
* `A <= T`: `1000/1000`
* `expanded <= T`: `1000/1000`
* min slack: `1`
* ncorner_add mismatch / fallback / parent failure / unreachable: `1 / 210 / 0 / 0`
* completed failure / safe failure: `1 / 1`
* baseline fallbackにより最終出力は全件成立。

### 時間

* simulator平均 / 最大: `1.944s / 4.895s`
* internal total平均 / 最大: `1,172,095us / 4,106,338us`
* ncorner add平均 / 最大: `35,108us / 568,786us`
* target medium low/mid: `292`
* start skipped: `183`
* fallback by time: `209`
* soft cut: `209`
* hard cut: `117`
* selected: `23`

### 考察

* ncorner追加は1000seedで悪化0のまま84改善した。
* 改善幅は小さいが、train / validationとも改善し、安全性が高い。
* 時間制限はかなり保守的に働いており、target 292seed中183seedが開始skipされた。
* 平均追加時間は約35msで、提出時間への影響は小さい見込み。
* 最後の小改善として提出候補とする。

### 判断

* 提出候補。
* 改善幅は小さいが、悪化0・安全・時間増小のため採用価値あり。

## 2026-06-XX TODO: ncorner_medium_lowmid_addを1000seedで確認する

### 実行条件

* `AHC066_NCORNER_ADD_ANALYSIS=1`
* baseline: small_high only + nwall medium_low add
* 対象: `N=13..16 and corner low/mid`
* 追加候補: `ncorner_safe.medium_corner_lowmid_45`
* baseline fallbackあり
* 時間制限:
  * start skip: `1,500,000us`
  * soft: `1,800,000us`
  * hard: `1,900,000us`

### 1000seed結果

| 系列 | score | baseline差 | 改善 / 同値 / 悪化 |
|---|---:|---:|---:|
| baseline | `203,270` | `0` | - |
| medium_low | `203,239` | `-31` | `8 / 992 / 0` |
| medium_mid | `203,224` | `-46` | `13 / 987 / 0` |
| medium_lowmid | `203,193` | `-77` | `21 / 979 / 0` |
| union | `203,193` | `-77` | `21 / 979 / 0` |

### 150seed部分

| 系列 | score | baseline差 | 改善 / 同値 / 悪化 |
|---|---:|---:|---:|
| baseline | `29,943` | `0` | - |
| medium_low | `29,936` | `-7` | `2 / 148 / 0` |
| medium_mid | `29,932` | `-11` | `2 / 148 / 0` |
| medium_lowmid | `29,925` | `-18` | `4 / 146 / 0` |
| union | `29,925` | `-18` | `4 / 146 / 0` |

### group別

| group | 対象seed | gain | selected | start skipped | soft cut | hard cut |
|---|---:|---:|---:|---:|---:|---:|
| Medium corner low | `192` | `31` | `8` | `134` | `136` | `95` |
| Medium corner mid | `100` | `46` | `13` | `45` | `64` | `26` |
| 合計 | `292` | `77` | `21` | `179` | `200` | `121` |

### safety

* completed: `1000/1000`
* `V == M`: `1000/1000`
* `A <= T`: `1000/1000`
* `expanded <= T`: `1000/1000`
* min slack: `1`
* ncorner_add mismatch / fallback / parent failure / unreachable: `1 / 1 / 0 / 0`
* completed failure / safe failure: `1 / 1`

### 時間

* simulator平均 / 最大: `1.980s / 5.173s`
* internal total平均 / 最大: `1,140,734us / 4,267,875us`
* ncorner add total平均 / 最大: `34,636us / 588,496us`
* medium low add平均: `13,521us`
* medium mid add平均: `21,109us`

### 考察

* 1000seedで悪化0のまま77改善した。
* 改善幅は小さいが、baseline fallbackと時間制限により安全。
* corner midの方が対象あたりの効率は良いが、lowmid全体でも悪化0なので分ける必要は薄い。
* 追加時間は平均約35msで、現在のsubmit timeから見ても許容範囲。
* 最後の小改善として通常採用を検討する。

### 判断

* ncorner_medium_lowmid_addを通常採用して150seed確認へ進む。
* 改善幅は小さいため、提出するかは150seedの時間とscoreを見て判断する。

## 2026-06-XX TODO: nwall_medium_low_addを通常候補化して確認する

### 変更内容

* Medium wall_low向けに10000seed由来 `nwall_refined.medium_low_45` 系候補を通常候補化。
* 対象条件は `N=13..16 and wall_low`。
* Smallは直近提出版の `small_high only` を維持。
* Medium wall_high / Largeは現行N帯別rot3 Balanced45を維持。
* B topK=5、C探索30,000反復、topK true DP、macro_reselect無効、Solver内部seed、stdout形式は維持。
* `simulator.py` は変更なし。

### 150seed結果

* baseline: `29,973`
* 今回: `29,943`
* gain: `30`
* 改善 / 同値 / 悪化: `11 / 139 / 0`
* 最大改善 / 最大悪化: `6 / 0`

### 1000seed結果

* baseline: `203,617`
* 今回: `203,270`
* gain: `347`
* 改善 / 同値 / 悪化: `91 / 909 / 0`
* 最大改善 / 最大悪化: `12 / 0`

### group別

| group | baseline | 今回 | gain |
|---|---:|---:|---:|
| Small | `34,933` | `34,933` | `0` |
| Medium | `78,041` | `77,694` | `347` |
| Large | `90,643` | `90,643` | `0` |
| wall_low | `89,373` | `89,026` | `347` |
| wall_high | `114,244` | `114,244` | `0` |

### M / T帯別

| 帯 | gain |
|---|---:|
| M low | `101` |
| M medium | `156` |
| M high | `90` |
| T low | `115` |
| T medium | `150` |
| T high | `82` |

### safety

* completed: `1000/1000`
* `V == M`: `1000/1000`
* `A <= T`: `1000/1000`
* `expanded <= T`: `1000/1000`
* min slack: `1`
* true_order_dp fallback / unreachable: `4 / 4`
* topK true DP mismatch / fallback / completed failure / safe failure: `3 / 3 / 3 / 3`
* 最終出力は全件成立。

### 時間

* simulator平均 / 最大: `2.024s / 5.751s`
* 直近small_high only 1000seed平均との差: `+0.068s`
* time_total_us平均: `1,148,940us`
* B固定マクロ評価平均: `503,958us`
* fixed macro Dijkstra平均: `773,851us`
* transition matrix平均: `160,934us`
* C search平均: `235,286us`

### 注意

* 通常モードでは `safe_add_enabled=false`、`safe_add_selected=0` と出ているため、safe add選択ログとしては読みにくい。
* ただしscore改善はMedium wall_lowに限定して明確に出ており、挙動は期待通り。
* 必要なら後でdebug JSONを整理する。

### 判断

* 1000seedで悪化seed0のまま347改善。
* 150seedでも30改善。
* 時間増加は平均68ms程度で、提出可能範囲。
* 提出候補とする。

### 提出結果

* submit score: `10,611`
* submit time: `1,588 ms`
* rank: `184`
* relative score: `42,188,427,291`

### 前回提出との差

* submit score: `10,625 -> 10,611`
* 改善: `14`
* submit time: `1,809ms -> 1,588ms`
* 短縮: `221ms`
* rank: `184 -> 184`
* relative score: `42,253,495,614 -> 42,188,427,291`

### 提出後判断

* `nwall_medium_low_add` 通常採用版は提出でも大きく改善した。
* local 1000seedで悪化seed0・gain347だった傾向と整合。
* submit timeも`1,588ms`で、前回より大きく短縮した。
* この版を正式baselineとする。

## 2026-06-XX TODO: ncorner_medium_lowmid_addを時間制限付きで分析する

### 変更内容

* `AHC066_NCORNER_ADD_ANALYSIS=1` を追加。
* Medium corner low/midで、10000seed由来ncorner候補をbaseline込みで追加評価。
* baselineは必ず残し、追加候補がsafeかつ改善した場合のみ分析上採用。
* 追加候補評価にglobal time guardを導入。
* 通常モードのstdout・候補集合は変更なし。

### 時間制限

* start skip: `1,500,000us`
* soft limit: `1,800,000us`
* hard limit: `1,900,000us`

### 150seed結果

| 系列 | score | baseline差 | 改善 / 同値 / 悪化 |
|---|---:|---:|---:|
| baseline | `29,943` | `0` | - |
| medium_low | `29,934` | `-9` | `3 / 147 / 0` |
| medium_mid | `29,932` | `-11` | `2 / 148 / 0` |
| medium_lowmid | `29,923` | `-20` | `5 / 145 / 0` |
| union | `29,923` | `-20` | `5 / 145 / 0` |

### train / validation

* baseline train / validation: `19,717 / 10,226`
* union train / validation: `19,700 / 10,223`
* gain: `17 / 3`

### group別

| group | 対象seed | start skipped | 評価seed | gain | selected |
|---|---:|---:|---:|---:|---:|
| medium corner low | `38` | `20` | `18` | `9` | `3` |
| medium corner mid | `12` | `5` | `7` | `11` | `2` |
| 合計 | `50` | `25` | `25` | `20` | `5` |

### safety

* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `11`
* ncorner_add mismatch / fallback / parent failure / unreachable: `0 / 0 / 0 / 0`
* completed failure / safe failure: `0 / 0`

### 時間

* simulator平均 / 最大: `1.7447s / 4.1678s`
* internal total平均 / 最大: `1,024,692us / 3,336,759us`
* ncorner add total平均 / 最大: `42,359us / 493,587us`
* start skipped: `25`
* fallback by time: `26`
* soft cut: `26`
* hard cut: `16`

### 考察

* ncorner追加は悪化0で安全に改善した。
* ただし改善幅は20/150と小さい。
* 対象50seed中25seedが時間制限でskipされており、保守的な時間制限がかなり効いている。
* 実際に評価したseedでは効果があるが、通常採用するには1000seed確認が必要。
* 改善幅が小さいため、現時点では即採用より1000seed確認を優先する。

### 判断

* このまま通常採用は見送り。
* 現設定のまま1000seedへ上げ、悪化0とgainの大きさを確認する。
* 1000seed gainが100以上なら通常採用を検討、50未満なら撤退。

## 2026-06-XX TODO: safe add候補の1000seed評価

### 変更内容

* `AHC066_SAFE_ADD_CANDIDATE_ANALYSIS=1` で、baseline込み追加候補評価を実施。
* `ncorner_sm_add`: Small/Medium corner low/midでncorner_safe候補を追加評価。
* `nwall_medium_low_add`: Medium wall_lowでnwall_refined候補を追加評価。
* 追加系列はbaselineより改善した場合のみ分析上採用。
* 通常モードのstdout・候補集合は変更なし。

### 1000seed結果

| 系列 | score | baseline差 | 改善 / 同値 / 悪化 |
|---|---:|---:|---:|
| baseline | `203,617` | `0` | - |
| ncorner_sm_add | `203,078` | `-539` | `159 / 841 / 0` |
| nwall_medium_low_add | `203,313` | `-304` | `82 / 918 / 0` |
| union | `202,993` | `-624` | `175 / 825 / 0` |

### 150seed結果

| 系列 | score | baseline差 | 改善 / 同値 / 悪化 |
|---|---:|---:|---:|
| baseline | `29,973` | `0` | - |
| ncorner_sm_add | `29,904` | `-69` | `20 / 130 / 0` |
| nwall_medium_low_add | `29,947` | `-26` | `9 / 141 / 0` |
| union | `29,899` | `-74` | `22 / 128 / 0` |

### group別

* ncorner_sm_add:
  * Small corner low/mid gain: `115`
  * Medium corner low/mid gain: `424`
* nwall_medium_low_add:
  * Medium wall_low gain: `304`

### safety

* completed: `1000/1000`
* `V == M`: `1000/1000`
* `A <= T`: `1000/1000`
* `expanded <= T`: `1000/1000`
* min slack: `1`
* 追加系列内のsafe failureは多いが、baseline込みのため最終出力は安全。

### 時間

| 項目 | 平均 | 最大 |
|---|---:|---:|
| simulator time | `2.091s` | `5.229s` |
| internal total | `1,307,603us` | `4,192,507us` |
| safe_add total | `300,517us` | `2,227,373us` |
| ncorner_sm追加 | `233,110us` | `1,467,891us` |
| nwall_medium_low追加 | `67,349us` | `978,962us` |

### 考察

* baseline込み追加候補方式は有効で、1000seedで悪化seed0を維持しながら改善した。
* ncorner_sm_addはgainが大きいが時間が重い。
* nwall_medium_low_addはgain/timeのバランスが良く、通常採用候補として最も現実的。
* Resource policyのgain `27` と比べると、safe add候補の方が優先度が高い。

### 判断

* 次は `nwall_medium_low_add` を通常候補化して150seed確認する。
* ncorner_medium_lowmidは時間打ち切り込みで次点候補。

## 2026-06-XX TODO: small_high onlyを150/1000seedで確認する

### 背景

直近のsmall_reselect通常採用版では、150seedで改善したが、Small内訳を見ると `small_high` で改善し、`small_low` で悪化していた。

### 変更内容

* `N <= 12` 全体ではなく、`N <= 12 and wall_high` のみ `small_reselect_45` を使用。
* `small_low` は従来のnwall low safe policyへ戻した。
* Medium / Large は直近提出版と同じ。
* B topK=5、C 30,000反復、topK true DP、stdout、Solver seedは維持。

### 150seed結果

| 系列 | score | nwall low safe比 | small_reselect all比 |
|---|---:|---:|---:|
| nwall low safe | `30,018` | 0 | - |
| small_reselect all | `29,986` | `-32` | 0 |
| small_high only | `29,973` | `-45` | `-13` |

* 改善 / 同値 / 悪化 vs nwall low safe: `16 / 129 / 5`
* 改善 / 同値 / 悪化 vs small_reselect all: `10 / 134 / 6`
* 最大悪化 vs small_reselect all: `7`

### 1000seed結果

| 系列 | score | nwall low safe比 | small_reselect all比 |
|---|---:|---:|---:|
| nwall low safe | `204,002` | 0 | - |
| small_reselect all | `203,687` | `-315` | 0 |
| small_high only | `203,617` | `-385` | `-70` |

* small_high only vs nwall low safe: `94 / 871 / 35`
* small_high only vs small_reselect all: `65 / 886 / 49`
* 最大改善 / 最大悪化 vs small_reselect all: `14 / 7`

### Small内訳

| group | seed数 | nwall low safe | small_reselect all | gain |
|---|---:|---:|---:|---:|
| small_low | `135` | `15,364` | `15,434` | `-70` |
| small_high | `136` | `19,954` | `19,569` | `385` |

### safety

* 150seed completed / V==M / A<=T / expanded<=T: `150/150`
* 1000seed completed / V==M / A<=T / expanded<=T: `1000/1000`
* 1000seed min slack: `1`

### 時間

* 150seed simulator平均: `1.768s`
* 150seed 内部total平均: `881,799us`
* 1000seed simulator平均: `1.956s`
* 1000seed 内部total平均: `1,033,787us`

### 判断

* small_high onlyは150seed・1000seedの両方で改善。
* small_low悪化を回避し、small_highの改善だけを取れている。
* 150過学習ではなく、1000seedでも汎化している。
* 提出候補とする。

### 提出結果

* submit score: `10,625`
* submit time: `1,809 ms`
* rank: `184`
* relative score: `42,253,495,614`

### 前回提出との差

* submit score: `10,626 -> 10,625`
* 改善: `1`
* submit time: `1,581ms -> 1,809ms`
* time増加: `228ms`
* rank: `186 -> 184`
* relative score: `42,181,166,807 -> 42,253,495,614`
* relative score改善: `+72,328,807`

### 提出後判断

* `small_high only + nwall low safe` 版は提出でもscoreを改善した。
* local 150 / 1000の傾向どおり、small_low悪化を避け、small_highの改善だけを取る方針は有効だった。
* submit timeは`1,809ms`でやや重め。
* 次に探索量増加を行う場合は、時間打ち切りを併用する必要がある。
* この版を正式baselineとする。

## 2026-06-XX TODO: small_reselectを通常候補化して150seed確認する

### 変更内容

* 通常候補policyを `nwall_low_safe` から `small_reselect + nwall_low_safe` へ変更。
* `N <= 12` では wall low/high に関係なく `small_reselect_45` を使用。
* `N >= 13` では従来の `nwall_low_safe` を維持し、`medium_low` のみN×wall候補集合、`medium_high / large_low / large_high` は現行N帯別rot3 Balanced45を使用。
* B topK=5、C探索30,000反復、topK true DP、macro_reselect無効、Solver内部seed、stdout形式は維持。
* `simulator.py` は変更なし。

### 10000seed候補C評価の結果

* baseline daily: `30,018`
* small_reselect daily: `29,956`
* baseline差: `-62`
* 改善 / 同値 / 悪化seed: `30 / 106 / 14`
* train: `19,739`
* validation: `10,217`
* 最大改善 / 最大悪化: `10 / 23`

### 採用したpolicy

```text
if N <= 12:
    small_reselect_45
else:
    nwall_low_safe
```

詳細:

```text
N <= 12:
    small_reselect_45
N = 13..16 and wall_low:
    nwall medium_low候補集合
N = 13..16 and wall_high:
    現行N帯別rot3 Balanced45
N = 17..20:
    現行N帯別rot3 Balanced45
```

### version

* `solver_version`: `v20_small_reselect_nwall_low_safe_v1`
* `macro_candidate_set_version`: `small_reselect_nwall_low_safe_v1`
* `optimization_version`: `rot3_balanced45_top5_small_reselect_v1`

### 確認結果

* release build: 成功
* quick seed0000: 成功
* quick seed0075: 成功
* quick seed0130: 成功
* daily: `29,986`
* baseline `30,018`との差: `-32`
* 10000候補C評価の `small_reselect 29,956`との差: `+30`
* 50ケース換算: `9,995.33`
* train `0..99`: `19,762`
* validation `100..149`: `10,224`
* 改善 / 同値 / 悪化seed: `22 / 113 / 15`
* 最大改善 / 最大悪化: `10 / 23`

### N帯別結果

| N帯              | baseline |       今回 | gain |
| --------------- | -------: | -------: | ---: |
| Small `10..12`  |  `5,711` |  `5,679` | `32` |
| Medium `13..16` | `13,831` | `13,831` |  `0` |
| Large `17..20`  | `10,476` | `10,476` |  `0` |

* `candidate_policy_used_small_reselect` seed数: `41/150`

### Small内訳

| group      | baseline |      今回 |  gain | 改善 / 同値 / 悪化 |
| ---------- | -------: | ------: | ----: | -----------: |
| small_low  |  `2,190` | `2,203` | `-13` | `6 / 2 / 10` |
| small_high |  `3,521` | `3,476` |  `45` | `16 / 2 / 5` |

### M / T帯別

#### M帯

| M帯     | baseline |       今回 | gain |
| ------ | -------: | -------: | ---: |
| low    |  `6,399` |  `6,385` | `14` |
| medium |  `8,038` |  `8,046` | `-8` |
| high   | `15,581` | `15,555` | `26` |

#### T帯

| T帯     | baseline |       今回 | gain |
| ------ | -------: | -------: | ---: |
| low    |  `6,572` |  `6,556` | `16` |
| medium |  `9,443` |  `9,433` | `10` |
| high   | `14,003` | `13,997` |  `6` |

### safety

* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `11`
* true_order_dp mismatch / fallback / parent failure / unreachable: `0 / 0 / 0 / 0`
* topK true DP mismatch / fallback / parent failure / unreachable: `2 / 2 / 0 / 0`
* topK true DP completed failure / safe failure: `2 / 2`

### 時間

| 項目                     | nwall low safe |            今回 |            差 |
| ---------------------- | -------------: | ------------: | -----------: |
| simulator平均            |      `1.9134s` |     `1.5474s` |   `-0.3660s` |
| simulator最大            |      `4.7980s` |     `4.0232s` |   `-0.7748s` |
| 内部total平均              |    `965,403us` |   `816,373us` | `-149,030us` |
| 内部total最大              |  `3,876,880us` | `3,057,116us` | `-819,764us` |
| B固定マクロ評価平均             |    `464,901us` |   `394,893us` |  `-70,008us` |
| fixed macro Dijkstra平均 |    `620,887us` |   `522,603us` |  `-98,284us` |
| transition matrix平均    |    `131,501us` |   `108,033us` |  `-23,468us` |
| C build平均              |     `37,208us` |    `30,246us` |   `-6,961us` |
| C search平均             |    `227,811us` |   `190,418us` |  `-37,393us` |
| true DP平均              |      `3,247us` |     `2,596us` |     `-651us` |

### 考察

* small_reselect通常採用版は、baseline `30,018` から `32` 改善した。
* 10000seed候補C評価時の `29,956` までは再現せず、差は `+30` だった。
* 差分は9seedのみで、通常採用経路としては許容範囲。
* 改善はSmallに限定され、Medium / Largeは完全同値。
* Small内では、small_highが45改善した一方、small_lowは13悪化した。
* したがって、次に詰めるなら `small_high` だけ small_reselectを使い、small_lowはbaseline維持にする案が有力。
* 時間はnwall low safe版より大幅に軽くなり、提出時間リスクは低い。
* safetyも最終出力は全件成立している。

### 判断

* small_reselect通常採用版は提出候補。
* score改善・時間短縮・safetyのバランスが良い。
* まず提出してよい。
* 余裕があれば、次に `small_high only` 版を試す。

### 提出結果

* submit score: `10,626`
* submit time: `1,581 ms`
* rank: `186`
* relative score: `42,181,166,807`

### 前回提出との差

* submit score: `10,628 -> 10,626`
* 改善: `2`
* submit time: `1,652ms -> 1,581ms`
* 短縮: `71ms`
* rank: `178 -> 186`
* relative score: `42,244,676,556 -> 42,181,166,807`

### 提出後判断

* `small_reselect + nwall low safe` 版は提出でもscoreを改善した。
* 改善幅は小さいが、submit timeが`1,581ms`まで短縮され、時間安全性も高い。
* 順位とrelative scoreは周囲の更新により下がったが、submit scoreベストは更新。
* この版を正式baselineとする。
* 次は、local分析で見えた `small_high only` を試す候補。

## 2026-06-XX TODO: 10000seed rot3 SA結果から候補集合を設計する

### 実行条件

* 入力: `result_v23_sa_10000.csv`
* rows: `10,000`
* 現在baseline: `nwall_low_safe_rot3_balanced45_v1`
* local daily: `30,018`
* submit best: `10,628`, `1,652ms`, `rank 178`

### 全体結果

* 最新通常score合計: `2,051,424`
* mean / median: `205.14 / 181`
* min / max: `45 / 743`
* rot3 SA best gain合計: `23,642`
* best更新 / 同値 / 悪化: `6,528 / 825 / 2,647`
* top10候補行数: `100,000`
* unique macro数: `6,910`

### 特徴量別傾向

* Smallの残りgainが最大。
* N×wallでは `small_high` と `large_low` が特に有望。
* `large_high` は残りgainが小さく、現行維持推奨。
* cornerでは low/mid に残りgainがあり、Large corner highはほぼ伸びない。

### 作成した候補集合

* `small_reselect_45`
* `nwall_refined`
  * `small_low_45`
  * `small_high_45`
  * `medium_low_45`
  * `large_low_45`
  * optional `medium_high_45`
* `ncorner_safe`
  * `small_corner_lowmid_45`
  * `medium_corner_lowmid_45`
  * `large_corner_lowmid_45`

### 候補集合サマリ

| set | candidates | group_occ_sum | group_pos_gain_sum | group_neg_count_sum | min_group_gain | avg_len | max_len |
|---|---:|---:|---:|---:|---:|---:|---:|
| small_reselect | 45 | 3911 | 9631 | 1478 | -16 | 11.33 | 15 |
| nwall_small_low | 45 | 1490 | 1887 | 686 | -15 | 9.96 | 12 |
| nwall_small_high | 45 | 2786 | 8359 | 913 | -16 | 11.82 | 15 |
| nwall_medium_low | 45 | 1844 | 1614 | 1104 | -22 | 11.76 | 14 |
| nwall_large_low | 45 | 2849 | 5324 | 1329 | -36 | 13.38 | 16 |
| nwall_medium_high | 45 | 4078 | 4633 | 2740 | -41 | 13.56 | 16 |
| ncorner_small_corner_lowmid | 45 | 2414 | 4769 | 957 | -16 | 10.84 | 14 |
| ncorner_medium_corner_lowmid | 45 | 3307 | 3230 | 2083 | -23 | 12.67 | 15 |
| ncorner_large_corner_lowmid | 45 | 5059 | 6644 | 3171 | -36 | 14.27 | 16 |

### 判断

* 次は `small_reselect`, `nwall_refined`, `ncorner_safe` の3系列を150seedでC評価する。
* 最有力は `small_reselect` と `nwall_refined`。
* `large_high` や `large corner high` は現行維持が安全。
* `large_low` はgainが大きいがnegativeも多いため、C評価で慎重に見る。

## 2026-06-XX TODO: nwall low safe提出候補の確認

### 変更内容

* `nwall low only` から、gainが小さく重い可能性のある `large_low` を現行候補維持へ戻した。
* 通常候補policyを `nwall_low_safe_rot3_balanced45_v1` とした。
* 採用policy:
  * `small_low`: nwall候補
  * `medium_low`: nwall候補
  * `large_low`: 現行N帯別rot3 Balanced45
  * high-wall各group: 現行N帯別rot3 Balanced45
* B上位5、C 30,000反復、近傍比率、topK true DP、Solver内部seedは維持。
* `simulator.py`は変更なし。

### 確認結果

* daily: `30,018`
* 50ケース換算: `10,006.00`
* 現行提出版 `30,096`との差: `-78`
* nwall low all `30,016`との差: `+2`
* train `0..99`: `19,786`
* validation `100..149`: `10,232`
* 改善 / 同値 / 悪化seed: `29 / 106 / 15`
* 最大改善 / 最大悪化: `-10 / +8`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `35`

### group別

| group | baseline | 今回 | gain | 改善 / 同値 / 悪化 |
|---|---:|---:|---:|---:|
| small_low | `2,222` | `2,190` | `32` | `8 / 7 / 3` |
| medium_low | `6,465` | `6,419` | `46` | `21 / 6 / 12` |
| large_low | `3,565` | `3,565` | `0` | `0 / 15 / 0` |
| high-wall全体 | `17,844` | `17,844` | `0` | `0 / 78 / 0` |

### safety

* true_order_dp mismatch / fallback / parent failure / unreachable: `0 / 0 / 0 / 0`
* topK true DP fallback / mismatch / completed failure / safe failure: `0 / 0 / 0 / 0`

### 時間

| 項目 | 現行提出版 | 今回 | 増加 |
|---|---:|---:|---:|
| simulator平均 | `1.4636s` | `1.9134s` | `+0.4498s` |
| simulator最大 | `3.7006s` | `4.7980s` | `+1.0974s` |
| 内部total平均 | `800,842us` | `965,403us` | `+164,561us` |
| B固定マクロ評価平均 | `386,254us` | `464,901us` | `+78,647us` |
| fixed macro Dijkstra平均 | `514,690us` | `620,887us` | `+106,198us` |
| C search平均 | `186,653us` | `227,811us` | `+41,157us` |

### 考察

* score面では、現行提出版から78改善し、50ケース換算で約26改善した。
* `large_low`を現行維持へ戻してもscore悪化は2のみで、safety failureは消えた。
* 候補policyとしては、`small_low + medium_low`だけnwallを使うのが最も安全。
* 一方、実行時間は現行提出版よりかなり重い。
* Dijkstra run数やtransition build数はほぼ同じであり、回数増加ではなく候補中身・検索コスト・実行揺れが原因と考えられる。
* submit time 2秒制限に対して余裕が小さく、そのまま提出するかは慎重判断。

### 判断

* score面・safety面では提出候補。
* 時間面ではリスクが高いため、提出前にもう一度150seed時間確認を推奨。
* 時間が再現して重い場合は提出を控え、現行提出版を維持する。

### 提出結果

* submit score: `10,628`
* submit time: `1,652 ms`
* rank: `179`
* relative score: `42,306,150,445`

### 前回提出との差

* submit score: `10,670 -> 10,628`
* 改善: `42`
* submit time: `1,802ms -> 1,652ms`
* 短縮: `150ms`
* rank: `193 -> 179`
* 順位改善: `14`
* relative score: `42,106,703,209 -> 42,306,150,445`
* relative score改善: `+199,447,236`

### 提出後判断

* nwall low safe版は提出でも改善した。
* ローカルでは時間リスクが懸念されたが、提出時間は`1,652ms`で前回より`150ms`短縮した。
* small_low / medium_lowのみN×wall候補集合を使い、large_lowとhigh-wall側は現行候補維持にした判断は有効だった。
* この版を正式baselineとする。
* 次は10000seedのrot3 SA分析により、汎用候補・wall/corner/complexity閾値・安全なlow-wall候補集合を再選定する。

### 修正後の確認結果

* release build: 成功
* daily: `30,016`
* 50ケース換算: `10,005.33`
* baseline `30,096`との差: `-80`
* 前回バグ版 `30,380`との差: `-364`
* split analysis期待値 `29,999〜30,001`との差: `+15〜17`
* train `0..99`: `19,788`
* validation `100..149`: `10,228`
* train gain: `53`
* validation gain: `27`
* 改善 / 同値 / 悪化seed: `34 / 98 / 18`
* 最大改善 / 最大悪化: `-10 / +10`

### low-wall group別差

| group | baseline | 今回 | gain | 改善 / 同値 / 悪化 |
|---|---:|---:|---:|---:|
| small_low | `2,222` | `2,190` | `32` | `8 / 7 / 3` |
| medium_low | `6,465` | `6,419` | `46` | `21 / 6 / 12` |
| large_low | `3,565` | `3,563` | `2` | `5 / 7 / 3` |

### high-wall group

* small_high: `3,521 -> 3,521`
* medium_high: `7,412 -> 7,412`
* large_high: `6,911 -> 6,911`
* high-wall側は現行候補維持で完全同値。

### safety

* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `35`
* true_order_dp mismatch / fallback / parent failure / unreachable: `0 / 0 / 0 / 0`
* topK true DP mismatch / fallback / parent failure / unreachable: `1 / 1 / 0 / 0`
* topK true DP completed failure / safe failure: `1 / 1`

### 時間

* simulator平均 / 最大: `2.0189s / 5.4152s`
* 内部total平均 / 最大: `1,036,843us / 4,005,018us`
* B固定マクロ評価平均: `498,949us`
* fixed macro Dijkstra平均: `668,243us`
* transition matrix平均: `143,465us`
* C build平均: `39,454us`
* C search平均: `249,205us`
* true DP平均: `3,116us`

### 判断

* 原因修正により、前回の大幅悪化は解消した。
* 通常実装はsplit analysis期待値にかなり近づき、baselineから80改善した。
* score面では採用候補だが、実行時間が現行提出版より大きく悪化しており、提出時間2秒制限に対してリスクが高い。
* そのまま提出は慎重判断。
* 次は、gainが小さく重い可能性のある`large_low`を現行維持に戻す、または提出前高速化を検討する。

## 2026-06-XX TODO: B→C候補数をtop5へ変更する

### 変更内容

* N帯別rot3 Balanced45採用版で、B評価後にC探索へ渡す候補数を`6`から`5`へ変更。
* C探索対象候補数およびC上位true DP対象もtop5に合わせて縮小。
* N帯別rot3 Balanced45候補集合、C探索反復数`30,000`、近傍比率`4:4:2`、macro_reselect無効、Solver内部seedは維持。
* `optimization_version`を`balanced45_rot3_top5_true_dp_v1`へ更新。
* `simulator.py`は変更なし。

### 実行条件

* baseline top6版: `30,080`
* 比較対象: N帯別rot3 Balanced45 + B上位5
* daily seed: `0..149`
* B→C topK: `5`
* C探索: 各候補`30,000`反復
* 近傍比率: swap / insert / segment relocate = `4 : 4 : 2`
* segment relocate長: `2..=4`
* macro_reselect: 無効

### 確認結果

* release build: 成功
* quick: 成功
* daily: `30,096`
* 50ケース換算: `10,032.00`
* mean: `200.64`
* median: `177.0`
* min / max: `58 / 587`
* top6版 `30,080`との差: `+16`
* 旧baseline `32,133`との差: `-2,037`
* train `0..99`: `19,841`
* validation `100..149`: `10,255`
* train top6比: `+12`
* validation top6比: `+4`
* top6比 改善 / 同値 / 悪化seed: `0 / 145 / 5`
* 最大悪化: `4`
* min slack: `35`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`

### top6比で悪化したseed

| seed |  N |  M |     T | top6 | top5 | 悪化 |
| ---: | -: | -: | ----: | ---: | ---: | -: |
|    4 | 16 | 16 |  1487 |  191 |  195 | +4 |
|   33 | 11 | 21 |  1793 |  225 |  227 | +2 |
|   49 | 12 | 19 |  1742 |  212 |  214 | +2 |
|   68 | 20 | 26 | 10237 |  288 |  292 | +4 |
|  132 | 18 | 21 |  4252 |  276 |  280 | +4 |

### N / M / T帯別のtop6比

#### N帯別

| N帯              |     top6 |     top5 |    差 | 悪化seed |
| --------------- | -------: | -------: | ---: | -----: |
| Small `10..12`  |  `5,739` |  `5,743` | `+4` |      2 |
| Medium `13..16` | `13,873` | `13,877` | `+4` |      1 |
| Large `17..20`  | `10,468` | `10,476` | `+8` |      2 |

#### M帯別

| M帯              |     top6 |     top5 |     差 | 悪化seed |
| --------------- | -------: | -------: | ----: | -----: |
| low `5..11`     |  `6,407` |  `6,407` |   `0` |      0 |
| medium `12..19` |  `8,068` |  `8,074` |  `+6` |      2 |
| high `20..40`   | `15,605` | `15,615` | `+10` |      3 |

#### T帯別

| T帯     |     top6 |     top5 |    差 | 悪化seed |
| ------ | -------: | -------: | ---: | -----: |
| low    |  `6,577` |  `6,581` | `+4` |      1 |
| medium |  `9,483` |  `9,487` | `+4` |      2 |
| high   | `14,020` | `14,028` | `+8` |      2 |

### B top5 / C bestのrot3採用状況

* B top5にrot3が1件以上入ったseed数: `129/150`
* B top5が全部rot3だったseed数: `91/150`
* B top5 bestがrot3だったseed数: `109/150`
* C bestがrot3だったseed数: `109/150`
* B top5内rot3数平均: `3.72/5`
* true DP final selected: `9/150`
* true DP final gain合計: `13`

#### B top5内rot3数分布

| rot3数 | seed数 |
| ----: | ----: |
|     0 |    21 |
|     1 |     7 |
|     2 |     8 |
|     3 |    12 |
|     4 |    11 |
|     5 |    91 |

### safety

* mismatch: `0`
* fallback: `0`
* parent failure: `0`
* unreachable: `0`
* completed failure: `0`
* safe failure: `0`

### 時間

| 項目                     |         top6版 |         top5版 |             短縮 |
| ---------------------- | ------------: | ------------: | -------------: |
| simulator平均            |     `2.1940s` |     `1.4636s` |     `-0.7303s` |
| simulator最大            |     `5.5409s` |     `3.7006s` |     `-1.8403s` |
| 内部total平均              | `1,107,335us` |   `800,842us` |   `-306,493us` |
| 内部total最大              | `4,448,255us` | `2,944,637us` | `-1,503,618us` |
| B固定マクロ評価平均             |   `497,622us` |   `386,254us` |   `-111,368us` |
| fixed macro Dijkstra平均 |   `704,208us` |   `514,690us` |   `-189,518us` |
| transition matrix平均    |   `172,723us` |   `108,025us` |    `-64,698us` |
| C total平均              |   `351,601us` |   `216,283us` |   `-135,318us` |
| C build平均              |    `47,485us` |    `29,630us` |    `-17,855us` |
| C search平均             |   `304,116us` |   `186,653us` |   `-117,463us` |
| true DP平均              |     `3,457us` |     `1,964us` |     `-1,493us` |

### 遅いseed比較

| seed |  N |  M |     T | score |   top6内部total |   top5内部total |             短縮 |
| ---: | -: | -: | ----: | ----: | ------------: | ------------: | -------------: |
|   75 | 19 | 37 | 17710 |   450 | `4,448,255us` | `2,944,637us` | `-1,503,618us` |
|  130 | 20 | 40 |  4026 |   587 | `4,336,085us` | `2,705,788us` | `-1,630,297us` |
|   71 | 20 | 29 | 15404 |   415 | `3,810,861us` | `2,334,045us` | `-1,476,816us` |
|   63 | 18 | 33 |  7201 |   526 | `3,582,990us` | `2,585,826us` |   `-997,164us` |
|   60 | 19 | 32 | 10144 |   445 | `3,456,611us` | `2,451,196us` | `-1,005,415us` |

### 考察

* B→C候補数を6から5へ減らすことで、dailyは16悪化した。
* 悪化seedは5件のみで、最大悪化は4だった。
* 旧baseline `32,133`からは依然として2,037改善しており、rot3候補採用の大幅改善はほぼ維持できた。
* 一方、実行時間は大幅に改善し、simulator平均は2.1940sから1.4636sへ短縮した。
* 内部total平均も1.107sから0.801sへ短縮し、前回提出時の時間帯に近づいた。
* 特に重いseedで1.0〜1.6秒級の内部時間短縮が出ており、提出安全性が大きく改善した。
* C bestがrot3だったseed数はtop6版と同じ109であり、削った6位候補は多くのseedで最終bestには不要だったと考えられる。
* `true_dp_top6_*`という項目名は残っているが、実際の対象候補数はtopK=5に合わせて減っている。

### 判断

* top5版を正式採用する。
* score低下16に対して時間短縮が非常に大きく、提出候補としてはtop6版より安全。
* 次は提出前Reviewerまたは最終daily確認を行い、問題なければ提出する。

### 提出結果

* submit score: `10,670`
* submit time: `1,802 ms`
* rank: `193`
* relative score: `42,106,703,209`

### 前回提出との差

* submit score: `11,403 -> 10,670`
* 改善: `733`
* submit time: `1,850ms -> 1,802ms`
* 短縮: `48ms`
* rank: `293 -> 193`
* 順位改善: `100`
* relative score: `39,680,155,300 -> 42,106,703,209`
* relative score改善: `+2,426,547,909`

### 現在位置

* 1位: `47,600,745,959`
* 20位: `45,395,365,526`
* 100位: `43,613,941,010`
* 200位: `41,976,880,608`
* 現在: `42,106,703,209`
* 200位ラインとの差: `+129,822,601`
* 100位ラインとの差: `-1,507,237,801`

### 相対スコアからの推定submit score差

推定式は `相手score ≒ 自分score × 自分relative / 相手relative` とした。  
実際のrelative scoreはケース別相対スコアの合計であるため、厳密値ではなく順位帯との距離感を見るための目安。

| 位置 | relative score | 推定submit score | 現在との差 | 1ケース平均差 |
|---|---:|---:|---:|---:|
| 1位 | `47,600,745,959` | 約`9,438` | `-1,232` | 約`-24.6` |
| 20位 | `45,395,365,526` | 約`9,897` | `-773` | 約`-15.5` |
| 100位 | `43,613,941,010` | 約`10,301` | `-369` | 約`-7.4` |
| 現在 | `42,106,703,209` | `10,670` | `0` | `0.0` |
| 200位 | `41,976,880,608` | 約`10,703` | `+33` | 約`+0.7` |

### 提出後判断

* N帯別rot3 Balanced45 + B上位5は提出でも大幅改善した。
* 前回提出からsubmit scoreを733改善し、relative scoreも約24.3億改善した。
* 実行時間は1,802msで、2秒制限に対して約198msの余裕を確保した。
* 順位は293位から193位へ上昇し、200位ラインを上回った。
* 現在は200位ラインより推定submit scoreで約33良い位置。
* 100位ラインまでは推定submit scoreで約369、1ケース平均で約7.4手の改善が必要。
* この版を正式baselineとする。

### 少数seedログ確認

対象seed:

* `0000`
* `0071`
* `0075`
* `0130`

#### score比較

| seed |  N |  M |     T | current | iter20000 | cond_iter | iter15000 | top5 |
| ---: | -: | -: | ----: | ------: | --------: | --------: | --------: | ---: |
| 0000 | 15 | 29 |  1674 |     288 |       288 |       288 |       288 |  288 |
| 0071 | 20 | 29 | 15404 |     415 |       415 |       415 |       415 |  415 |
| 0075 | 19 | 37 | 17710 |     450 |       453 |       453 |       453 |  450 |
| 0130 | 20 | 40 |  4026 |     587 |       588 |       588 |       588 |  587 |

#### score差分合計

| variant   | score差分 |
| --------- | ------: |
| iter20000 |    `+4` |
| cond_iter |    `+4` |
| iter15000 |    `+4` |
| top5      |     `0` |

#### 時間

| seed | current total | current C search | iter20000 time | iter15000 time |   top5 time |
| ---: | ------------: | ---------------: | -------------: | -------------: | ----------: |
| 0000 |   `970,491us` |      `168,406us` |     `73,182us` |     `73,361us` |  `92,433us` |
| 0071 | `1,546,349us` |      `277,537us` |     `71,120us` |     `55,748us` |  `80,232us` |
| 0075 | `2,255,033us` |      `349,905us` |    `102,102us` |     `84,236us` | `117,613us` |
| 0130 | `2,325,259us` |      `279,224us` |     `97,107us` |     `91,032us` | `109,232us` |

平均:

* current total: `1,774,283us`
* current C search: `268,768us`
* iter20000 variant time: `85,878us`
* iter15000 variant time: `76,094us`
* top5 variant time: `99,878us`

#### safety

* mismatch: `0`
* fallback: `0`
* parent failure: `0`
* unreachable: `0`
* completed failure: `0`
* safe failure: `0`

#### 考察

* C探索反復数を減らすvariantは、重いseed `0075` と `0130` でscoreが悪化した。
* `iter20000`、`cond_iter`、`iter15000`はいずれも4seed合計でscoreが4悪化した。
* `top5`は4seedすべてでscoreを維持した。
* 重いseedほどC探索品質が効いている可能性があり、反復数削減は慎重に扱う必要がある。
* `top5`は探索反復数を削らず、B→C候補数を1つ減らすため、品質低下が小さい可能性がある。
* 次は分析モードdailyで`top5`を中心に確認する。

#### 判断

* 現時点では`top5`が最有力。
* C探索反復数削減は保留。
* 次に`top5`のdaily劣化と時間短縮を確認する。

## 2026-06-XX TODO: 通常候補集合をN帯別rot3 Balanced45へ置換する

### 変更内容

* 通常モードの固定マクロ候補集合を、現行N帯別Balanced45からN帯別rot3 Balanced45へ置換。
* 候補数は各N帯45件を維持。
* B上位6、C探索、C上位6 true DP、最終候補比較、Solver内部seed、近傍比率、macro_reselect無効は維持。
* `macro_candidate_set_version`を`n_band_rot3_balanced45_v1`へ更新。
* `optimization_version`を`balanced45_rot3_top6_true_dp_v1`へ更新。
* `simulator.py`は変更なし。

### 実行条件

* baseline: `32,133`
* 比較対象: rot3 compressed Balanced45分析結果 `30,087`
* daily seed: `0..149`
* C探索: 各候補`30,000`反復
* 近傍比率: swap / insert / segment relocate = `4 : 4 : 2`
* segment relocate長: `2..=4`
* macro_reselect: 無効

### 候補集合version

* `macro_candidate_set_version`: `n_band_rot3_balanced45_v1`
* `optimization_version`: `balanced45_rot3_top6_true_dp_v1`
* `solver_version`: `v17_rot3_balanced45_v1`

### N帯別候補内訳

* Small `10..12`: rot3 `21`, existing `24`, total `45`
* Medium `13..16`: rot3 `27`, existing `18`, total `45`
* Large `17..20`: rot3 `26`, existing `19`, total `45`

### 確認結果

* release build: 成功
* quick: 成功
* daily: `30,080`
* 50ケース換算: `10,026.67`
* mean: `200.53`
* median: `177.0`
* min / max: `58 / 587`
* baseline `32,133`との差: `-2,053`
* 分析Balanced45 `30,087`との差: `-7`
* train `0..99`: `19,829`
* validation `100..149`: `10,251`
* train gain: `1,342`
* validation gain: `711`
* 改善 / 同値 / 悪化seed: `108 / 42 / 0`
* 最大gain: `59`
* min slack: `35`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`

### N / M / T帯別gain

#### N帯別

| N帯              | baseline |       今回 |  gain |  改善 / 同値 / 悪化 | C best rot3 |
| --------------- | -------: | -------: | ----: | ------------: | ----------: |
| Small `10..12`  |  `6,073` |  `5,739` | `334` | `23 / 18 / 0` |        `23` |
| Medium `13..16` | `14,744` | `13,873` | `871` | `52 / 21 / 0` |        `53` |
| Large `17..20`  | `11,316` | `10,468` | `848` |  `33 / 3 / 0` |        `33` |

#### M帯別

| M帯              | baseline |       今回 |    gain |  改善 / 同値 / 悪化 | C best rot3 |
| --------------- | -------: | -------: | ------: | ------------: | ----------: |
| low `5..11`     |  `6,743` |  `6,407` |   `336` | `32 / 24 / 0` |        `34` |
| medium `12..19` |  `8,596` |  `8,068` |   `528` | `32 / 12 / 0` |        `31` |
| high `20..40`   | `16,794` | `15,605` | `1,189` |  `44 / 6 / 0` |        `44` |

#### T帯別

| T帯                  | baseline |       今回 |    gain |  改善 / 同値 / 悪化 | C best rot3 |
| ------------------- | -------: | -------: | ------: | ------------: | ----------: |
| low `282..1674`     |  `6,942` |  `6,577` |   `365` | `26 / 24 / 0` |        `26` |
| medium `1704..3205` | `10,063` |  `9,483` |   `580` | `39 / 11 / 0` |        `40` |
| high `3234..21404`  | `15,128` | `14,020` | `1,108` |  `43 / 7 / 0` |        `43` |

### B top6 / C bestのrot3採用状況

* B top6にrot3が1件以上入ったseed数: `130/150`
* B top6が全部rot3だったseed数: `90/150`
* B top6 bestがrot3だったseed数: `109/150`
* C bestがrot3だったseed数: `109/150`
* B top6内rot3数平均: `4.48/6`
* top6 true DP final selected: `9/150`
* top6 true DP final gain合計: `16`

#### B top6内rot3数分布

| rot3数 | seed数 |
| ----: | ----: |
|     0 |    20 |
|     1 |     6 |
|     2 |     3 |
|     3 |    11 |
|     4 |    13 |
|     5 |     7 |
|     6 |    90 |

### C best頻度上位

| 頻度 | macro              |
| -: | ------------------ |
|  8 | `FFFFLFFFFFFFFRFR` |
|  7 | `FFFFRFFFFFFFLFL`  |
|  6 | `FFFFLFFFFFFFRFR`  |
|  6 | `FFFFRFFFFFFLFL`   |
|  6 | `FFFFFFLFFFFFRFR`  |
|  6 | `FFFFFLFFFFFRFR`   |
|  6 | `FFFFRFFFFFFFFLFL` |
|  6 | `FFFFLFFFFFFRFR`   |
|  5 | `FFFFFFLFFFFFFRFR` |
|  5 | `FFFFFFFLFFFFFRFR` |
|  5 | `FFFFFFLFFFFRFR`   |

### 大改善seed

| seed |  N |  M |     T | baseline |  今回 | gain | C best             |
| ---: | -: | -: | ----: | -------: | --: | ---: | ------------------ |
|  136 | 18 | 25 |  4747 |      448 | 389 |   59 | `FFFFLFFFFFFFRFR`  |
|   82 | 17 | 29 | 10087 |      530 | 471 |   59 | `FFFFLFFFFFFFFRFR` |
|   92 | 11 | 19 |  1661 |      286 | 228 |   58 | `FFFFFLFFFFFFRFR`  |
|   63 | 18 | 33 |  7201 |      578 | 526 |   52 | `FFFFFFLFFFFFFRFR` |
|   14 | 17 | 25 |  4223 |      440 | 390 |   50 | `FFFFFFLFFFFFRFR`  |
|  138 | 19 | 22 |  3660 |      451 | 403 |   48 | `FFFFFFRFFFFFLFL`  |
|   71 | 20 | 29 | 15404 |      462 | 415 |   47 | `FFFFFFLFFFFFFRFR` |
|   32 | 16 | 31 |  5271 |      582 | 536 |   46 | `FFFFLFFFFFFFFRFR` |
|   34 | 16 | 28 |  6537 |      407 | 361 |   46 | `FFFFFRFFFFFFFLFL` |
|  135 | 19 | 25 |  2760 |      390 | 346 |   44 | `FFFFRFFFFFFFFLFL` |

### safety

* mismatch: `0`
* fallback: `0`
* parent failure: `0`
* unreachable: `0`
* completed failure: `0`
* safe failure: `0`

### 時間

* simulator平均 / 最大: `2.1940s / 5.5409s`
* 内部total平均 / 最大: `1,107,335us / 4,448,255us`
* B固定マクロ評価平均 / 最大: `497,622us / 2,169,703us`
* fixed macro Dijkstra平均 / 最大: `704,208us / 2,971,153us`
* transition matrix平均 / 最大: `172,723us / 819,511us`
* C total平均 / 最大: `351,601us / 1,359,545us`
* C build平均 / 最大: `47,485us / 270,710us`
* C search平均 / 最大: `304,116us / 1,088,835us`
* top6 true DP total平均 / 最大: `3,457us / 24,362us`

#### 旧baselineとの時間比較

| 項目                     |   旧baseline |            今回 |           増加 |
| ---------------------- | ----------: | ------------: | -----------: |
| simulator平均            |   `1.5858s` |     `2.1940s` |    `+0.608s` |
| 内部total平均              | `815,640us` | `1,107,335us` | `+291,695us` |
| B固定マクロ評価平均             | `367,804us` |   `497,622us` | `+129,818us` |
| fixed macro Dijkstra平均 | `512,727us` |   `704,208us` | `+191,481us` |
| C search平均             | `222,286us` |   `304,116us` |  `+81,830us` |

### 遅いseed

| seed |  N |  M |     T | score |       内部total |
| ---: | -: | -: | ----: | ----: | ------------: |
|   75 | 19 | 37 | 17710 |   450 | `4,448,255us` |
|  130 | 20 | 40 |  4026 |   587 | `4,336,085us` |
|   71 | 20 | 29 | 15404 |   415 | `3,810,861us` |
|   63 | 18 | 33 |  7201 |   526 | `3,582,990us` |
|   60 | 19 | 32 | 10144 |   445 | `3,456,611us` |

### 考察

* 通常モードでN帯別rot3 Balanced45候補を採用した結果、daily `30,080`となり、分析値`30,087`をさらに7改善した。
* seed 50で通常最終比較側の候補が分析Balanced45系列より7良く、既存最終比較を維持した効果が出た。
* baseline `32,133`から2,053改善し、50ケース換算で約684改善した。
* trainで1,342、validationで711改善し、両方で大幅改善した。
* 改善seedは108、悪化seedは0であり、score面では正式採用すべき候補集合である。
* High M、High T、Large Nで特に強く、順位改善に必要な高scoreケース改善と方向が一致している。
* B top6が全てrot3になるseedが90あり、rot3が固定マクロ候補集合の主力になった。
* safetyは問題なく、completed、`V == M`、`A <= T`、`expanded <= T`は全seedで成立した。
* 一方で実行時間は大きく悪化した。内部total平均は約1.11秒、simulator平均は約2.19秒であり、前回提出時間1,850msを考えると、そのまま提出するにはTLEリスクが高い。
* 特にHigh N / High M / High Tのseedでfixed macro DijkstraとC searchが重くなっている。
* score面では採用確定だが、提出前に高速化または時間安全化が必要である。

### 判断

* N帯別rot3 Balanced45候補集合はscore面では正式採用する。
* ただし、このまま提出するのは実行時間リスクが高い。
* 次TODOは、rot3 Balanced45採用版の高速化・時間安全化とする。
* score改善が非常に大きいため、多少scoreを削ってでも2秒制限内に収める価値がある。

## 2026-06-XX TODO: 75候補からN帯別45候補を再選定する

### 変更内容

* `AHC066_ROT3_COMPRESS45_ANALYSIS=1`の専用分析モードを追加。
* 現行N帯別Balanced45候補とrot3固定30候補の計75候補を母集団とした。
* 75候補版のB top6・C best・selected・gainを候補ごとに集計し、N帯別にFrequency / Gain / Balancedの45候補集合を構築。
* 各45候補集合に、通常と同じB上位6・C 30,000反復・C上位6 true DPを適用。
* baseline、expanded75、Frequency45、Gain45、Balanced45、unionを比較。
* 通常モードでは候補集合を変更せず、stdout・RNG系列への副作用なし。
* `simulator.py`は変更なし。

### 実行条件

* baseline: `32,133`
* daily seed: `0..149`
* 母集団: `Balanced45 + rot3固定30`
* 母集団候補数: `75`
* rot3候補数: `30`
* 既存候補との重複: `0`
* 圧縮後候補数: 各N帯`45`
* B topK: `6`
* C探索: 各候補`30,000`反復
* 近傍比率: swap / insert / segment relocate = `4 : 4 : 2`
* segment relocate長: `2..=4`
* macro_reselect: 無効
* C上位6 true DP: 有効

### N帯別候補内訳

| N帯              | rot3 | existing | total |
| --------------- | ---: | -------: | ----: |
| Small `10..12`  | `21` |     `24` |  `45` |
| Medium `13..16` | `27` |     `18` |  `45` |
| Large `17..20`  | `26` |     `19` |  `45` |

### 全体結果

| 系列          |    daily | baseline差 | expanded75差 |   改善 / 同値 / 悪化 |
| ----------- | -------: | --------: | ----------: | -------------: |
| baseline    | `32,133` |       `0` |    `+2,039` |              - |
| expanded75  | `30,094` |  `-2,039` |         `0` | `107 / 43 / 0` |
| Frequency45 | `30,110` |  `-2,023` |       `+16` | `109 / 32 / 9` |
| Gain45      | `30,091` |  `-2,042` |        `-3` | `107 / 43 / 0` |
| Balanced45  | `30,087` |  `-2,046` |        `-7` | `107 / 43 / 0` |
| union       | `30,076` |  `-2,057` |       `-18` | `109 / 41 / 0` |

* Balanced45 50ケース換算: `10,029.00`
* Balanced45 mean: `200.58`
* Balanced45最大gain: `59`
* Balanced45 expanded75改善維持率: 約`100.3%`

### 系列間比較

#### expanded75との差

* Frequency45:

  * Frequency改善: `9`
  * 同値: `132`
  * Frequency悪化: `9`
  * 合計差: `+16`
* Gain45:

  * Gain改善: `3`
  * 同値: `146`
  * Gain悪化: `1`
  * 合計差: `-3`
* Balanced45:

  * Balanced改善: `4`
  * 同値: `145`
  * Balanced悪化: `1`
  * 合計差: `-7`

#### Balanced45との比較

* Balanced45はFrequency45より`23`良い。
* Balanced45はGain45より`4`良い。
* Balanced45はexpanded75より`7`良い。

### train / validation

| 系列          |    train | train gain | validation | validation gain |
| ----------- | -------: | ---------: | ---------: | --------------: |
| expanded75  | `19,843` |    `1,328` |   `10,251` |           `711` |
| Frequency45 | `19,850` |    `1,321` |   `10,260` |           `702` |
| Gain45      | `19,840` |    `1,331` |   `10,251` |           `711` |
| Balanced45  | `19,836` |    `1,335` |   `10,251` |           `711` |
| union       | `19,827` |    `1,344` |   `10,249` |           `713` |

### N帯別

| N帯              | seed数 | baseline | expanded75 | Balanced45 |  gain | expanded75差 |  改善 / 同値 / 悪化 | C best rot3 |
| --------------- | ----: | -------: | ---------: | ---------: | ----: | ----------: | ------------: | ----------: |
| Small `10..12`  |    41 |  `6,073` |    `5,753` |    `5,746` | `327` |        `-7` | `22 / 19 / 0` |          23 |
| Medium `13..16` |    73 | `14,744` |   `13,869` |   `13,873` | `871` |        `+4` | `52 / 21 / 0` |          53 |
| Large `17..20`  |    36 | `11,316` |   `10,472` |   `10,468` | `848` |        `-4` |  `33 / 3 / 0` |          33 |

### M帯別

| M帯              | seed数 | baseline | expanded75 | Balanced45 |    gain | expanded75差 |  改善 / 同値 / 悪化 | C best rot3 |
| --------------- | ----: | -------: | ---------: | ---------: | ------: | ----------: | ------------: | ----------: |
| low `5..11`     |    56 |  `6,743` |    `6,410` |    `6,407` |   `336` |        `-3` | `32 / 24 / 0` |          34 |
| medium `12..19` |    44 |  `8,596` |    `8,077` |    `8,075` |   `521` |        `-2` | `31 / 13 / 0` |          31 |
| high `20..40`   |    50 | `16,794` |   `15,607` |   `15,605` | `1,189` |        `-2` |  `44 / 6 / 0` |          44 |

### T帯別

| T帯                  | seed数 | baseline | expanded75 | Balanced45 |    gain | expanded75差 |  改善 / 同値 / 悪化 | C best rot3 |
| ------------------- | ----: | -------: | ---------: | ---------: | ------: | ----------: | ------------: | ----------: |
| low `282..1674`     |    50 |  `6,942` |    `6,584` |    `6,584` |   `358` |         `0` | `25 / 25 / 0` |          26 |
| medium `1704..3205` |    50 | `10,063` |    `9,490` |    `9,483` |   `580` |        `-7` | `39 / 11 / 0` |          40 |
| high `3234..21404`  |    50 | `15,128` |   `14,020` |   `14,020` | `1,108` |         `0` |  `43 / 7 / 0` |          43 |

### rot3候補の採用状況

#### Balanced45系列

* B top6にrot3が入ったseed: `130/150`
* B top6が全てrot3だったseed: `90/150`
* B top6内rot3数平均: `4.48/6`
* B bestがrot3だったseed: `107/150`
* C bestがrot3だったseed: `109/150`
* true DP selected: `88/150`
* true DP gain合計: `157`

#### Balanced45 B top6内rot3数分布

| rot3数 | seed数 |
| ----: | ----: |
|     0 |    20 |
|     1 |     6 |
|     2 |     3 |
|     3 |    11 |
|     4 |    13 |
|     5 |     7 |
|     6 |    90 |

### Balanced45 C best頻度上位

| 頻度 | macro              |
| -: | ------------------ |
|  8 | `FFFFLFFFFFFFFRFR` |
|  8 | `FFFFRFFFFFFFLFL`  |
|  8 | `FFFFLFFFFFFRFR`   |
|  7 | `FFFFFFLFFFFFRFR`  |
|  7 | `FFFFFFLFFFFRFR`   |
|  6 | `FFFFRFFFFFFFFLFL` |
|  6 | `FFFFRFFFFFFLFL`   |
|  5 | `FFFFFFFRFFFFFLFL` |
|  5 | `FFFFLFFFFFFFRFR`  |
|  5 | `FFFFFFLFFFFFFRFR` |

### 大改善seed

| seed |  N |  M |     T | baseline | Balanced45 | gain | C best             |
| ---: | -: | -: | ----: | -------: | ---------: | ---: | ------------------ |
|  136 | 18 | 25 |  4747 |      448 |        389 |   59 | `FFFFLFFFFFFFRFR`  |
|   82 | 17 | 29 | 10087 |      530 |        471 |   59 | `FFFFLFFFFFFFFRFR` |
|   92 | 11 | 19 |  1661 |      286 |        228 |   58 | `FFFFFFLFFFFFFRFR` |
|   63 | 18 | 33 |  7201 |      578 |        526 |   52 | `FFFFFFLFFFFFFRFR` |
|   14 | 17 | 25 |  4223 |      440 |        390 |   50 | `FFFFRFFFFFFFLFFL` |
|  138 | 19 | 22 |  3660 |      451 |        403 |   48 | `FFFFRFFFFFFFLFL`  |
|   71 | 20 | 29 | 15404 |      462 |        415 |   47 | `FFFFFFLFFFFFFRFR` |
|   32 | 16 | 31 |  5271 |      582 |        536 |   46 | `FFFFLFFFFFFFFRFR` |
|   34 | 16 | 28 |  6537 |      407 |        361 |   46 | `FFFFFRFFFFFFFLFL` |
|  135 | 19 | 25 |  2760 |      390 |        346 |   44 | `FFFFRFFFFFFFFLFL` |

### safety

* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `20`
* mismatch / fallback / parent failure / unreachable: `0 / 0 / 0 / 0`
* completed failure / safe failure: `0 / 0`

### 時間

* simulator平均 / 最大: `3.0483s / 8.7163s`
* 内部total平均 / 最大: `2,187,649us / 7,712,609us`
* rot3 compress45全体平均 / 最大: `1,185,983us / 3,751,660us`
* expanded75平均 / 最大: `682,243us / 2,842,203us`
* Frequency45平均 / 最大: `175,753us / 498,657us`
* Gain45平均 / 最大: `167,295us / 432,788us`
* Balanced45平均 / 最大: `160,498us / 454,894us`
* 追加Dijkstra run合計: `223,729`
* cache hit / miss add合計: `9,258,559 / 223,729`
* transition build / reuse add合計: `761 / 2,789`

### 考察

* N帯別45候補への圧縮により、expanded75の改善を100%以上維持できた。
* Balanced45はdaily `30,087`で、expanded75より7良く、3系列中最良だった。
* Frequency45は改善seed数は多いが9seedで悪化し、合計ではBalanced45より23悪かった。
* Gain45は悪化seed0で安定したが、Balanced45より4悪かった。
* trainで1,335、validationで711改善し、両方で大幅改善した。
* Small / Medium / Large、M low / medium / high、T low / medium / highの全帯で大幅改善した。
* 特にHigh M、High T、Large Nで改善が大きく、順位改善に必要な高scoreケースへの効果が強い。
* B top6が全てrot3になるseedが90あり、rot3候補が既存候補を大きく置き換える構造になった。
* 候補数45へ戻したことで、75候補版より提出可能化の見込みが大きく上がった。
* 分析モードではexpanded75と3系列を同時実行しているため重い。通常採用時はBalanced45単独の時間を別途確認する必要がある。

### 判断

* N帯別rot3 Balanced45候補を正式採用候補とする。
* 次TODOで通常モードの候補集合をN帯別rot3 Balanced45へ置換し、daily score・実行時間・safetyを確認する。
* 期待local dailyは`30,087`付近。
* 候補数は45に戻るが、rot3候補が長いため、提出前に実行時間を必ず確認する。
* 通常単独版でscore・safety・時間が問題なければ、大幅更新の提出候補とする。

## 2026-06-XX TODO: rot3 SA頻出候補を固定候補化してC探索評価する

### 変更内容

* `AHC066_ROT3_FIXED_C_ANALYSIS=1`の専用分析モードを追加。
* rot3 SA分析で得た頻出候補30件を固定候補化。
* 既存N帯別Balanced45にrot3固定30候補を追加し、合計75候補でB上位6を再選抜。
* rot3 expanded系列に対して、通常と同じ`macro_greedy` + `macro_greedy_search 30,000` + C上位6 true DPを適用。
* baseline / rot3 expanded / unionのscore、rot3候補のB top6侵入、C best採用、正当性、追加時間をresult JSONへ追加。
* 通常モードではrot3固定候補を使用せず、通常最終候補選択・stdout・RNG系列を維持。
* `simulator.py`は変更なし。

### 実行条件

* baseline: `32,133`
* daily seed: `0..149`
* 候補集合:

  * baseline: N帯別Balanced45
  * expanded: N帯別Balanced45 + rot3固定30候補
* expanded候補数: `75`
* B topK: `6`
* C探索: 各候補`30,000`反復
* 近傍比率: swap / insert / segment relocate = `4 : 4 : 2`
* segment relocate長: `2..=4`
* macro_reselect: 無効
* C上位6 true DP: 有効
* Solver内部seed: 既存値を維持

### 固定化したrot3候補

* rot3固定候補数: `30`
* Balanced45との重複: `0`
* expanded総候補数: `75`

### 全体結果

| 系列            |    daily | baseline差 |
| ------------- | -------: | --------: |
| baseline      | `32,133` |       `0` |
| rot3 expanded | `30,094` |  `-2,039` |
| union         | `30,094` |  `-2,039` |

* 50ケース換算: `10,031.33`
* 改善 / 同値 / 悪化seed: `107 / 43 / 0`
* 最大gain: `59`
* expanded単独悪化seed: `0`

### train / validation

| 区分                    | baseline | expanded |    gain |  改善 / 同値 / 悪化 |
| --------------------- | -------: | -------: | ------: | ------------: |
| train `0..99`         | `21,171` | `19,843` | `1,328` | `71 / 29 / 0` |
| validation `100..149` | `10,962` | `10,251` |   `711` | `36 / 14 / 0` |

### rot3候補の採用状況

* B top6にrot3が1つ以上入ったseed: `125/150`
* B top6が全てrot3だったseed: `83/150`
* B top6 bestがrot3だったseed: `105/150`
* C bestがrot3だったseed: `109/150`
* expanded selected seed数: `107/150`
* true DP selected seed数: `86/150`

#### B top6内rot3数分布

| rot3数 | seed数 |
| ----: | ----: |
|     0 |    25 |
|     1 |     9 |
|     2 |     6 |
|     3 |     6 |
|     4 |     9 |
|     5 |    12 |
|     6 |    83 |

### seed0000

* N / M / T: `15 / 29 / 1674`
* baseline: `296`
* expanded: `288`
* gain: `8`
* B top6 rot3数: `6/6`
* B top6:

  * `FFFRFFFFFFFLFL`
  * `FFFFRFFFFFFFRR`
  * `RFFFFFFFLFFFFL`
  * `FRFFFFFFFLFFFL`
  * `FFRFFFFFFFLFFL`
  * `FFFFRFFFFFFFLL`
* C best: `FFFFRFFFFFFFRR`
* C best B rank: `2`
* true DP gain: `0`

### seed0130

* N / M / T: `20 / 40 / 4026`
* baseline: `623`
* expanded: `587`
* gain: `36`
* B top6 rot3数: `6/6`
* B top6:

  * `FFFFRFFFFFFFLFL`
  * `FFFFRFFFFFFLFL`
  * `FFFFRFFFFFFFFLFL`
  * `FFFFFFLFFFFFRFR`
  * `FFFFFFFRFFFFLFL`
  * `FFFFFRFFFFFLFL`
* C best: `FFFFRFFFFFFFLFL`
* C best B rank: `1`
* true DP gain: `2`

### N帯別

| N帯              | seed数 | baseline | expanded |  gain |  改善 / 同値 / 悪化 | C best rot3 |
| --------------- | ----: | -------: | -------: | ----: | ------------: | ----------: |
| Small `10..12`  |    41 |  `6,073` |  `5,753` | `320` | `22 / 19 / 0` |          23 |
| Medium `13..16` |    73 | `14,744` | `13,869` | `875` | `52 / 21 / 0` |          53 |
| Large `17..20`  |    36 | `11,316` | `10,472` | `844` |  `33 / 3 / 0` |          33 |

### M帯別

| M帯              | seed数 | baseline | expanded |    gain |  改善 / 同値 / 悪化 | C best rot3 |
| --------------- | ----: | -------: | -------: | ------: | ------------: | ----------: |
| low `5..11`     |    56 |  `6,743` |  `6,410` |   `333` | `32 / 24 / 0` |          34 |
| medium `12..19` |    44 |  `8,596` |  `8,077` |   `519` | `31 / 13 / 0` |          31 |
| high `20..40`   |    50 | `16,794` | `15,607` | `1,187` |  `44 / 6 / 0` |          44 |

### T帯別

| T帯     | seed数 | baseline | expanded |    gain |  改善 / 同値 / 悪化 | C best rot3 |
| ------ | ----: | -------: | -------: | ------: | ------------: | ----------: |
| low    |    50 |  `6,942` |  `6,584` |   `358` | `25 / 25 / 0` |          26 |
| medium |    50 | `10,063` |  `9,490` |   `573` | `39 / 11 / 0` |          40 |
| high   |    50 | `15,128` | `14,020` | `1,108` |  `43 / 7 / 0` |          43 |

### 大改善seed

| seed |  N |  M |     T | baseline | expanded | gain | C best             |
| ---: | -: | -: | ----: | -------: | -------: | ---: | ------------------ |
|  136 | 18 | 25 |  4747 |      448 |      389 |   59 | `FFFFLFFFFFFFRFR`  |
|   82 | 17 | 29 | 10087 |      530 |      471 |   59 | `FFFFLFFFFFFFFRFR` |
|   92 | 11 | 19 |  1661 |      286 |      228 |   58 | `FFFFFLFFFFFFRFR`  |
|   63 | 18 | 33 |  7201 |      578 |      526 |   52 | `FFFFFFLFFFFFFRFR` |
|   14 | 17 | 25 |  4223 |      440 |      390 |   50 | `FFFFRFFFFFFFLFFL` |
|  138 | 19 | 22 |  3660 |      451 |      403 |   48 | `FFFFRFFFFFFFLFL`  |
|   71 | 20 | 29 | 15404 |      462 |      415 |   47 | `FFFFFFLFFFFFFRFR` |
|   32 | 16 | 31 |  5271 |      582 |      536 |   46 | `FFFFLFFFFFFFFRFR` |
|   34 | 16 | 28 |  6537 |      407 |      361 |   46 | `FFFFFRFFFFFFFLFL` |
|  135 | 19 | 25 |  2760 |      390 |      346 |   44 | `FFFFRFFFFFFFFLFL` |

### B top6頻度上位

| 頻度 | macro              |
| -: | ------------------ |
| 34 | `FFFFFFLFFFFFRFR`  |
| 32 | `FFFFLFFFFFFFFRFR` |
| 31 | `FFFRFFFFFFFLFL`   |
| 31 | `FFFFLFFFFFFFRFR`  |
| 30 | `FFFFRFFFFFFFLFL`  |
| 29 | `FFFFFFFRFFFFFLFL` |
| 29 | `FFFFFFLFFFFRFR`   |
| 27 | `FFFFRFFFFFFFFLFL` |
| 27 | `FFFFLFFFFFFRFR`   |
| 27 | `FFFFFFLFFFFFFRFR` |

### C best頻度上位

| 頻度 | macro              |
| -: | ------------------ |
|  9 | `FFFFLFFFFFFRFR`   |
|  8 | `FFFFFFLFFFFFRFR`  |
|  7 | `FFFFRFFFFFFFFLFL` |
|  7 | `FFFFLFFFFFFFFRFR` |
|  7 | `FFFFFFLFFFFRFR`   |
|  7 | `FFFFRFFFFFFFLFL`  |
|  5 | `FFFFLFFFFFFFRFR`  |
|  5 | `FFFFFFFRFFFFFLFL` |
|  5 | `FFFFRFFFFFFLFL`   |
|  5 | `FFFFFFLFFFFFFRFR` |

### safety

* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `20`
* mismatch / fallback / parent failure / unreachable: `0 / 0 / 0 / 0`
* completed failure / safe failure: `0 / 0`

### 時間

* simulator平均 / 最大: `2.2485s / 6.5760s`
* 内部total平均 / 最大: `1,516,416us / 5,721,460us`
* rot3 fixed total平均 / 最大: `605,516us / 2,391,292us`
* B評価追加平均 / 最大: `310,347us / 1,392,266us`
* C build追加平均 / 最大: `40,014us / 236,626us`
* C search追加平均 / 最大: `251,592us / 836,683us`
* true DP追加平均 / 最大: `3,486us / 13,885us`
* Dijkstra追加run平均 / 最大: `1,407.75 / 3,672`
* cache hit / miss add合計: `2,957,061 / 211,162`
* transition build / reuse add合計: `621 / 267`

### 考察

* rot3固定30候補をBalanced45へ追加した75候補版は、baselineを2,039改善した。
* 改善seedは107、悪化seedは0であり、rot3 expanded単独でも全seedで悪化しなかった。
* trainで1,328、validationで711改善し、両方で大幅改善した。
* B評価段階だけでなく、C探索後もrot3候補が109/150seedでbestとなり、最終改善に強く残った。
* 特にHigh M、High T、Large Nで改善が大きく、現在必要な高scoreケース改善に合っている。
* B top6が全てrot3になるseedが83あり、既存Balanced45の候補空間を大きく置き換える必要がある。
* C bestは分散しており、単一rot3候補ではなく複数候補をN帯別に保持する必要がある。
* 実行時間は重く、75候補版のまま提出するのは危険である。
* 前回の回転2個候補追加と同様に、候補数を45へ圧縮して改善を維持できるかが次の重要課題である。

### 判断

* rot3固定候補は本命として継続する。
* 75候補版の改善上限は非常に大きく、N帯別45候補へ圧縮する価値が高い。
* 次TODOは、現行Balanced45 + rot3固定30の75候補を母集団に、N帯別45候補を再選定する。
* Frequency / Gain / Balancedの3系列を作り、expanded75との差と実行時間を比較する。
* 45候補へ圧縮後にscoreを十分維持できれば、通常候補化・高速化・提出を検討する。

## 2026-06-XX TODO: 回転3個マクロをSA / ランダム局所探索でオフライン探索する

### 変更内容

* `AHC066_ROT3_MACRO_SA_ANALYSIS=1`の専用分析モードを追加。
* 回転3個マクロ`F^a X F^b Y F^c Z F^d`を、全探索ではなく複数restart + SA近傍 + unique archive方式で探索。
* 評価は通常A探索後順序に対する既存Balanced 45と同じ固定マクロB評価相当で実施し、C探索は未実施。
* seed0000で強かった候補6件を初期候補に含め、周辺探索とランダム初期候補を併用。
* 通常モードではSA分析を実行せず、通常最終候補選択・stdout・RNG系列を維持。
* `simulator.py`は変更なし。

### 実行条件

* baseline: `32,133`
* 評価対象順序: 通常A探索後順序
* 候補集合: 回転3個構造候補
* 既存比較対象: N帯別Balanced 45
* C探索: 未実施
* Solver内部seed: 既存値を維持

### 探索設定

* restart: `16`
* iteration per restart: `100`
* 最大unique評価候補数: `1500`
* archive上限: `200`
* SA温度: `10.0 -> 0.5`
* 初期候補:

  * ランダム生成
  * seed0000全探索top6周辺
* 近傍:

  * F-run `+1 / -1`
  * Fをrun間で1つ移動
  * rotation `R <-> L`
  * runをランダム値へ変更
  * rotation patternをランダム変更

### seed0000での全探索比較

* Balanced45 best: `328`
* rot3 full best: `319`
* rot3 SA best: `319`
* full bestとの差: `0`
* full top1 macro: `FFFFRFFFFFFFRR`
* SA top1 macro: `FFFFRFFFFFFFLL`
* candidate evaluated: `781`
* full candidate count: `17,784`
* 評価候補削減率: 約`95.6%`
* archive size: `200`
* full実行時間: 約`148.9s`
* SA実行時間: `13,888,918us`
* 時間削減率: 約`90.7%`
* Dijkstra追加run: `45,212`
* cache hit / miss add: `86 / 45,212`

### 高M seedでの結果

* 対象seed: `0130`
* N / M / T: `20 / 40 / 4026`
* 現score: `623`
* Balanced45 best: `666`
* rot3 SA best: `641`
* gain vs Balanced45 best: `25`
* existing top6へ入ったか: `true`
* best rank against existing: `1`
* candidate evaluated: `779`
* archive size: `200`
* 実行時間: `27,491,883us`
* Dijkstra追加run: `62,257`
* cache hit / miss add: `63 / 62,257`

### 全体結果

* daily score: `32,133`
* 分析モードによる通常score変化: なし
* rot3 bestがBalanced45 bestを更新: `135/150`
* rot3 bestがBalanced45 bestと同値: `3/150`
* rot3 bestがBalanced45 bestより悪化: `12/150`
* rot3 bestが既存top6入り: `150/150`
* rot3 top6 count: 全seedで`6`
* B評価gain合計: `2,485`
* B評価gain平均: `16.57`
* B評価gain最大: `69`
* candidate evaluated平均 / 最大: `900.87 / 1,107`
* archive size: 全seedで`200`

### top6頻出候補

| top6頻度 | top1回数 | macro              | pattern |
| -----: | -----: | ------------------ | ------- |
|     13 |      3 | `FFFFRFFFFFFFFLFL` | `RLL`   |
|     10 |      1 | `FFFRFFFFFFFLFL`   | `RLL`   |
|      9 |      2 | `FFFFRFFFFFFFLFL`  | `RLL`   |
|      9 |      0 | `FFFFLFFFFFFFRFR`  | `LRR`   |
|      8 |      2 | `FFFFLFFFFFFFFRFR` | `LRR`   |
|      7 |      4 | `FFFFFLFFFFFFRFR`  | `LRR`   |
|      7 |      1 | `FFFFFFLFFFFFRFR`  | `LRR`   |
|      7 |      1 | `FFFFFRFFFFFLFL`   | `RLL`   |
|      7 |      0 | `FFFFFRFFFFFFFLFL` | `RLL`   |
|      6 |      1 | `FFFFFFRFFFFFLFFL` | `RLL`   |
|      6 |      1 | `FFFFFFRFFFFFLFL`  | `RLL`   |
|      6 |      1 | `FFFFRFFFFFFLFL`   | `RLL`   |
|      6 |      1 | `FFFFFFLFFFFFFRFR` | `LRR`   |
|      6 |      1 | `FFFFFFFRFFFFFLFL` | `RLL`   |
|      6 |      0 | `FFFFFFFRFFFFLFL`  | `RLL`   |

### rotation pattern傾向

#### best pattern分布

| pattern | count |
| ------- | ----: |
| `RLL`   |    52 |
| `LRR`   |    50 |
| `LLL`   |    24 |
| `RRR`   |    12 |
| `RLR`   |     6 |
| `LLR`   |     3 |
| `LRL`   |     2 |
| `RRL`   |     1 |

#### top6 pattern分布

| pattern | count |
| ------- | ----: |
| `RLL`   |   333 |
| `LRR`   |   299 |
| `LLL`   |    91 |
| `RRR`   |    70 |
| `RLR`   |    57 |
| `LRL`   |    25 |
| `LLR`   |    13 |
| `RRL`   |    12 |

### F-run傾向

best macroの平均:

* total length平均: `13.10`
* F total平均: `10.10`
* prefix F平均: `3.43`
* middle F1平均: `4.87`
* middle F2平均: `1.64`
* suffix F平均: `0.16`

suffix F分布:

* suffix F = `0`: `130/150`
* suffix F = `1`: `16/150`
* suffix F = `2`: `4/150`

強い回転3個候補は、末尾F-runをほぼ持たず、最後が回転で終わる構造が多い。

### N帯別傾向

| N帯              | seed数 | B評価gain | 更新seed | 同値 | 悪化 |
| --------------- | ----: | ------: | -----: | -: | -: |
| Small `10..12`  |    41 |   `453` |     35 |  1 |  5 |
| Medium `13..16` |    73 | `1,142` |     66 |  2 |  5 |
| Large `17..20`  |    36 |   `890` |     34 |  0 |  2 |

### M帯別傾向

| M帯              | seed数 | B評価gain | 更新seed | 同値 | 悪化 |
| --------------- | ----: | ------: | -----: | -: | -: |
| low `5..11`     |    56 |   `479` |     46 |  1 |  9 |
| medium `12..19` |    44 |   `682` |     40 |  2 |  2 |
| high `20..40`   |    50 | `1,324` |     49 |  0 |  1 |

### T帯別傾向

| T帯     | seed数 | B評価gain | 更新seed | 同値 | 悪化 |
| ------ | ----: | ------: | -----: | -: | -: |
| low    |    50 |   `488` |     40 |  2 |  8 |
| medium |    50 |   `788` |     46 |  1 |  3 |
| high   |    50 | `1,209` |     49 |  0 |  1 |

### 追加時間

* rot3 SA total平均 / 最大: `8,851,874us / 28,237,619us`
* rot3 SA eval平均 / 最大: `8,779,621us / 28,168,574us`
* Dijkstra追加run平均 / 最大: `27,926 / 62,257`
* cache hit add平均 / 最大: `92.77 / 442`
* cache miss add平均 / 最大: `27,926 / 62,257`
* simulator時間平均 / 最大: `10.9350s / 34.1220s`
* time_total_us平均 / 最大: `9,840,020us / 32,269,208us`

### safety

* 分析モード無効daily baseline完全一致: 確認
* 通常stdoutへの副作用: なし
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `20`

### 考察

* seed0000では、SA探索が全探索bestと同scoreの`319`に到達した。
* 評価候補数は全探索17,784に対して781で、約95.6%削減できた。
* 実行時間も約148.9秒から約13.9秒へ短縮し、回転3個候補探索の実用性が大きく改善した。
* 150seed全体では、rot3 bestが135seedでBalanced45 bestを更新し、全seedで既存top6へ入った。
* B評価gain合計は2,485であり、C探索前の候補発見段階としては非常に強い。
* gainはLarge N、高M、高Tで大きく、現在必要な高scoreケース改善と方向が合っている。
* patternは`RLL`と`LRR`が中心で、単純な同方向3回転より、曲がった後に戻すような構造が有力だった。
* suffix Fはほぼ0で、強い候補は末尾F-runを持たず最後が回転で終わる構造が多かった。
* top1候補は分散しているため、単一万能候補ではなく、N帯別または頻度・gain併用で候補集合を作る必要がある。
* 現時点ではC探索を行っていないため、B評価gainが最終score改善にどの程度残るかは未確認である。

### 判断

* 回転3個SA探索は継続する。
* 次TODOで、rot3 SA頻出候補を固定候補化し、Balanced45に追加してB→C→top6 true DPまで評価する。
* 初回は通常採用せず、専用分析モードで`Balanced45 + rot3候補`の上限を測る。
* top1が分散しているため、固定20候補だけではなく、N帯別に20〜30候補程度、または全体頻出30〜40候補を試す。
* 回転3個全探索は重すぎるため継続せず、SA archiveを候補発見器として利用する。

## 2026-06-XX TODO: B/C交互最適化を時間無視で行う

### 変更内容

* `AHC066_BC_ALTERNATING_ANALYSIS=1`の専用分析モードを追加。
* Round 0のC探索後best順序に対して、通常と同じN帯別Balanced 45候補を再評価し、Round 1のB上位6を作成。
* Round 1 B上位6それぞれに、通常と同じ`macro_greedy` + `macro_greedy_search 30,000` + C上位6 true DPを適用。
* Round 1系列は通常stdoutへ採用せず、現行baseline / round1 / unionのscore差分、macro変更、top6 overlap、正当性、追加時間をresult JSONへ追加。
* 通常モードでは交互最適化を実行せず、通常最終候補選択・stdout・RNG系列を維持。
* `simulator.py`は変更なし。

### 実行条件

* baseline: `32,133`
* daily seed: `0..149`
* Solver内部seed: 既存値を維持
* 候補集合: N帯別Balanced 45のみ
* Round数: `1`
* C探索: 各候補`30,000`反復
* 近傍比率: swap / insert / segment relocate = `4 : 4 : 2`
* segment relocate長: `2..=4`
* macro_reselect: 無効

### 全体結果

* release build: 成功
* quick: 成功
* 分析モード無効daily: `32,133`
* baseline完全一致: 確認
* bc_alt baseline daily: `32,133`
* bc_alt round1 daily: `32,128`
* bc_alt union daily: `32,126`
* union gain: `7`
* round1単独差: `-5`
* round1 改善 / 同値 / 悪化seed: `5 / 143 / 2`
* union 改善 / 同値 / 悪化seed: `5 / 145 / 0`
* selected seed数: `5`
* 最大gain: `2`
* mean: `214.22`
* median: `189.0`
* min / max: `58 / 623`
* 50ケース換算: `10,711.00`

### train / validation

* train `0..99` baseline: `21,171`
* train round1: `21,170`
* train union: `21,168`
* train gain: `3`
* train round1 改善 / 同値 / 悪化seed: `2 / 96 / 2`
* train union 改善 / 同値 / 悪化seed: `2 / 98 / 0`
* validation `100..149` baseline: `10,962`
* validation round1: `10,958`
* validation union: `10,958`
* validation gain: `4`
* validation round1 改善 / 同値 / 悪化seed: `3 / 47 / 0`
* validation union 改善 / 同値 / 悪化seed: `3 / 47 / 0`

### macro changed / top6 overlap

* macro changed seed数: `16`
* selected seed数: `5`
* macro changedだが未selected seed数: `11`
* top6 overlap平均: `4.13 / 6`
* top6 new平均: `1.87 / 6`
* top6 overlap分布:

  * 1: `1`
  * 2: `12`
  * 3: `33`
  * 4: `40`
  * 5: `48`
  * 6: `16`
* top6 new分布:

  * 0: `16`
  * 1: `48`
  * 2: `40`
  * 3: `33`
  * 4: `12`
  * 5: `1`

### B rank分布

* round0 best B rank:

  * 1: `85`
  * 2: `36`
  * 3: `14`
  * 4: `5`
  * 5: `7`
  * 6: `3`
* round1 best B rank:

  * 1: `133`
  * 2: `7`
  * 3: `3`
  * 4: `4`
  * 6: `3`

### selected seed

| seed | gain | round0 B rank | round1 B rank | top6 overlap | top6 new |
| ---: | ---: | ------------: | ------------: | -----------: | -------: |
|   13 |    1 |             1 |             4 |            4 |        2 |
|   34 |    2 |             2 |             6 |            2 |        4 |
|  109 |    2 |             4 |             2 |            3 |        3 |
|  115 |    1 |             2 |             3 |            3 |        3 |
|  128 |    1 |             2 |             3 |            3 |        3 |

### Round1単独悪化seed

| seed |  N |  M |    T | baseline | round1 | union |
| ---: | -: | -: | ---: | -------: | -----: | ----: |
|   16 | 16 | 26 | 3679 |      293 |    294 |   293 |
|   59 | 13 | 23 | 6767 |      258 |    259 |   258 |

### 帯別gain

#### N帯別

* Small `N=10..12`

  * seed数: `41`
  * gain: `2`
  * 改善seed: `2`
* Medium `N=13..16`

  * seed数: `73`
  * gain: `5`
  * 改善seed: `3`
* Large `N=17..20`

  * seed数: `36`
  * gain: `0`
  * 改善seed: `0`

#### M帯別

* low `M=5..11`

  * seed数: `56`
  * gain: `3`
  * 改善seed: `2`
* medium `M=12..19`

  * seed数: `44`
  * gain: `1`
  * 改善seed: `1`
* high `M=20..40`

  * seed数: `50`
  * gain: `3`
  * 改善seed: `2`

#### T帯別

* low `T=282..1674`

  * gain: `3`
  * 改善seed: `2`
* medium `T=1704..3205`

  * gain: `2`
  * 改善seed: `2`
* high `T=3234..21404`

  * gain: `2`
  * 改善seed: `1`

#### slack帯別

* low `20..966`

  * gain: `3`
  * 改善seed: `2`
* medium `989..2206`

  * gain: `1`
  * 改善seed: `1`
* high `2383..19369`

  * gain: `3`
  * 改善seed: `2`

### 追加時間

* bc_alt total平均 / 最大: `257,013us / 1,382,743us`
* B再評価平均 / 最大: `80,918us / 430,132us`
* C build平均 / 最大: `11,192us / 100,988us`
* C search平均 / 最大: `161,225us / 900,122us`
* true DP平均 / 最大: `3,546us / 29,047us`
* Dijkstra追加run: `70,446`
* cache hit / miss add: `2,407,284 / 70,446`
* transition build / reuse add: `280 / 618`
* 内部total平均 / 最大: `1,089,988us / 4,638,065us`
* simulator平均 / 最大: `1.9345s / 5.6525s`

### safety

* mismatch / fallback / parent failure / unreachable: `0 / 0 / 0 / 0`
* completed failure / safe failure: `0 / 0`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `20`
* Round1 C候補数 / built / safe: `898 / 898 / 898`

### 考察

* C best順序でB候補を再評価すると、top6は平均1.87件入れ替わった。
* macro changedは16seedで発生し、B/C交互最適化の機構自体は機能している。
* しかし、unionでscore改善に残ったのは5seed、合計gainは7だけだった。
* Round1単独では2seed悪化したため、通常採用する場合でもbaselineとのunion比較が必須である。
* Round1 bestはB順位1位が133/150seedとなり、再評価後B順位とC結果の整合性は上がったが、最終score改善にはほとんどつながらなかった。
* Large Nではgain 0であり、現在必要な大規模改善には寄与していない。
* 追加時間は平均257msで、gain 7に対する費用対効果は悪い。
* 以前のmacro_reselectが弱かった理由は、再探索しなかったことだけではない。再選択後に再C探索しても改善上限は小さかった。
* 現在のB上位6とC探索は、同一候補集合内ではかなり収束しており、次は候補集合そのものを広げる方が有望と考えられる。

### 判断

* B/C交互最適化1ラウンドは通常採用しない。
* union gainが7で判断基準の10未満であり、追加時間も平均257msと重い。
* 2ラウンド目の実装は優先しない。
* このTODOは分析完了として終了する。
* 次は、回転2個候補で大幅改善した流れを継続し、回転3個マクロのオフライン探索を優先する。

## 2026-06-XX TODO: C上位6真DP候補を通常最終比較へ追加する

### 変更内容

* C探索後のB上位6候補すべてへ真の向き4状態DPを通常モードでも適用。
* safeなtop6真DP bestを、既存通常候補群を維持したまま最終比較へ追加し、厳密改善時のみ採用。
* `AHC066_TRUE_DP_TOP6_ANALYSIS=1`の既存分析項目を維持し、通常処理と分析処理で同じtop6真DP結果を共有して二重計算を回避。
* Dijkstra cache・transition matrix再利用、既存C best 1件真DP、RNG系列、候補順、tie-breakを維持。
* `simulator.py`は変更なし。

### 実行条件

* baseline: `32,150`
* daily seed: `0..149`
* Solver内部seed: 既存値を維持
* C探索: 各候補`30,000`反復
* 近傍比率: swap / insert / segment relocate = `4 : 4 : 2`

### 確認結果

* release build: 成功
* quick: 成功
* daily: `32,133`
* baseline差: `-17`
* 50ケース換算: `10,711.00`
* mean: `214.22`
* median: `189.0`
* min / max: `58 / 623`
* train `0..99`: `21,171`
* validation `100..149`: `10,962`
* train gain: `12`
* validation gain: `5`
* 改善 / 同値 / 悪化seed: `12 / 138 / 0`
* top6 true DP selected seed数: `12`
* top6 true DP macro changed seed数: `15`
* top6 true DP macro changedかつselected seed数: `12`
* 最大gain: `4`
* mismatch / fallback / parent failure / unreachable: `0 / 0 / 0 / 0`
* output mismatch / expanded mismatch: `0 / 0`
* completed failure / safe failure: `0 / 0`
* true DP候補数 / 適用 / built / safe: `898 / 898 / 898 / 898`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `20`

### 時間

* 内部total平均: `815,640us`
* 内部total最大: `3,290,335us`
* top6 true DP追加時間平均 / 最大: `2,674us / 12,848us`
* top6 true DP transition時間平均 / 最大: `2,851us / 16,524us`
* top6 true DP DP時間平均 / 最大: `28us / 255us`
* top6 true DP reconstruction時間平均 / 最大: `241us / 4,233us`
* top6 true DP validation時間平均 / 最大: `103us / 2,387us`
* C total平均: `256,067us`
* B固定マクロ評価平均: `367,804us`
* fixed macro Dijkstra平均: `512,727us`
* transition matrix build平均: `121,741us`
* simulator平均 / 最大: `1.5858s / 4.0371s`

### cache統計

* Dijkstra追加run: `0`
* cache hit / miss: `1,000,261 / 0`
* transition build / reuse: `748 / 150`

### N帯別gain

* Small `N=10..12`

  * seed数: `41`
  * gain: `3`
  * 改善seed: `3`
* Medium `N=13..16`

  * seed数: `73`
  * gain: `13`
  * 改善seed: `8`
* Large `N=17..20`

  * seed数: `36`
  * gain: `1`
  * 改善seed: `1`

### M帯別gain

* low `M=5..11`

  * seed数: `56`
  * gain: `4`
  * 改善seed: `4`
* medium `M=12..19`

  * seed数: `44`
  * gain: `6`
  * 改善seed: `4`
* high `M=20..40`

  * seed数: `50`
  * gain: `7`
  * 改善seed: `4`

### T帯別gain

* low `T=282..1674`

  * gain: `7`
  * 改善seed: `7`
* medium `T=1704..3205`

  * gain: `5`
  * 改善seed: `2`
* high `T=3234..21404`

  * gain: `5`
  * 改善seed: `3`

### slack帯別gain

* low `20..966`

  * gain: `7`
  * 改善seed: `7`
* medium `989..2206`

  * gain: `8`
  * 改善seed: `3`
* high `2383..19369`

  * gain: `2`
  * 改善seed: `2`

### 考察

* 前回分析で見込んだtop6 true DP通常採用後score `32,133`を通常モードで再現した。
* baseline `32,150`からdailyを17改善した。
* trainで12、validationで5改善し、両方で改善方向が一致した。
* 改善seedは12、悪化seedは0で、最大gainは4だった。
* top6 true DP候補は既存通常候補への追加比較として採用しており、同値時は既存候補を維持するため、score悪化は構造的に起きにくい。
* 898候補すべてでbuilt・safe・predicted/actual一致を確認した。
* mismatch、fallback、parent failure、unreachable、completed failure、safe failureはすべて0だった。
* 既存Dijkstra cacheを完全に再利用でき、Dijkstra追加runとcache missは0だった。
* 追加時間は平均約2.7msで、提出時間への影響は小さい。
* macro changedは15seedで発生したが、最終的にscore改善としてselectedされたのは12seedだった。
* gainの大半はMedium Nで発生した。Large N向けの本命施策ではないが、全体補助として費用対効果が良い。

### 判断

* C上位6 true DP候補の通常採用版を正式採用する。
* score・安全性・実行時間の条件を満たしており、提出候補とする。
* 追加改善は小さいため、この周辺の深掘りは終了する。
* 次は予定どおり、より大きな改善上限を狙ってB/C交互最適化へ進む。

### 提出結果

* submit score: `11,403`
* submit time: `1,850 ms`
* rank: `293`
* relative score: `39,680,155,300`

### 前回提出との差

* submit score: `11,406 -> 11,403`
* 改善: `-3`
* submit time: `1,883ms -> 1,850ms`
* 短縮: `-33ms`
* rank: `274 -> 293`
* 順位変化: `-19`
* relative score: `39,617,163,523 -> 39,680,155,300`
* relative score改善: `+62,991,777`

### 現在位置

* 1位: `47,650,584,397`
* 20位: `45,397,134,162`
* 100位: `43,664,689,234`
* 200位: `42,023,245,245`
* 300位: `39,484,774,518`
* 現在: `39,680,155,300`
* 300位ラインとの差: `+195,380,782`
* 200位ラインとの差: `-2,343,089,945`

### 提出後判断

* C上位6 true DP候補は提出でも小幅改善を確認した。
* ローカルではdaily 17改善、暫定ではsubmit score 3改善となり、改善方向は一致した。
* 実行時間も33ms短縮し、2秒制限に対して150msの余裕を確保した。
* 相対スコアは約6,299万改善したが、周囲の順位表更新により順位は293位へ後退した。
* 300位ラインより約1.95億上に位置しており、300位以内は維持している。
* top6 true DP通常採用版を正式baselineとする。
* 次は小幅な真DP周辺の深掘りではなく、B/C交互最適化へ進む。

## 2026-06-XX TODO: C上位6すべてへ真の向き4状態DPを適用する

### 変更内容

* `AHC066_TRUE_DP_TOP6_ANALYSIS=1`の専用分析モードを追加。
* B上位6それぞれの`macro_greedy_search`後候補を保持し、全候補へ既存の真の向き4状態DP・parent復元・基本操作列復元・実シミュレーション検証を適用。
* safeな候補のみを真DP後scoreで決定的に再選択し、現行の近似best 1件真DP系列との差、逆転、正当性、追加時間、cache統計をresult JSONへ追加。
* 通常モードの最終候補選択・stdout・RNG系列は変更せず、分析系列は提出用出力に採用しない。
* `simulator.py`は変更せず、追加項目は`result.csv`列として保存する。

### 実行条件

* baseline: 分析モード無効
* analysis: `AHC066_TRUE_DP_TOP6_ANALYSIS=1`
* daily seed: `0..149`
* Solver内部seed: `0`

### 確認結果

* release build: 成功
* quick: 成功
* 分析モード無効daily: `32,150`
* baseline完全一致: 確認
* 現行通常score: `32,150`
* 現行C baseline系列: `32,151`
* top6 true DP単独系列: `32,134`
* 現行通常候補との安全な比較後score: `32,133`
* 実質gain: `17`
* train `0..99` gain: `12`
* validation `100..149` gain: `5`
* 改善 / 同値 / 悪化seed: `12 / 138 / 0`
* 逆転seed数: `12`
* selected seed数: `12`
* macro changed seed数: `12`
* 最大gain: `4`
* mismatch / fallback / parent failure / unreachable: `0 / 0 / 0 / 0`
* output mismatch / expanded mismatch: `0 / 0`
* completed failure / safe failure: `0 / 0`
* 真DP候補数 / 適用 / built / safe: `898 / 898 / 898 / 898`
* completed: `150/150`
* min slack: `20`

### 追加時間

* top6 true DP total平均: `2,965us`
* top6 true DP total最大: `35,009us`
* transition時間平均: `3,110us`
* DP時間平均: `27us`
* reconstruction時間平均: `241us`
* validation時間平均: `94us`
* 分析版内部total平均: `834,000us`
* simulator平均: `1.5748s`
* simulator最大: `3.8939s`

### cache統計

* Dijkstra追加run: `0`
* cache hit / miss: `1,000,261 / 0`
* transition build / reuse: `748 / 150`

### N帯別gain

* Small `N=10..12`:

  * seed数: `41`
  * gain: `3`
  * 改善seed: `3`
* Medium `N=13..16`:

  * seed数: `73`
  * gain: `13`
  * 改善seed: `8`
* Large `N=17..20`:

  * seed数: `36`
  * gain: `1`
  * 改善seed: `1`

### M帯別gain

* low `M=5..11`:

  * seed数: `56`
  * gain: `4`
  * 改善seed: `4`
* medium `M=12..19`:

  * seed数: `44`
  * gain: `6`
  * 改善seed: `4`
* high `M=20..40`:

  * seed数: `50`
  * gain: `7`
  * 改善seed: `4`

### T帯別gain

* low `T=282..1674`:

  * gain: `7`
  * 改善seed: `7`
* medium `T=1704..3205`:

  * gain: `5`
  * 改善seed: `2`
* high `T=3234..21404`:

  * gain: `5`
  * 改善seed: `3`

### slack帯別gain

* low `20..966`:

  * gain: `7`
  * 改善seed: `7`
* medium `989..2206`:

  * gain: `8`
  * 改善seed: `3`
* high `2383..19369`:

  * gain: `2`
  * 改善seed: `2`

### 考察

* Cの近似best以外が真DP後に逆転するseedは`12/150`存在した。
* 最大gainは4、合計gainは17であり、近似評価による選抜ミスは存在するが規模は限定的だった。
* Medium Nでgain 13と改善の大半を占め、Large Nでのgainは1だけだった。
* M帯では全帯で改善し、High Mのgainが7で最大だった。
* trainで12、validationで5改善し、両方で改善方向が一致した。
* 898候補すべてでbuilt・safe・predicted/actual一致を確認した。
* mismatch、fallback、parent failure、unreachable、completed failure、safe failureはすべて0だった。
* 既存Dijkstra cacheを完全に再利用し、追加Dijkstra runとcache missは0だった。
* 追加時間は平均約3msで、gainに対する費用対効果は良い。
* seed 48では現行の通常最終候補がC baseline系列より1良いため、top6真DP候補は現行最終候補を置換せず、追加候補として比較する必要がある。

### 判断

* gain 17のため、位置づけは補助施策とする。
* 正当性エラー0、平均追加時間約3msであるため、通常候補化する価値は高い。
* 次TODOでtop6真DP候補を通常最終比較へ追加し、daily `32,133`付近の再現と提出時間を確認する。
* top6真DP周辺の追加分析は終了し、その後はB/C交互最適化を優先する。

## 2026-06-XX TODO: Balanced 45通常版をスリム化・高速化する

### 変更内容

* 通常提出で使用しない過去分析モード・分析出力を削除。
* 通常A→B→C→真DP→最終選択の処理経路を明確化。
* 固定マクロDijkstraの状態展開時に作成していた一時Vecを削除。
* Dijkstra parentを`Option<(usize, char)>`から単一usizeエンコードへ圧縮。
* 分析用order cloneと分析用result JSON項目を削減。
* 候補集合、候補順、B上位6、C 30,000反復、RNG、tie-breakは変更なし。
* simulator.pyは変更なし。

### コード削減

* 変更前行数: `9,615`
* 変更後行数: `5,921`
* 削除行数: `3,694`
* 削除率: 約`38.4%`
* 削除struct: `0`
* 削除関数: `47`
* 削除環境変数: `10`
* 削除result JSON項目: 約`280`

### 通常実行確認

* release build: 成功
* quick: 成功
* daily: `32,150`
* 50ケース換算: `10,716.67`
* 変更前`32,150`との差: `0`
* score一致: `150/150`
* train: `21,183`
* validation: `10,967`
* `macro_candidate_set_version`: `n_band_balanced45_rot2_v1`
* `optimization_version`: `balanced45_rot2_lean_cache_v1`

### safety

* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `20`
* mismatch: `0`
* fallback: `0`
* parent failure: `0`
* unreachable: `0`
* cache fallback: `0`

### 時間比較

| 項目                   |           変更前 |         変更後 |            差 |     削減率 |
| -------------------- | ------------: | ----------: | -----------: | ------: |
| simulator平均          |     `2.0719s` |   `1.7007s` |   `-0.3712s` | `17.9%` |
| simulator最大          |     `5.8423s` |   `4.1732s` |   `-1.6691s` | `28.6%` |
| 内部total平均            | `1,158,744us` | `836,958us` | `-321,786us` | `27.8%` |
| B固定マクロ評価             |   `575,072us` | `380,498us` | `-194,574us` | `33.8%` |
| fixed macro Dijkstra |   `810,428us` | `527,501us` | `-282,927us` | `34.9%` |
| transition matrix    |   `193,873us` | `124,186us` |  `-69,687us` | `35.9%` |
| C build              |    `54,079us` |  `34,188us` |  `-19,891us` | `36.8%` |
| C search             |   `303,527us` | `230,637us` |  `-72,890us` | `24.0%` |
| path reconstruction  |             - |   `1,514us` |            - |       - |

### キャッシュ統計

1seed平均:

* Dijkstra run数: `2,032.55`
* cache hit: `13,313.14`
* cache miss: `2,032.55`
* path query: `15,345.69`
* reconstructed path: `6,003.21`
* transition matrix build数: `5.99`
* transition matrix reuse数: `0.66`
* cache fallback: `0`

### 考察

* daily、train、validationを完全維持したまま大幅高速化できた。
* 最大の短縮源は固定マクロDijkstraとtransition matrix構築。
* Dijkstra run数そのものより、一時Vec削除とparent圧縮による1回当たりコスト削減が大きい。
* 分析コード削除により通常経路が明確になり、不要clone・統計更新も削減された。
* 内部totalは約27.8%、simulator平均は約17.9%短縮した。
* 前回提出版のローカル内部時間よりも軽く、2秒以内に収まる可能性が高い。
* Balanced 45候補集合の大幅改善を維持しながら、提出可能時間へ戻せた。

### 判断

* 高速化版を採用する。
* Balanced 45候補集合を正式採用する。
* score・safety・実行時間の条件を満たしたため提出推奨。
* 提出後、実測時間を確認して次の大幅改善TODOへ進む。

### 提出結果

* submit score: `11,406`
* submit time: `1,883 ms`
* rank: `274`
* relative score: `39,617,163,523`

### 前回提出との差

* submit score: `11,856 -> 11,406`
* 改善: `-450`
* submit time: `1,966ms -> 1,883ms`
* 短縮: `-83ms`
* rank: `310 -> 274`
* 順位上昇: `36`
* relative score: `38,356,611,870 -> 39,617,163,523`
* relative score改善: `+1,260,551,653`

### 提出後判断

* N帯別Balanced 45候補は提出でも大幅改善を再現した。
* 回転2個候補の導入によりsubmit scoreを450更新した。
* スリム化・Dijkstra高速化により、候補強化前より提出時間も83ms短縮した。
* 実行時間は1,883msで、2秒制限に対して117msの余裕を確保した。
* Balanced 45＋lean cache版を正式baselineとして採用する。
* 次は小幅な候補調整ではなく、再び時間を無視した大幅改善方針の探索へ戻る。

## 2026-06-XX TODO: 通常候補集合をN帯別Balanced 45へ置換する

### 変更内容

* 通常モードのN帯別固定マクロ候補をBalanced 45候補へ置換。
* Smallは回転1個32・回転2個13候補を使用。
* Medium / Largeは回転1個27・回転2個18候補を使用。
* 候補数45、B上位6、C 30,000反復、近傍4:4:2、macro_reselect無効、真DP候補を維持。
* Frequency / Gain / expanded 65候補は通常モードへ使用しない。
* simulator.py、result JSON、分析モードは変更なし。
* 候補集合versionを`n_band_balanced45_rot2_v1`へ更新。

### 確認結果

* release build: 成功
* quick: 成功
* daily合計: `32,150`
* 50ケース換算: `10,716.67`
* mean: `214.33`
* median: `189.0`
* min / max: `58 / 623`
* 旧baseline `33,567`との差: `-1,417`
* 分析Balanced `32,135`との差: `+15`
* 改善 / 同値 / 悪化seed: `84 / 63 / 3`
* 最大改善 / 最大悪化: `87 / 5`
* train合計: `21,183`
* train gain: `1,036`
* validation合計: `10,967`
* validation gain: `381`
* `macro_candidate_set_version`: `n_band_balanced45_rot2_v1`

### 分析Balanced系列との比較

* 通常単独版が改善: `1/150`
* 同値: `137/150`
* 通常単独版が悪化: `12/150`
* 合計差: `+15`
* 最大差: `4`
* 分析系列をほぼ再現した。

### N帯別

#### N=10..12

* seed数: `41`
* score: `6,076`
* baseline: `6,255`
* gain: `179`
* 改善 / 同値 / 悪化: `19 / 21 / 1`

#### N=13..16

* seed数: `73`
* score: `14,757`
* baseline: `15,371`
* gain: `614`
* 改善 / 同値 / 悪化: `40 / 31 / 2`

#### N=17..20

* seed数: `36`
* score: `11,317`
* baseline: `11,941`
* gain: `624`
* 改善 / 同値 / 悪化: `25 / 11 / 0`

### M帯別

* M=5..11:

  * score: `6,747`
  * baseline: `6,960`
  * gain: `213`
  * 改善 / 同値 / 悪化: `24 / 30 / 2`
* M=12..19:

  * score: `8,602`
  * baseline: `8,920`
  * gain: `318`
  * 改善 / 同値 / 悪化: `26 / 18 / 0`
* M=20..40:

  * score: `16,801`
  * baseline: `17,687`
  * gain: `886`
  * 改善 / 同値 / 悪化: `34 / 15 / 1`

### safety

* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `20`
* true DP mismatch: `0`
* fallback: `0`
* parent failure: `0`
* unreachable: `0`

### 時間

* time平均: `2.0719s`
* time最大: `5.8423s`
* 内部total平均: `1,158,744us`
* B評価平均: `575,072us`
* fixed macro Dijkstra平均: `810,428us`
* transition matrix平均: `193,873us`
* C build平均: `54,079us`
* C search平均: `303,527us`
* true DP平均: `757us`

### 前回提出版との時間差

* 内部total: 約`+15.6%`
* B評価: 約`+14.1%`
* fixed macro Dijkstra: 約`+16.0%`
* transition matrix: 約`+19.2%`
* C search: 約`+17.1%`
* 前回提出時間は`1,966ms`であり、現版は2秒超過リスクが高い。

### 考察

* Balanced 45通常単独版は旧baselineを1,417改善した。
* 分析Balancedとの差は15だけで、137/150 seedが完全一致した。
* train・validationの両方で大幅改善し、過学習の強い兆候はない。
* Small / Medium / Largeの全N帯、全M帯で改善した。
* 特にLarge N・High Mで改善が大きく、回転2個候補の効果を通常版でも再現した。
* correctnessとsafetyには問題がない。
* 実行時間は前回提出版より約15%増加し、前回提出1,966msからの単純推定では2秒を超える可能性が高い。

### 判断

* Balanced 45候補集合は正式採用方向。
* score・safety面では提出価値が非常に高い。
* 実行時間面では安全圏ではなく、提出前に15〜20%の高速化を推奨。
* 提出回数に余裕がありTLEを許容するなら試験提出はあり。
* 次TODOは、scoreを維持したままB Dijkstra・transition構築を高速化する。

## 2026-06-XX TODO: 65候補からN帯別45候補を再選定する

### 変更内容

* 現行N帯別45候補と回転2個追加20候補の計65候補を母集団とした。
* 150seedのB top6・C best・gain・train/validation寄与を候補ごとに集計。
* 各N帯についてFrequency / Gain / Balancedの45候補集合を構築。
* 各集合へ従来のB上位6・C 30,000反復・真DP候補を適用。
* baseline、3種類の45候補、expanded 65参考値、result unionを比較。
* 専用分析モードだけで動作し、通常提出モードは変更しない。
* simulator.pyは変更しない。

### 候補数

| N帯     | 集合        | total | rot0 | rot1 | rot2 | original retained | added retained |
| ------ | --------- | ----: | ---: | ---: | ---: | ----------------: | -------------: |
| Small  | Frequency |    45 |    0 |   32 |   13 |                32 |             13 |
| Small  | Gain      |    45 |    0 |   32 |   13 |                32 |             13 |
| Small  | Balanced  |    45 |    0 |   32 |   13 |                32 |             13 |
| Medium | Frequency |    45 |    0 |   27 |   18 |                27 |             18 |
| Medium | Gain      |    45 |    0 |   27 |   18 |                27 |             18 |
| Medium | Balanced  |    45 |    0 |   27 |   18 |                27 |             18 |
| Large  | Frequency |    45 |    0 |   27 |   18 |                27 |             18 |
| Large  | Gain      |    45 |    0 |   28 |   17 |                28 |             17 |
| Large  | Balanced  |    45 |    0 |   27 |   18 |                27 |             18 |

### 通常実行確認

* baseline daily: `33,567`
* 通常処理への副作用: なし

### 全体結果

| 系列               |    daily | baseline差 | expanded65差 | 改善 |  同値 | 悪化 |
| ---------------- | -------: | --------: | ----------: | -: | --: | -: |
| baseline         | `33,567` |         0 |      +1,428 |  0 | 150 |  0 |
| Frequency 45     | `32,135` |  `-1,432` |        `-4` | 87 |  62 |  1 |
| Gain 45          | `32,135` |  `-1,432` |        `-4` | 87 |  62 |  1 |
| Balanced 45      | `32,135` |  `-1,432` |        `-4` | 87 |  62 |  1 |
| expanded 65      | `32,139` |  `-1,428` |           0 | 87 |  61 |  2 |
| all result union | `32,131` |  `-1,436` |        `-8` | 87 |  63 |  0 |

* 45候補版50ケース換算: `10,711.67`
* all union 50ケース換算: `10,710.33`
* 最大改善: `87`
* 最大悪化: `4`

### train / validation

| 系列          | train score | train gain | validation score | validation gain |
| ----------- | ----------: | ---------: | ---------------: | --------------: |
| Frequency   |    `21,172` |    `1,047` |         `10,963` |           `385` |
| Gain        |    `21,172` |    `1,047` |         `10,963` |           `385` |
| Balanced    |    `21,172` |    `1,047` |         `10,963` |           `385` |
| expanded 65 |    `21,176` |    `1,043` |         `10,963` |           `385` |

### N帯別

#### N=10..12

* Frequency gain: `182`
* Gain gain: `182`
* Balanced gain: `182`
* expanded65 gain: `182`

#### N=13..16

* Frequency gain: `625`
* Gain gain: `625`
* Balanced gain: `625`
* expanded65 gain: `621`
* all union gain: `629`

#### N=17..20

* Frequency gain: `625`
* Gain gain: `625`
* Balanced gain: `625`
* expanded65 gain: `625`

### M帯別

* M=5..11:

  * 45候補 gain: `217`
  * expanded65 gain: `216`
* M=12..19:

  * 45候補 gain: `322`
  * expanded65 gain: `319`
* M=20..40:

  * 45候補 gain: `893`
  * expanded65 gain: `893`
  * all union gain: `897`

### T帯別

* low:

  * 45候補 gain: `184`
  * expanded65 gain: `181`
  * all union gain: `188`
* medium:

  * 45候補 gain: `423`
  * expanded65 gain: `422`
* high:

  * 45候補 gain: `825`
  * expanded65 gain: `825`

### safety

* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* fallback: `0`
* min slack: `20`

### 時間

* Frequency C build平均: `123.7ms`
* Frequency C search平均: `324.5ms`
* Gain C build平均: `123.1ms`
* Gain C search平均: `323.9ms`
* Balanced C build平均: `119.9ms`
* Balanced C search平均: `318.7ms`
* 実験total平均: `4.31秒/seed`
* simulator平均: `6.20秒`
* simulator最大: `22.05秒`

### 考察

* 45候補版はexpanded 65を4改善し、65候補の改善を100%以上維持した。
* Frequency / Gain / Balancedは全150seedで最終scoreが一致した。
* train・validationとも65候補版の改善を維持した。
* Smallでは回転2個13枠、Medium・Largeでは18枠で十分だった。
* 候補削減によりB上位6から一部の弱い候補が外れ、65候補版より改善した可能性がある。
* all unionの追加改善は4だけで、baseline系列を別途残す費用対効果は低い。
* 壁特徴量列は今回のCSVには含まれておらず、壁密度・corner別の再集計は未実施。

### 判断

* Balanced 45を採用候補とする。
* 65候補改善維持率は約`100.3%`。
* 次TODOで通常モードのN帯別45候補をBalanced 45へ置換する。
* baselineとのresult unionは通常採用しない。
* 通常単独dailyでscore・実行時間・safetyを確認後、提出判断する。

## 2026-06-XX TODO: 回転2個固定候補20件を現行Bへ追加する

### 変更内容

* task-local proxy Bの20seedログから有力な回転2個候補20件を選定。
* 現行N帯別45候補へ20候補を追加し、合計65候補を直接B評価。
* 全65候補中のB上位6へ従来のC探索・真DP候補を適用。
* baseline系列、expanded 65系列、両系列のresult unionを比較。
* N・M・Tに加え、壁数・壁密度・セル次数・直線通路・曲がりセル数をresult JSONへ追加。
* 専用分析モードだけで動作し、通常提出モードは変更しない。
* simulator.pyは変更しない。

### 回転2個候補

* added count: `20`
* total candidate count: `65`
* duplicate count: `0`
* LL count: `8`
* RR count: `4`
* LR count: `3`
* RL count: `5`
* leading rotation count: `2`
* trailing rotation count: `7`

### 通常実行確認

* baseline daily: `33,567`
* 通常処理への副作用: なし

### 全体結果

| 系列           |    daily | baseline差 | 改善 | 同値 | 悪化 |
| ------------ | -------: | --------: | -: | -: | -: |
| baseline     | `33,567` |         0 |  - |  - |  - |
| expanded 65  | `32,139` |  `-1,428` | 87 | 61 |  2 |
| result union | `32,134` |  `-1,433` | 87 | 63 |  0 |

* expanded 65 50ケース換算: `10,713.00`
* result union 50ケース換算: `10,711.33`
* expanded最大改善: `87`
* expanded最大悪化: `4`
* union最大改善: `87`
* union invariant違反: `0`

### train / validation

| 系列           | train score | train gain | validation score | validation gain |
| ------------ | ----------: | ---------: | ---------------: | --------------: |
| expanded 65  |    `21,176` |    `1,043` |         `10,963` |           `385` |
| result union |    `21,171` |    `1,048` |         `10,963` |           `385` |

### 追加候補寄与

* B top6へ追加候補が入ったseed: `120/150`
* B top6内追加候補数: `508/900`
* expanded C bestが追加候補: `88/150`
* expanded C bestが現行45候補: `62/150`
* union bestがexpanded: `87`
* 追加候補bestのgain合計: 大部分の改善を占める
* true DP採用: `86/150`

### 強い追加候補

| macro              | B top6 | C best | best時gain合計 | 最大gain |
| ------------------ | -----: | -----: | ----------: | -----: |
| `FFFRFFFFFLF`      |     52 |     13 |         217 |     68 |
| `FFFFFFFFLFFFL`    |     40 |      9 |         107 |     26 |
| `FFRFFFFFLF`       |     53 |      8 |         127 |     39 |
| `FFRFFFFFFFLF`     |     33 |      7 |         109 |     24 |
| `FFFFFFLFFFFFRF`   |     27 |      6 |         156 |     87 |
| `FFFFFFLFFFL`      |     34 |      5 |          36 |     16 |
| `FFFFFFFFFLFFFFL`  |     29 |      5 |          74 |     23 |
| `FFFFFFFFFRFFR`    |     23 |      5 |          38 |     14 |
| `FFFRFFFFFLFFFF`   |     21 |      4 |         198 |     87 |
| `FFFLFFFFFFFFFFRF` |     24 |      4 |         103 |     37 |
| `FFFLFFFFFFFFFRFF` |     28 |      4 |          94 |     36 |

* `FFFFFFFRRF`はB top6が2回、C best 0回で、追加20候補中の第一削除候補。

### N帯別

#### N=10..12

* seed数: `41`
* baseline: `6,255`
* union: `6,073`
* gain: `182`
* 改善 / 同値: `19 / 22`

#### N=13..16

* seed数: `73`
* baseline: `15,371`
* union: `14,745`
* gain: `626`
* 改善 / 同値: `43 / 30`

#### N=17..20

* seed数: `36`
* baseline: `11,941`
* union: `11,316`
* gain: `625`
* 改善 / 同値: `25 / 11`

### M帯別

#### M=5..11

* seed数: `56`
* gain: `217`
* 改善 / 同値: `24 / 32`

#### M=12..19

* seed数: `44`
* gain: `319`
* 改善 / 同値: `26 / 18`

#### M=20..40

* seed数: `50`
* gain: `897`
* 改善 / 同値: `37 / 13`

### T帯別

* low:

  * gain: `185`
  * 改善 / 同値: `22 / 28`
* medium:

  * gain: `423`
  * 改善 / 同値: `30 / 20`
* high:

  * gain: `825`
  * 改善 / 同値: `35 / 15`

### 壁特徴量

* wall densityとgainの相関: 約`0.51`
* wall countとgainの相関: 約`0.65`
* dead end countとgainの相関: 約`0.33`
* straight corridor countとgainの相関: 約`0.43`
* corner countとgainの相関: 約`0.65`

### 壁密度帯別

| 壁密度    | seed数 |  gain | 改善seed |
| ------ | ----: | ----: | -----: |
| low    |    50 |  `47` |      6 |
| medium |    50 | `439` |     35 |
| high   |    50 | `947` |     46 |

### corner帯別

| corner帯 | seed数 |    gain | 改善seed |
| ------- | ----: | ------: | -----: |
| low     |    67 |   `113` |     15 |
| medium  |    35 |   `243` |     25 |
| high    |    48 | `1,077` |     47 |

### safety

* built: `150/150`
* safe: `150/150`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* mismatch: `0`
* fallback: `0`
* min slack: `20`

### 時間

* expanded B評価平均: `823.6ms`
* Dijkstra平均: `816.2ms`
* C build平均: `116.8ms`
* C search平均: `308.9ms`
* true DP平均: `3.9ms`
* expanded total平均: `1.254s`
* simulator平均: `3.134s`
* simulator最大: `10.246s`

### 考察

* 固定回転2個候補20件だけでtask-local分析の改善を十分再現できた。
* expanded 65はbaselineを1,428改善し、回転2個候補不足が主要ボトルネックだった。
* result unionとの差は5だけで、65候補からのB top6スクリーニングはほぼ十分機能した。
* 追加候補は120/150 seedでB top6に入り、88/150 seedでC bestとなった。
* N・M・Tが大きいほど改善が大きかった。
* 壁密度・corner数とgainに強い正相関があり、曲がりの多い盤面で回転2個候補が特に有効だった。
* task-local proxyは実行時選抜器より、オフライン候補発見器として利用するのがよい。
* 候補数65は提出不能だが、N帯別45枠へ回転2個候補を組み込めば大部分を維持できる可能性が高い。

### 判断

* 回転2個候補追加は継続・最優先。
* 次TODOは現行45＋追加20の65候補から、N帯別45候補を再選定する。
* Large N・High M・高壁密度・高cornerケースでは回転2個候補を厚くする。
* `FFFFFFFRRF`は第一削除候補とする。
* task-local proxyの実行時利用は保留し、オフライン候補発見へ位置づける。
* 高速化は45枠再構成後に行う。

### 20seed限定評価結果

* 対象seed:
  * 0000..0009
  * 0017, 0019, 0032, 0037, 0063, 0075, 0103, 0121, 0130, 0149
* baseline合計: `5,541`
* λ=0合計: `5,115`
* λ=1/M合計: `5,111`
* λ=1/sqrt(M)合計: `5,109`
* λ=1合計: `5,109`
* 各λ result union合計: `5,100`
* baseline+proxy union合計: `5,092`
* union gain: `449`
* 改善 / 同値 / 悪化seed: `14 / 6 / 0`
* 最大gain: `87`

### N帯別

* N=10..12:
  * seed数: `6`
  * gain: `21`
* N=13..16:
  * seed数: `8`
  * gain: `171`
* N=17..20:
  * seed数: `6`
  * gain: `257`

### M帯別

* M=5..11:
  * seed数: `9`
  * gain: `36`
* M=12..19:
  * seed数: `3`
  * gain: `61`
* M=20..40:
  * seed数: `8`
  * gain: `352`

### 回転数

* proxy bestが回転2個: `17/20`
* proxy union C bestが回転2個: `18/20`
* proxy bestが現行45外: `18/20`
* 各系列B top6の頻出候補には回転2個型が多数を占めた。

### λ比較

* λ間の合計差は最大6だけだった。
* λ=0、1/M、1/sqrt(M)、1の最終C結果は大部分のseedで同値。
* 重み調整より回転2個候補空間の拡張効果が大きい可能性が高い。
* candidate unionはresult unionより9悪く、B再選抜で有力候補が落ちるケースがある。

### 時間

* task-local total平均: `91.2s/seed`
* 20seed合計: 約`30.4分`
* M=5..11平均: `22.7s`
* M=12..19平均: `91.1s`
* M=20..40平均: `168.4s`

### 考察

* task-local proxy Bは20seed中14seedで改善し、合計449改善した。
* 特にN大・M大の高スコアケースで改善が大きかった。
* 当初の「M小ほど有効」という仮説とは異なり、M>=20でgainの大半を得た。
* 回転2個候補が18/20seedでC bestとなり、候補空間拡張が主要な改善源と考えられる。
* λによる差は小さく、task-local proxy重みより候補集合そのものの効果が大きい可能性がある。
* 今回のseed集合は大規模・高スコアケースを意図的に多く含むため、daily全体への単純外挿はしない。

### 判断

* task-local proxy Bは継続する。
* 回転2個候補探索を次の最優先とする。
* 次は20seedで頻出した回転2個候補を固定集合化し、現行全体Bへ直接評価する。
* 直接B評価で改善を維持できるか確認し、task-local選抜の必要性を切り分ける。
* 高速化は改善構造の確定後に行う。

## 2026-06-XX TODO: C探索後bestへ真DP best insertionを適用する

### 変更内容

* C探索後best順序を初期解として使用。
* 各タスクを除去し、全挿入位置を真の向き4状態DPで評価。
* 全候補中の最良insertを厳密改善時だけ採用。
* 改善がなくなるまで反復し、最大pass数を32に設定。
* 探索中はscore評価だけを行い、最終順序だけ経路復元。
* predicted / actual一致とsafeを確認し、分析候補としてbaselineと比較。
* 専用実験モードだけで動作し、通常提出モードは変更しない。

### 設定

* max passes: `32`
* evaluation: true 4-state DP full recomputation
* acceptance: strict lexicographic improvement of `(output, expanded)`
* tie-break: output, expanded, from, to
* mode: `AHC066_TRUE_DP_BEST_INSERTION=1`

### 通常実行確認

* baseline daily: `33,567`
* 通常処理への副作用: なし

### best insertion全体

* baseline daily: `33,567`
* best insertion daily: `33,550`
* 50ケース換算: `11,183.33`
* gain: `17`
* 改善 / 同値 / 悪化seed: `13 / 137 / 0`
* 最大gain: `3`
* enabled: `150/150`
* built: `150/150`
* safe: `150/150`
* selected: `13/150`
* passes合計 / 平均: `198 / 1.32`
* trials合計 / 平均: `68,056 / 453.71`
* accepted合計 / 平均: `48 / 0.32`
* acceptedありseed: `36/150`
* accepted分布:

  * 0回: `114`
  * 1回: `25`
  * 2回: `10`
  * 3回: `1`
* first pass output gain合計: `11`
* 2pass目以降の追加gain: `6`
* max single gain: `2`
* mismatch: `0`
* fallback: `0`
* parent failure: `0`
* unreachable: `0`
* predicted output一致: `150/150`
* predicted expanded一致: `150/150`
* min slack: `42`

### N帯別

#### N=10..12

* seed数: `41`
* gain: `0`
* 改善seed: `0`
* gain平均: `0.000`
* accepted平均: `0.17`
* passes平均: `1.17`
* trials平均: `237.1`
* search time平均: `0.641ms`

#### N=13..16

* seed数: `73`
* gain: `7`
* 改善seed: `5`
* gain平均: `0.096`
* accepted平均: `0.23`
* passes平均: `1.23`
* trials平均: `361.4`
* search time平均: `1.191ms`

#### N=17..20

* seed数: `36`
* gain: `10`
* 改善seed: `8`
* gain平均: `0.278`
* accepted平均: `0.67`
* passes平均: `1.67`
* trials平均: `887.6`
* search time平均: `3.895ms`

### M帯別

* 境界:

  * low: `M=5..11`
  * medium: `M=12..19`
  * high: `M=20..40`
* low:

  * seed数: `56`
  * gain: `5`
  * 改善seed: `4`
* medium:

  * seed数: `44`
  * gain: `3`
  * 改善seed: `2`
* high:

  * seed数: `50`
  * gain: `9`
  * 改善seed: `7`

### T帯別

* 境界:

  * low: `T=282..1694`
  * medium: `T=1695..3214`
  * high: `T=3215..21404`
* low:

  * seed数: `50`
  * gain: `5`
  * 改善seed: `4`
* medium:

  * seed数: `50`
  * gain: `3`
  * 改善seed: `2`
* high:

  * seed数: `50`
  * gain: `9`
  * 改善seed: `7`

### 時間

* transition時間平均: `44.77ms`
* search時間平均: `1.69ms`
* DP評価時間平均: `1.28ms`
* reconstruct時間平均: `0.053ms`
* validate時間平均: `0.015ms`
* total時間平均: `46.57ms`
* simulator time平均: `1.870s`
* simulator time最大: `5.282s`

### 考察

* 全タスク・全挿入位置を真DPで評価してもdaily gainは17に留まった。
* 改善seedは13/150で、最大gainは3だった。
* 現在のC 30,000反復探索は、単一タスクinsertに関してかなり局所最適に近い。
* 1pass目でgain 11を得たが、反復後の追加gainは6だけだった。
* Large N、高M、高T帯ほど改善が大きかったが、絶対gainは小さい。
* accepted 48に対しoutput改善は17であり、expandedのみ改善した受理が多かった。
* 探索本体は平均1.69msだが、真遷移構築を含むtotalは46.57msだった。
* gainに対する費用対効果は低く、現時点で提出可能化・高速化する優先度は低い。
* 単純insert不足は主要ボトルネックではない可能性が高い。
* 交換チェインは単一insert局所最適を越えられるが、次の最優先にはしない。

### 判断

* best insertion実験は完了。
* 通常提出候補としては採用しない。
* 次の本命はtask-local proxy Bによる広域マクロ候補生成。
* ボール→カゴ区間を主軸に、カゴ→ボール区間を弱く加重して候補を選ぶ。
* 回転0〜2、総長拡張候補をtask-local評価し、上位候補だけ全体B評価・C探索へ渡す。
* その後、C上位6全候補への真DP、B/C交互最適化、交換チェインの順に検討する。

## 2026-06-XX TODO: 通常固定マクロ候補をN帯別Full 45候補へ置換する

### 変更内容

* 通常モードの固定マクロ候補を、N帯別Full-size 45候補へ置換。
* N=10..12、13..16、17..20で異なる45候補を使用。
* 候補数45、B上位6、C 30,000反復、近傍4:4:2、macro_reselect無効、真DP候補を維持。
* Compact / Medium / Insured候補は通常モードへ使用しない。
* Full分析系列を再現するため、C探索をマクロ文字列由来の独立RNGへ変更。
* simulator.py、result JSON、分析モードは変更なし。
* 候補集合versionを`n_band_full45_v1`へ更新。

### 確認結果

* release build: 成功
* quick: 成功
* daily合計: `33,567`
* 50ケース換算: `11,189.00`
* mean: `223.78`
* median: `194.5`
* min / max: `58 / 691`
* baseline `34,394`との差: `-827`
* 分析Full `33,550`との差: `+17`
* 改善 / 同値 / 悪化seed: `104 / 27 / 19`
* 最大改善 / 最大悪化: `71 / 6`
* train合計: `22,219`
* train gain: `549`
* validation合計: `11,348`
* validation gain: `278`
* `macro_candidate_set_version`: `n_band_full45_v1`

### 分析Full系列との比較

* 通常単独版が改善: `1/150`
* 同値: `140/150`
* 通常単独版が悪化: `9/150`
* 合計差: `+17`
* 最大差: `3`
* ほぼ全seedで分析Full系列を再現した。

### N帯別

#### N=10..12

* seed数: `41`
* score: `6,255`
* baseline: `6,370`
* gain: `115`
* 改善 / 同値 / 悪化: `23 / 13 / 5`

#### N=13..16

* seed数: `73`
* score: `15,371`
* baseline: `15,668`
* gain: `297`
* 改善 / 同値 / 悪化: `51 / 12 / 10`

#### N=17..20

* seed数: `36`
* score: `11,941`
* baseline: `12,356`
* gain: `415`
* 改善 / 同値 / 悪化: `30 / 2 / 4`

### safety

* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `42`
* true DP mismatch: `0`
* fallback: `0`

### 時間

* time平均: `1.7297s`
* time最大: `4.7394s`
* 内部total平均: `1,002,249us`
* B評価平均: `504,141us`
* fixed macro Dijkstra平均: `698,428us`
* transition matrix平均: `162,623us`
* C build平均: `42,195us`
* C search平均: `259,121us`
* C total平均: `301,315us`
* true DP候補total平均: `585us`

### 考察

* N帯別Full 45候補は通常単独版でもbaselineを827改善した。
* 分析Full系列との差は17だけで、140/150 seedが完全一致した。
* train・validationの改善率は約2.4%でほぼ一致し、過学習の強い兆候はない。
* Small / Medium / Largeの全N帯で改善した。
* Large帯では415改善し、長いF-run候補の効果が特に大きかった。
* 候補数45を維持しているため、全列挙版のような大幅な処理増加はない。
* ローカルtime平均は1.73秒で、提出可能だが2秒制限への余裕は大きくない。

### 判断

* N帯別Full 45候補を正式採用する。
* 新baselineをdaily `33,567`とする。
* safety・再現性に問題がないため提出候補とする。
* 提出時間を確認し、余裕が小さい場合はSmall帯を36候補へ削減するなどの高速化を検討する。

### 提出結果

* submit score: `11,856`
* submit time: `1,966 ms`
* rank: `309`
* relative score: `38,346,678,095`

### 前回提出との差

* submit score: `12,045 -> 11,856`
* 改善: `-189`
* submit time: `1,701 ms -> 1,966 ms`
* 増加: `+265 ms`
* rank: `315 -> 309`
* relative score: `+151,818,067`

### 提出後判断

* N帯別Full 45候補は提出でも大きく改善し、絶対スコアを189更新した。
* ローカルと提出の両方で改善方向が一致し、N帯別候補選択の有効性を確認した。
* 実行時間は1,966msとなり、2秒制限に対する余裕は34msまで縮小した。
* N帯別Full 45候補版を正式baselineとして採用する。
* 次は探索強化ではなく高速化を優先する。
* Small帯ではMedium 36候補とFull 45候補の分析scoreが同値だったため、Small帯のみ36候補へ削減する案を最優先で検証する。

## 2026-06-XX TODO: 動的全列挙結果からN帯別候補集合へ圧縮する

### 変更内容

* dynamic exhaustive 285候補のresult.csvを集計。
* N=10..12、13..16、17..20の3帯ごとに有力固定マクロを選定。
* 各N帯についてCompact / Medium / Full-size候補集合を定義。
* unionでfixed由来bestだったseedを分析し、fixed insurance候補を選定。
* 各候補集合をB評価し、上位6へ従来のC探索・真DP候補を適用。
* マクロ文字列由来の独立RNGで系列間比較を公平化。
* 通常提出モードは変更せず、専用分析モードだけで比較。
* simulator.pyへ系列別・N帯別・train/validation別集計を追加。

### 候補数

| N帯     | Compact | Medium | Full | Insurance込み |
| ------ | ------: | -----: | ---: | ----------: |
| 10..12 |      24 |     36 |   45 |          43 |
| 13..16 |      24 |     36 |   45 |          43 |
| 17..20 |      24 |     36 |   45 |          45 |

### 通常実行確認

* baseline daily: `34,394`
* 通常score一致: 確認
* 通常提出モードへの副作用: なし

### 全体結果

| 系列       |  daily | baseline差 |  改善 |  同値 | 悪化 |
| -------- | -----: | --------: | --: | --: | -: |
| baseline | 34,394 |         0 |   0 | 150 |  0 |
| compact  | 33,711 |      -683 |  94 |  20 | 36 |
| medium   | 33,582 |      -812 | 104 |  24 | 22 |
| full     | 33,550 |      -844 | 107 |  26 | 17 |
| insured  | 33,567 |      -827 | 104 |  26 | 20 |

### train / validation

| 系列      | train score | train gain | validation score | validation gain |
| ------- | ----------: | ---------: | ---------------: | --------------: |
| compact |      22,312 |        456 |           11,399 |             227 |
| medium  |      22,236 |        532 |           11,346 |             280 |
| full    |      22,208 |        560 |           11,342 |             284 |
| insured |      22,224 |        544 |           11,343 |             283 |

### N帯別

#### N=10..12

* seed数: `41`
* compact gain: `100`
* medium gain: `123`
* full gain: `123`
* insured gain: `123`

#### N=13..16

* seed数: `73`
* compact gain: `211`
* medium gain: `272`
* full gain: `304`
* insured gain: `285`

#### N=17..20

* seed数: `36`
* compact gain: `372`
* medium gain: `417`
* full gain: `417`
* insured gain: `419`

### 系列間比較

* Compact → Medium:

  * Medium改善: `31`
  * 同値: `117`
  * Compact改善: `2`
  * 合計改善: `129`
* Medium → Full:

  * Full改善: `7`
  * 同値: `143`
  * Medium改善: `0`
  * 合計改善: `32`
* Full → Insured:

  * Full改善: `6`
  * 同値: `141`
  * Insured改善: `3`
  * Fullが合計`17`良い

### safety

* 全系列completed: `150/150`
* 全系列`V == M`: `150/150`
* 全系列`A <= T`: `150/150`
* 全系列`expanded <= T`: `150/150`
* mismatch: `0`
* fallback: `0`
* min slack: `42`

### 実行時間

* 実験全系列total平均: 約`3.99秒/seed`
* Full B評価平均: 約`609ms`
* Full B Dijkstra平均: 約`604ms`
* Full C build平均: 約`127ms`
* Full C search平均: 約`341ms`
* Full true DP平均: 約`3.9ms`

### 考察

* Full-size 45候補はbaselineを844改善した。
* dynamic exhaustive union改善876のうち約96.3%を、45候補だけで維持した。
* FullはMediumに対して悪化seed0で、7seedを追加改善した。
* train・validationとも約2.4%改善し、一貫性がある。
* fixed insuranceはLarge帯で2改善したが、全体ではFullより17悪化した。
* 現行45にない候補が92/150seedでbestとなり、N帯別候補集合は固定45の探索漏れを補っている。
* 候補数45を維持できるため、提出可能化の見込みは高い。

### 判断

* N帯別Full-size 45候補を採用候補とする。
* fixed insuranceは採用しない。
* 次TODOは、通常モードの固定45候補をN帯別Full 45候補へ置換し、単独dailyと実行時間を確認する。
* Compact / Medium / insured比較系列は通常実行から外す。
* 10,000 seed分析は行わない。

## 2026-06-XX TODO: 動的固定マクロ探索を全列挙化しresult.csvへ統合する

### 変更内容

* 回転0〜1個・長さ2〜16の固定マクロ候補285件を全列挙。
* 多点開始山登り・近傍探索・restart・archive履歴を削除。
* 全候補をB順序へ1回ずつ評価し、safe候補のB上位6をdynamic top6として選択。
* dynamic top6各マクロのC探索を、マクロ文字列由来の独立固定seedで個別評価。
* fixed-onlyは通常baseline結果をそのまま利用。
* unionはfixed-only baselineとdynamic-onlyの既評価候補をmergeして算出し、再探索しない。
* `union <= fixed-only`、`union <= dynamic-only`をassert。
* 動的分析項目を通常result JSONへ追加し、result.csvで全seedを確認可能にした。
* daily 150をtrain 0..99、validation 100..149に分けて集計。
* 動的探索専用stderrログと不要な山登りコードを削除。
* simulator.pyへ動的系列の最小集計を追加。

### 設定

* macro length: `2..=16`
* rotation count: `0..=1`
* exhaustive candidate count: `285`
* dynamic version: `dynamic_macro_exhaustive_v1_len2_16_rot0_1`
* train: `0..99`
* validation: `100..149`

### 通常実行確認

* baseline daily: `34,394`
* 50ケース換算: `11,464.67`
* 通常score一致: 確認
* 通常提出モードへの副作用: なし

### 全列挙統計

* candidate count: `285`
* 候補評価総数: `42,750`
* safe総数: `42,557`
* unsafe総数: `193`
* safe count平均: `283.71`
* unsafe count平均: `1.29`
* 全候補safe seed: `142/150`
* fixed45 overlap平均: `1.63/6`
* fixed B-top6 overlap平均: `1.63/6`
* suffix F-run 3以上top6数: `593/900`
* suffix F-run 3以上を含むseed数: `141/150`
* suffix F-run 3以上平均: `3.95/6`
* suffix最大平均: `5.49`
* suffix最大値: `11`
* enum時間平均: `121us`
* B評価時間平均: `3,718,240us`
* B Dijkstra時間平均: `3,685,412us`

### dynamic-only

* daily合計: `33,566`
* baselineとの差: `-828`
* 改善 / 同値 / 悪化seed: `105 / 27 / 18`
* 最大改善 / 最大悪化: `71 / 6`
* train合計: `22,223`
* train gain: `545`
* validation合計: `11,343`
* validation gain: `283`
* dynamic bestが現行45外のseed数: `107`
* C構築時間平均: `116,102us`
* C探索時間平均: `332,115us`
* C真DP時間平均: `3,723us`

### union

* daily合計: `33,518`
* baselineとの差: `-876`
* 改善 / 同値 / 悪化seed: `105 / 45 / 0`
* 最大改善 / 最大悪化: `71 / 0`
* train合計: `22,186`
* train gain: `582`
* validation合計: `11,332`
* validation gain: `294`
* union invariant違反: `0`
* dynamic由来best数: `90`
* fixed由来best数: `27`
* duplicate由来best数: `33`
* union候補数平均: `6.99`
* merge時間平均: `13us`

### N帯別傾向

* N=10〜12:

  * suffix F-run 3以上平均: 約`3.2/6`
  * suffix最大平均: `4.56`
  * prefix平均: `4.04`
  * suffix平均: `2.85`
* N=13〜16:

  * suffix F-run 3以上平均: 約`4.0/6`
  * suffix最大平均: `5.63`
  * prefix平均: `4.86`
  * suffix平均: `3.57`
* N=17〜20:

  * suffix F-run 3以上平均: 約`4.7/6`
  * suffix最大平均: `6.25`
  * prefix平均: `6.89`
  * suffix平均: `4.24`

### 考察

* 全列挙により山登りの探索漏れ・重複試行を除去できた。
* dynamic-onlyはfixed-onlyを828改善し、固定45を置換できる可能性を示した。
* unionはさらに48改善し、固定候補にも一部補完価値が残った。
* train・validationの改善率はほぼ同等で、過学習の兆候は小さい。
* 末尾F-run 3以上は141/150 seedでtop6に入り、探索上重要だった。
* Nが大きいほどprefix・suffixとも長いマクロが選ばれた。
* 実験時間の大半は285候補分のDijkstraであり、そのまま提出利用はできない。
* 候補集合をN帯別に45前後まで圧縮できれば、提出可能化の見込みがある。

### 判断

* 動的全列挙の方向性は継続する。
* dynamic-onlyは固定45置換候補、unionは理論上限として扱う。
* 次は全列挙結果からN帯別の頻出・高寄与候補集合を作る。
* 各N帯の候補数を20〜40程度へ絞り、全体候補数45前後でdailyと実行時間を評価する。
* 10,000 seed分析は行わない。

## 2026-06-XX TODO: 実行時間を無視した動的固定マクロ探索を追加する

### 変更内容

* 各seedで固定マクロ文字列をB評価目的関数により多点開始山登り。
* マクロ長2〜16、使用文字F/R/L、回転数0〜1個に限定。
* Nに応じた短・中・長F-runと現行45候補を初期候補に使用。
* F-run伸縮、末尾F-run伸縮、回転挿入・削除・R/L置換・回転位置移動を近傍として使用。
* 厳密score改善時だけ受理し、同点・悪化は不受理。
* 探索中のsafe unique候補をglobal archiveへ保持し、B score上位6を動的top6として選択。
* 現行baseline、動的top6のみ、固定top6＋動的top6和集合の3系列を比較。
* 動的top6と和集合について、現在と同じmacro_greedy・30,000反復探索・真DP候補を実行。
* 専用実験モードだけで動作し、通常提出モードは変更しない。
* simulator.pyは変更なし。

### 設定

* macro length: `2..=16`
* rotation limit: `0..=1`
* iteration per restart: `500`
* archive limit: `200`
* dynamic RNG seed: `0xD1A6066`

### 通常実行確認

* baseline daily: `34,394`
* 50ケース換算: `11,464.67`
* mean: `229.29`
* median: `200.0`
* min / max: `58 / 724`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `42`
* 通常scoreはbaselineと一致。
* 通常提出モードへの副作用は確認されなかった。

### seed 0

#### 動的探索

* initial candidate: `64`
* restart: `64`
* trial: `32,000`
* unique evaluated: `114`
* safe / unsafe: `114 / 0`
* accepted: `177`
* archive size: `114`
* fixed45 overlap: `1/6`
* fixed B-top6 overlap: `1/6`
* B動的探索時間: `1,003,423us`
* B評価時間: `995,944us`
* B Dijkstra時間: `985,672us`

#### 動的top6

| B順位 | macro         | prefix F | suffix F | B score |
| --: | ------------- | -------: | -------: | ------: |
|   1 | `FFFFRFFF`    |        4 |        3 |     328 |
|   2 | `FFFFRFFFFF`  |        4 |        5 |     333 |
|   3 | `FFFFRFFFF`   |        4 |        4 |     333 |
|   4 | `FFFFFFRFFF`  |        6 |        3 |     336 |
|   5 | `FFFFFRFFF`   |        5 |        3 |     337 |
|   6 | `FFFFFFFFFRF` |        9 |        1 |     338 |

#### C比較

* baseline: `298`
* dynamic-only: `296`
* dynamic-only gain: `2`
* union: `298`
* dynamic-only best macro: `FFFFFRFFF`
* dynamic-only best B rank: `5`
* union best source: fixed
* dynamic-only C時間: `298,537us`
* union C時間: `556,710us`

### seed 1

#### 動的探索

* initial candidate: `61`
* restart: `61`
* trial: `30,500`
* unique evaluated: `119`
* safe / unsafe: `119 / 0`
* accepted: `164`
* archive size: `119`
* fixed45 overlap: `5/6`
* fixed B-top6 overlap: `5/6`
* B動的探索時間: `287,477us`
* B評価時間: `280,666us`
* B Dijkstra時間: `277,059us`

#### 動的top6

| B順位 | macro         | prefix F | suffix F | B score |
| --: | ------------- | -------: | -------: | ------: |
|   1 | `FFFFFFFFLFF` |        8 |        2 |     159 |
|   2 | `FFFFFFFLFFF` |        7 |        3 |     160 |
|   3 | `FFFFFFFFLF`  |        8 |        1 |     160 |
|   4 | `FFFFFFLFF`   |        6 |        2 |     162 |
|   5 | `FFFFFFFLF`   |        7 |        1 |     162 |
|   6 | `FFFFFFFLFF`  |        7 |        2 |     162 |

#### C比較

* baseline: `150`
* dynamic-only: `150`
* union: `150`
* dynamic-only best macro: `FFFFFFFFLFF`
* union best source: duplicate
* dynamic-only C時間: `118,531us`
* union C時間: `130,101us`

### 考察

* seed 0では動的top6のみでbaselineを2改善し、動的探索の有効性を確認した。
* seed 1では動的top6の5/6が現行B上位6と重複し、最終scoreも同値だった。
* seed 0の動的top6では末尾F-run 3〜5の候補が5/6を占め、末尾F-run 3以上の探索価値が確認された。
* seed 1でも末尾F-run 3の`FFFFFFFLFFF`がB順位2位となった。
* B順位1位ではなく5位の動的候補がC探索後bestとなり、B上位6を残す意義が確認された。
* 一方、3万回超のtrialに対してunique評価は114〜119候補だけであり、重複試行が非常に多い。
* 回転0〜1個・長さ2〜16の探索空間は小さいため、多点山登りより全列挙の方が適切。
* union系列がdynamic-onlyの改善を保持しなかったため、候補数・順序変更によるC探索RNG系列の変化が比較を汚している可能性が高い。
* unionはfixed系列とdynamic系列を独立評価し、既評価候補結果を統合してbestを選ぶ方式へ変更すべき。
* `union_best_macro`のJSON文字列に閉じ引用符欠落があり、ログ形式の修正が必要。

### 判断

* 動的マクロ探索の方向性は継続する。
* 現行の多点山登り方式のままdailyへ進めない。
* 次は回転0〜1個・長さ2〜16の候補を全列挙し、各候補を一度だけB評価する。
* fixed-onlyとdynamic-onlyのC探索を独立させ、unionは既評価候補結果の統合で公平に比較する。
* まずseed 0・1と追加少数seedで確認し、有望ならdaily 150へ進む。
* simulator.py・10,000 seed分析は変更しない。

## 2026-06-XX TODO: 真の向き4状態DPの経路復元を追加しC探索後bestへ適用する

### 変更内容

* Cのmacro_greedy_search後best候補1件について、真の向き4状態DPを実行。
* 前タスク終了方向・pickup到着方向・delivery終了方向のparentを保持。
* 真DPで選ばれた方向列に従って基本操作列を復元。
* 対象固定マクロを適用し、predicted costと実操作列評価の一致を検証。
* safe候補として既存C bestと最終比較し、厳密改善時だけ採用。
* mismatch・unreachable・parent復元失敗・safe失敗時は既存候補へfallback。
* fixed_order_search、macro_greedy_search、B上位6選択、近傍、Solver内部seed、simulator.pyは変更なし。

### 確認結果

* release build: 成功
* quick: 成功
* daily合計: `34,394`
* 50ケース換算: `11,464.67`
* mean: `229.29`
* median: `200.0`
* min / max: `58 / 724`
* baseline `34,554`との差: `-160`
* true DP enabled: `150/150`
* built: `150/150`
* safe: `150/150`
* true DP候補改善: `86/150`
* selected: `85/150`
* gain合計: `161`
* 最終採用gain合計: `160`
* 選択時gain平均: `1.88`
* gain最大: `7`
* predicted output / actual output一致: `150/150`
* predicted expanded / actual expanded一致: `150/150`
* mismatch: `0`
* fallback: `0`
* parent復元失敗: `0`
* unreachable: `0`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `42`
* time平均: `0.9775s`
* time最大: `3.3411s`
* 内部total平均: `920,148us`
* C total平均: `279,990us`
* 真DP候補total平均: `576.6us`
* 真遷移構築時間平均: `524.4us`
* 真DP時間平均: `5.7us`
* 経路復元時間平均: `32.3us`
* safe検証時間平均: `12.0us`

### 考察

* 真DP評価上の改善が、実際の操作列改善として完全に再現した。
* predicted output・expandedは全150seedでactualと一致した。
* mismatch、fallback、parent復元失敗、unreachableはすべて0だった。
* 真DP候補は86seedで改善し、85seedで最終採用された。
* dailyは160改善し、1採用seedあたり平均gainは約1.88だった。
* 真DP候補追加コストは1seed平均約0.58msで、費用対効果が非常に高い。
* 30,000反復探索へ全面適用せず、C探索後bestだけへ適用する限定方針が有効だった。
* min slackは59から42へ下がったが、全150seedで安全性を維持した。

### 判断

* 真の向き4状態DP候補を採用する。
* 新baselineをdaily `34,394`とする。
* mismatch・fallbackが0で実行時間増加も小さいため、提出候補とする。
* 次は提出結果を確認後、B上位6全候補への真DP適用か、回転後F-run 3以上の固定マクロ探索を検討する。

### 提出結果

* submit score: `12,045`
* submit time: `1,701 ms`
* rank: `315`
* relative score: `38,194,860,028`

### 前回提出との差

* submit score: `12,101 -> 12,045`
* 改善: `-56`
* submit time: `1,543 ms -> 1,701 ms`
* 増加: `+158 ms`
* rank: `323 -> 315`
* relative score: `-78,267,052`

### 提出後判断

* 真の向き4状態DP候補は提出でも有効で、絶対スコアを56改善した。
* ローカル50ケース換算の改善約53と提出改善56がほぼ一致し、再現性が高かった。
* 実行時間は1,701msへ増えたため、今後の追加処理は100ms程度以内を目安とする。
* 真DP候補追加版を正式baselineとして採用する。
* 次は候補数45と実行時間を維持できる可能性が高い、回転後末尾F-run 3以上の固定マクロ候補探索を優先する。

## 2026-06-XX TODO: 同一順序・同一固定マクロに対する真の向き4状態DP評価器を追加する

### 変更内容

* 同一順序・同一固定マクロについて、タスク終了方向4状態を保持する比較用DP評価器を追加。
* 真の1タスク4×4遷移行列を用い、前方向4×次方向4の遷移を評価。
* 現行評価器は維持し、通常探索・候補選択・経路復元には使用しない。
* 比較対象はB上位6について、通常探索後順序6件と各macro_greedy_search後順序6件の計12候補。
* 比較分析は`AHC066_TRUE_ORDER_DP_ANALYSIS=1`でのみ実行。
* 通常Solverとは独立した現行比較用Solver・真値比較用Solverを使用。
* simulator.pyは変更なし。

### 通常実行確認

* daily合計: `34,554`
* 50ケース換算: `11,518.00`
* mean: `230.36`
* median: `200.0`
* min / max: `60 / 725`
* baselineとの差: `0`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `59`
* 通常scoreはbaselineと完全一致。
* 通常探索、候補選択、最終出力への副作用は確認されなかった。

### seed 0 比較

* input N / M / T: `15 / 29 / 1674`
* 対象マクロ数: `6`
* 対象順序数: `12`
* 通常探索後順序: `6`
* macro_greedy_search後順序: `6`
* 対象タスク総数: `348`
* 比較候補数: `12`
* true < current: `10`
* true == current: `2`
* true > current: `0`
* output改善合計: `19`
* output最大改善: `7`
* output平均改善: `1.9`
* expanded改善合計: `51`
* expanded最大改善: `33`
* 改善マクロ数: `5/6`
* 改善順序数: `10/12`
* 最終方向相違数: `0`
* 途中方向相違タスク数: `94`
* 到達可能方向数平均: `4.0`
* 複数parentタスク数: `175`
* 現行遷移構築時間: `237,709us`
* 真遷移構築時間: `220,538us`
* 現行DP時間: `40us`
* 真DP時間: `59us`
* DP時間比率: `1.475`
* 現行30,000×6概算: `600,000us`
* 真DP30,000×6概算: `885,000us`

### seed 1 比較

* input N / M / T: `13 / 11 / 3205`
* 対象マクロ数: `6`
* 対象順序数: `12`
* 通常探索後順序: `6`
* macro_greedy_search後順序: `6`
* 対象タスク総数: `132`
* 比較候補数: `12`
* true < current: `11`
* true == current: `1`
* true > current: `0`
* output改善合計: `22`
* output最大改善: `5`
* output平均改善: `2.0`
* expanded改善合計: `66`
* expanded最大改善: `18`
* 改善マクロ数: `6/6`
* 改善順序数: `11/12`
* 最終方向相違数: `0`
* 途中方向相違タスク数: `36`
* 到達可能方向数平均: `4.0`
* 複数parentタスク数: `93`
* 現行遷移構築時間: `59,918us`
* 真遷移構築時間: `59,380us`
* 現行DP時間: `5us`
* 真DP時間: `11us`
* DP時間比率: `2.2`
* 現行30,000×6概算: `75,000us`
* 真DP30,000×6概算: `165,000us`

### 考察

* 2seed合計24候補のうち21候補で真DPが改善し、悪化候補は0だった。
* 改善候補1件あたりのoutput改善は約1.95、最大改善は7だった。
* 最終方向は全候補で現行と同じだったが、途中方向はseed 0で94タスク、seed 1で36タスク異なった。
* 現行DPは局所最良方向へ逐次圧縮するため、途中方向の選択で将来の改善機会を失っていた。
* 真DP本体の時間は11〜59usで、最終候補1件への適用コストは非常に小さい。
* 30,000反復へ全面適用すると90〜285ms程度の増加が見込まれるため、現時点では全面適用しない。
* まずC探索後best候補だけを真DPで経路復元し、safe候補として追加する方針が適切。

### 判断

* 実装の正しさ: true > currentが0で、理論上の関係と一致。
* 経路復元へ進む価値: 非常に高い。
* 通常探索への適用: 現時点では行わない。
* 次TODO: 真の向き4状態DPの経路復元を追加し、C探索後best候補1件をsafe候補として比較する。

## 2026-06-XX TODO: 真の1タスク4×4固定マクロ遷移コストを比較用に追加する

### 変更内容

* 現行4×4遷移行列を維持したまま、比較用の真の1タスク4×4遷移行列を追加。
* 各start_dir / end_dirについてpickup方向4通りを評価し、`(output_cost, expanded_cost)`辞書順の最小コストを採用。
* 比較用処理は`AHC066_TRUE_TRANSITION_ANALYSIS=1`の専用分析モードだけで実行し、通常探索・候補選択・最終出力には使用しない。
* 分析対象は通常solveで選択されたB上位6。
* 現行比較用Solverと真値比較用Solverを分離し、独立したキャッシュ・統計で分析。
* 通常result JSONとは別に`TRUE_TRANSITION_ANALYSIS` prefix付き1行をstderrへ出力。
* simulator.pyは変更なし。

### 通常実行確認

* daily合計: `34,554`
* 50ケース換算: `11,518.00`
* mean: `230.36`
* median: `200.0`
* min / max: `60 / 725`
* baselineとの差: `0`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `59`

### seed 0 真の遷移行列比較

* input N / M / T: `15 / 29 / 1674`
* 分析対象: B上位6
* 比較マクロ数: `6`
* 比較タスク数: `174`
* 比較エントリ数: `81,432`
* 両方reachable: `81,432`
* currentのみreachable: `0`
* trueのみreachable: `0`
* 両方unreachable: `0`
* true < current: `9,256`
* true == current: `72,176`
* true > current: `0`
* 改善率: `11.36%`
* output improvement sum: `7,767`
* output improvement max: `2`
* output improvement average: `0.839`
* expanded improvement sum: `41,068`
* expanded improvement max: `60`
* 改善タスク数: `145/174`
* 改善行列数: `5/6`
* pickup方向相違数: `33,411`
* pickup方向変更による改善数: `9,256`
* 現行行列構築時間: `218,859us`
* 真の行列構築時間: `213,396us`
* 時間比率: `0.975`

### 考察

* pickup方向を局所最適の1方向へ固定する現行近似には、広範囲な改善余地がある。
* 比較エントリの約11.36%で真の遷移コストが改善した。
* 174タスク・マクロ組のうち145で改善があり、6マクロ中5マクロで改善した。
* trueがcurrentより悪化するケースは0で、理論上期待される関係と一致した。
* output costの1セル当たり改善は最大2だが、改善箇所が多いため順序全体での累積改善が期待できる。
* 真の行列構築時間は現行と同等であり、少なくともこのseedでは追加計算コストは問題にならなかった。
* `compared_cell_count`は単純な4×4セル数より大きいため、次TODOで実際のカウント単位を確認する。

### 判断

* 比較実装は正しく動作している可能性が高い。
* 真の順序DPへ進む価値は十分にある。
* 次TODOは、同一順序・同一固定マクロに対する真の向き4状態DP評価器の追加とする。
* 通常探索・候補復元にはまだ適用しない。
* 次段階でもsimulator.py変更・10,000 seed実行は行わない。

### seed 1 真の遷移行列比較

* input N / M / T: `13 / 11 / 3205`
* 分析対象: B上位6
* 比較マクロ数: `6`
* 比較タスク数: `66`
* 比較エントリ数: `11,880`
* 両方reachable: `11,880`
* currentのみreachable: `0`
* trueのみreachable: `0`
* 両方unreachable: `0`
* true < current: `2,373`
* true == current: `9,507`
* true > current: `0`
* 改善率: `19.97%`
* output improvement sum: `2,229`
* output improvement max: `2`
* output improvement average: `0.939`
* expanded improvement sum: `6,524`
* expanded improvement max: `20`
* 改善タスク数: `51/66`
* 改善行列数: `6/6`
* pickup方向相違数: `6,585`
* pickup方向変更による改善数: `2,373`
* 現行行列構築時間: `56,951us`
* 真の行列構築時間: `57,339us`
* 時間比率: `1.007`

## 2026-06-XX TODO: segment reverse近傍の比率を4:4:2:1で再検証する

### 変更内容

* fixed_order_searchとmacro_greedy_searchの近傍比率を、swap : insert : segment relocate : segment reverse = 4 : 4 : 2 : 1へ変更。
* reverse区間長2〜6、全DP再計算、改善時のみ受理は維持。
* 反復数、固定マクロ45候補、B上位6、macro_reselect無効設定、Solver内部seed、simulator.pyは変更なし。

### 確認結果

* daily合計: `34,556`
* 50ケース換算: `11,518.67`
* mean: `230.37`
* median: `199.5`
* min / max: `60 / 725`
* baseline `34,554`との差: `+2`
* 前回4:3:2:1版 `34,571`との差: `-15`
* 改善 / 同値 / 悪化seed: `47 / 61 / 42`
* 最大改善 / 最大悪化: `7 / 7`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `59`
* time平均: `1.0994s`
* time最大: `4.0588s`
* 内部total平均: `1,019,510us`
* fixed_order_search平均: `28,594us`
* macro_greedy_search平均: `265,997us`
* C total平均: `308,106us`

### segment reverse

#### fixed_order_search

* reverse trial: `188`
* reverse accepted: `1`
* reverse acceptance rate: `0.53%`
* reverse gain: `2`

#### macro_greedy_search

* reverse trial: `2,462,102`
* reverse accepted: `245`
* reverse acceptance rate: `0.00995%`
* reverse gain: `683`

#### 合計

* reverse trial: `2,462,290`
* reverse accepted: `246`
* reverse acceptance rate: `0.0100%`
* reverse gain: `685`
* full evaluation: `2,462,290`
* mismatch: `0`
* fallback: `0`

### 考察

* insert比率を前回より戻したことで、4:3:2:1版からdailyを15改善した。
* ただしbaselineには2届かなかった。
* reverseは246回受理されgain 685を生んだが、最終score改善にはつながらなかった。
* macro_greedy_searchでの受理率は約0.01%と低い。
* 全DP再計算方式の正しさと安全性には問題がなかった。
* 時間は短く見えたが、reverse追加による高速化とは判断しない。

### 判断

* 4:4:2:1版も採用しない。
* segment reverse近傍は撤退する。
* reverse導入前のbaseline daily `34,554`へ戻す。
* 次は真の向き4状態DPについて、現行実装の状態圧縮箇所と影響範囲を調査する。

## 2026-06-XX TODO: 固定マクロ前提探索へsegment reverse近傍を追加する

### 変更内容

* fixed_order_searchとmacro_greedy_searchへsegment reverse近傍を追加。
* reverse区間長を2〜6に限定。
* 近傍比率をswap : insert : segment relocate : segment reverse = 4 : 3 : 2 : 1へ変更。
* 改善時のみ受理し、同点は既存候補を維持。
* 反復数、固定マクロ45候補、B上位6選択、macro_reselect無効設定、Solver内部seed、simulator.pyは変更なし。
* segment reverse評価は意図的な全DP再計算で実装。
* swap・insert・segment relocateのmismatch検証・fallback基盤を維持。
* reverseのtrial、accepted、gain、full evaluation回数をresult JSONへ追加。
* reverseのmismatch・fallbackは全再計算方式のため0とした。

### 確認結果

* release build: 成功
* quick: 成功
* daily合計: `34,571`
* 50ケース換算: `11,523.67`
* mean: `230.47`
* median: `200.5`
* min / max: `60 / 724`
* baseline `34,554`との差: `+17`
* 改善 / 同値 / 悪化seed: `40 / 73 / 37`
* 最大改善 / 最大悪化: `7 / 7`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `59`
* time平均: `1.1110s`
* time最大: `4.0556s`
* 内部total平均: `1,024,650us`
* fixed_order_search平均: `27,849us`
* macro_greedy_search平均: `272,661us`
* C total平均: `315,246us`

### segment reverse

#### fixed_order_search

* reverse trial: `184`
* reverse accepted: `4`
* reverse acceptance rate: `2.17%`
* reverse gain: `9`
* full evaluation: `184`

#### macro_greedy_search

* reverse trial: `2,710,797`
* reverse accepted: `281`
* reverse acceptance rate: `0.0104%`
* reverse gain: `717`
* full evaluation: `2,710,797`

#### 合計

* reverse trial: `2,710,981`
* reverse accepted: `285`
* reverse acceptance rate: `0.0105%`
* reverse gain: `726`
* mismatch: `0`
* fallback: `0`
* full evaluation: `2,710,981`

### 考察

* segment reverseは285回受理され、gain合計726を生んだため、近傍として完全に無効ではない。
* 一方でdailyは17悪化した。
* 今回はreverse追加と同時にinsert比率を40%から30%へ減らしており、insert試行減少の損失をreverseが回収できなかった可能性がある。
* macro_greedy_searchでのreverse受理率は約0.0104%と低く、試行効率は高くない。
* 全DP再計算方式によるmismatch・fallbackは0で、安全性に問題はなかった。
* 実行時間悪化は確認されなかったが、環境揺れを含むため高速化とは判断しない。

### 判断

* 近傍比率4:3:2:1版は撤退する。
* segment reverse自体は直ちに撤退せず、元の近傍比率をほぼ維持する4:4:2:1を1回だけ検証する。
* baselineはdaily `34,554`を維持する。
* 次の4:4:2:1版でも改善しなければ、segment reverseを撤退する。
* 差分評価化やリファクタリングは現時点では行わない。

## 2026-06-XX TODO: B上位6系列のmacro_reselectを無効化する

### 変更内容

* B上位6のC探索後bestに対する固定マクロ45候補のmacro_reselectを無効化。
* C探索後bestをそのままsafe候補として最終比較へ渡す。
* macro_reselect関連関数は維持し、`ENABLE_MACRO_RESELECT`定数で再有効化可能な構造とした。
* 無効時も既存result JSON列を維持し、before scoreとafter scoreを同値、gainを0、changed・selectedをfalse、候補数と時間を0とした。
* B上位6選択、C 30,000反復、固定マクロ45候補、近傍、Solver内部seed、simulator.pyは変更なし。

### 確認結果

* release build: 成功
* quick: 成功
* daily合計: `34,554`
* 50ケース換算: `11,518.00`
* mean: `230.36`
* median: `200.0`
* min / max: `60 / 725`
* baseline `34,551`との差: `+3`
* 改善 / 同値 / 悪化seed: `0 / 148 / 2`
* 最大改善 / 最大悪化: `0 / 2`
* 悪化seed:

  * seed 69: `263 -> 265`
  * seed 145: `128 -> 129`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `59`
* time平均: `1.1809s`
* time最大: `4.1775s`
* 内部total平均: `1,078,452us`
* C total平均: `325,518us`
* macro_reselect時間: `0us`
* baselineのmacro_reselect平均: `92,924us`
* C total短縮: 約`63,849us`

### macro_reselect無効化確認

* `macro_reselect_enabled`: false
* candidate count: 0
* gain: 0
* changed: false
* selected: false
* macro_reselect時間: 0

### 考察

* macro_reselect無効化によるscore悪化はdaily合計3のみだった。
* 150 seed中148 seedは完全同値で、悪化は2 seedだけだった。
* 悪化幅は最大2であり、scoreへの影響は極めて小さい。
* macro_reselect処理約93msを完全に削除できた。
* C totalは約64ms短縮した。
* 内部totalおよびsimulator計測は今回の方が遅かったが、A・B・C探索本体も全体的に遅くなっており、並列実行環境の揺れと判断する。
* 2秒制限ぎりぎりの現状では、score 3の損失より実行時間余裕の価値が高い。

### 判断

* macro_reselect無効版を採用する。
* 新baselineをdaily `34,554`とする。
* この版を提出候補とする。
* 提出後、scoreと実行時間を確認して次方針を決める。

### 提出結果

* submit score: `12,101`
* submit time: `1,543 ms`
* rank: `323`
* relative score: `38,273,127,080`

### 前回提出との差

* submit score: `12,213 -> 12,101`
* 改善: `-112`
* submit time: `1,990 ms -> 1,543 ms`
* 短縮: `-447 ms`
* rank: `330 -> 323`
* relative score: `+102,910,779`

### 提出後判断

* 固定マクロ3候補置換とmacro_reselect無効化の組合せは、提出でもスコア改善と時間短縮の両方を確認できた。
* macro_reselect無効版を正式baselineとして採用する。
* 実行時間余裕が約450msまで拡大した。
* 今後は全余裕を使い切らず、提出時間1.7〜1.8秒程度を目安に探索強化へ再配分する。

## 2026-06-XX TODO: 固定マクロ45候補の弱候補3枠を構造化分析上位候補へ置換する

### 変更内容

* 固定マクロ候補数45を維持したまま、以下の3候補を置換。

  * `FFR` → `FFFFFFFRFF` (`F^7RFF`)
  * `FFL` → `FFFFFFFLFF` (`F^7LFF`)
  * `FFFFFFFF` → `FFFFFFFFFRFF` (`F^9RFF`)
* 新候補は削除候補と同じ定義位置へ配置し、他の42候補の相対順序を維持。
* B上位6選択、C 30,000反復探索、近傍、macro_reselect、Solver内部seed、result JSON、simulator.pyは変更なし。

### 確認結果

* `cargo build --release`: 成功
* quick: 成功
* daily合計: `34,551`
* 50ケース換算: `11,517.00`
* mean: `230.34`
* median: `200.0`
* min / max: `60 / 725`
* baseline `34,600`との差: `-49`
* 改善 / 同値 / 悪化seed: `18 / 126 / 6`
* 最大改善 / 最大悪化: `11 / 4`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* min slack: `59`
* time平均: `1.1281s`
* time最大: `3.9347s`
* safety: 問題なし

### B上位6系列

* B上位6 search候補合計:

  * baseline: `34,602`
  * 今回: `34,556`
  * 改善: `-46`
* 最終score改善: `-49`
* macro_reselect gain合計: `3`
* macro_reselect最終採用: `2/150`

### B順位別C探索後best

| B順位 | baseline | 今回 |
| --: | -------: | -: |
|   1 |       80 | 82 |
|   2 |       31 | 25 |
|   3 |       14 | 19 |
|   4 |       12 | 10 |
|   5 |        9 |  9 |
|   6 |        4 |  5 |

### 考察

* 構造化分析で選んだ3候補への置換は、B評価だけでなくC 30,000反復後の最終scoreにも改善が残った。
* dailyは49改善し、改善18 seedに対して悪化は6 seedだった。
* 最大悪化は4であり、大きな不安定化は見られなかった。
* 候補数45を維持しているため、処理量増加はない。
* 実行時間はbaselineより短かったが、候補置換だけでは本質的な高速化ではないため、環境揺れと判断する。
* macro_reselectは約93msを使用してgain 3、最終採用2件であり、依然として費用対効果が低い。

### 判断

* 3候補置換版を採用する。
* 新baselineをdaily `34,551`とする。
* 次TODOはB上位6系列のmacro_reselect無効化とする。
* 次TODOではsimulator.pyを変更せず、詳細ログ追加・10,000 seed実行も行わない。

## 2026-06-XX TODO: 構造化した固定マクロ族を列挙し10,000 seedで評価する

### 変更内容

* `F^k`, `F^kR`, `F^kL`, `F^kRF`, `F^kLF`, `F^kRFF`, `F^kLFF`の7族について、`k=2..=12`の77候補を構造的に生成。
* 通常solve完了後、SA後の通常B評価順序に対して構造化候補だけを評価する独立分析モードを追加。
* 分析評価は独立Solverで行い、通常SolverのRNG、キャッシュ、探索統計、候補選択、最終出力へ影響させない構造とした。
* 現行45候補分析とは環境変数、stderr prefix、parser、CSV、validationを分離。
* 構造化候補集合内順位と、現行45候補との重複除去和集合順位を出力。
* 現行45のbest更新、top6侵入、6位との差、押し出された既存候補を集計。
* N・M・T帯別、train・validation別のsummaryを追加。
* `MACRO_GREEDY_SEARCH_VERSION`を実際の30,000反復・近傍比率4:4:2・segment relocate長2〜4に合わせて修正。

### 追加分析モード

```text
AHC066_STRUCTURED_MACRO_ANALYSIS=1
```

```powershell
python simulator.py --analyze-structured-fixed-macros --trial 10000
```

### 追加CSV

* `structured_fixed_macro_seed_detail.csv`
* `structured_fixed_macro_candidate_summary.csv`
* `structured_fixed_macro_displacement_summary.csv`

### 確認結果

* release build: 成功
* 構造化候補数: `77`
* 現行45候補との重複: `45`
* 新規候補: `32`
* 10,000 seed完了
* detail行数: `770,000`
* seed範囲: `0..9999`
* 各seed候補数: `77`
* train seed数: `8,000`
* validation seed数: `2,000`
* resultとdetailのN・M・T: 全件一致
* structured candidate safe: `766,746/770,000`
* structured candidate unsafeまたは未完了: `3,254`
* structured candidateの`A <= T`: `770,000/770,000`
* structured candidateの`expanded <= T`: `770,000/770,000`
* 通常最終解completed: `10,000/10,000`
* 通常最終解`V == M`: `10,000/10,000`
* 通常最終解`A <= T`: `10,000/10,000`
* 通常最終解`expanded <= T`: `10,000/10,000`
* 通常最終解min slack: `5`
* score合計: `2,345,611`
* 50ケース換算: `11,728.06`
* mean: `234.56`
* median: `204.0`
* min / max: `43 / 1,007`

### 弱候補3個

| 候補         | best | top6 | validation best | validation top6 |
| ---------- | ---: | ---: | --------------: | --------------: |
| `FFL`      |    0 |    6 |               0 |               0 |
| `FFR`      |    2 |    9 |               1 |               1 |
| `FFFFFFFF` |    1 |   10 |               0 |               1 |

3候補をすべて削除した場合の10,000 seed全体の損失:

* best score合計: `+5`
* top6 score合計: `+173`
* 6位score合計: `+57`

3候補は引き続き入れ替え対象として妥当。

### 有力新候補

特に`F^kRFF`・`F^kLFF`族が強かった。

3枠入れ替えのtrain top6 score最良組合せ:

* `FFFFFFFRFF` (`F^7RFF`)
* `FFFFFFFFFRFF` (`F^9RFF`)
* `FFFFFFFLFF` (`F^7LFF`)

弱候補3個を上記3候補へ置換した場合のB評価改善:

| 指標             |    train | validation |       全体 |
| -------------- | -------: | ---------: | -------: |
| best score合計改善 |  `3,728` |      `897` |  `4,625` |
| top6 score合計改善 | `41,497` |   `10,903` | `52,400` |
| 6位score合計改善    |  `8,362` |    `2,159` | `10,521` |

trainだけでなくvalidationでも改善しており、次のC探索検証候補と判断する。

### 考察

* 現行45候補の歯抜けには、既存候補より明確に強い候補が存在した。
* 特に`F^kRFF`・`F^kLFF`族の奇数kに有力候補が集中した。
* `FFL`、`FFR`、`FFFFFFFF`の削除損失は非常に小さい。
* `F^7RFF`、`F^9RFF`、`F^7LFF`への置換はtrain・validationの両方でB top6品質を改善した。
* B評価改善がC 30,000反復後の最終scoreへ残るかは150 seedで確認する必要がある。
* 構造化候補分析用の10,000 seed結果は今後のオフライン分析に再利用し、同一候補集合での再実行は原則不要。
* 今後はsimulator.pyと詳細ログの追加を抑え、通常dailyと必要最小限の指標で評価する。

### 判断

* 現行45候補は今回の分析実装時点では変更しない。
* 次TODOは、弱候補3個を`F^7RFF`、`F^9RFF`、`F^7LFF`へ置換し、150 seedでB上位6＋C 30,000反復後の最終scoreを比較する。
* 次TODOではsimulator.pyを変更しない。
* 10,000 seed再実行は行わない。
* 文字列近傍探索は3枠入れ替えのC検証後に判断する。

## 2026-06-07 TODO: C探索対象を現行固定6からB評価上位6へ置き換える

### 変更内容

* B固定マクロ45候補の既存safe評価順位から上位6を取得。
* C探索対象を現行固定6からB上位6へ置換。
* B上位6それぞれにmacro_greedy順序生成とmacro_greedy_searchを実施。
* B上位6の探索後bestへ固定マクロ45候補のmacro_reselectを実施。
* 現行固定6と和集合の深い探索は実行しない。
* 候補数を6に維持。
* 反復数、近傍、差分評価、safe判定、最終比較は変更なし。

### 設定

* `macro_btop6_enabled = true`
* version: `b_top6_only_v1`
* 候補数: 6
* B順位:

  * score昇順
  * 同点は固定マクロ候補定義順
* `MACRO_GREEDY_SEARCH_ITER = 30000`

### 確認結果

* daily合計: `34,600`
* 50ケース換算: `11,533.33`
* 平均: `230.67`
* 中央値: `200.0`
* 最大: `730`
* 最小: `60`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* 最小slack: `61`

### 固定6版との差

* 固定6版daily: `34,916`
* B上位6版daily: `34,600`
* 改善: `-316`
* 改善seed: `81/150`
* 同値seed: `50/150`
* 悪化seed: `19/150`
* 最大改善: `14`
* 最大悪化: `5`

### 和集合版との差

* 和集合版daily: `34,584`
* B上位6版daily: `34,600`
* 差: `+16`
* B上位6版が改善: `15/150`
* 同値: `112/150`
* B上位6版が悪化: `23/150`
* 最大改善: `9`
* 最大悪化: `5`

和集合版の固定6版に対する改善332のうち、B上位6版は316を維持し、改善の95.2%を候補数6で回収した。

### 候補結果

* B上位6 search候補合計: `34,602`
* B上位6 macro_reselect候補合計: `34,601`
* 最終score合計: `34,600`
* B上位6版最終採用数: `140/150`

### B順位別best

| B順位 | best seed数 | 最終採用数 |
| --: | ---------: | ----: |
|   1 |         80 |    73 |
|   2 |         31 |    29 |
|   3 |         14 |    14 |
|   4 |         12 |    12 |
|   5 |          9 |     8 |
|   6 |          4 |     4 |

### B順位累積

* B順位1位まで: `80/150`
* B順位1〜2位: `111/150`
* B順位1〜3位: `125/150`
* B順位1〜4位: `137/150`
* B順位1〜6位: `150/150`

B順位とC探索後bestには強い相関があった。

### macro_reselect

* `M0 != M1`: `3/150`
* 改善seed: `1/150`
* gain合計: `1`
* 最大gain: `1`
* 最終採用: `1/150`
* reselect前候補合計: `34,602`
* reselect後候補合計: `34,601`

B上位6版ではmacro_reselectの効果はほぼ消失した。

### fixed-onlyだったseed

和集合版でfixed-onlyがbestだった5 seed:

| seed | 固定6 | 和集合 | B上位6 |
| ---: | --: | --: | ---: |
|   56 | 223 | 223 |  220 |
|   57 | 265 | 265 |  268 |
|   66 | 239 | 239 |  244 |
|   78 | 155 | 155 |  154 |
|  124 | 136 | 136 |  138 |

この5 seed合計では、B上位6版は固定6版より6悪化した。

### 時間

#### 内部計測

| 項目                        |        固定6版 |        和集合版 |       B上位6版 |
| ------------------------- | ----------: | ----------: | ----------: |
| total平均                   | 1,061,953us | 1,291,445us | 1,072,672us |
| C build平均                 |    44,524us |    44,671us |    42,347us |
| C search平均                |   268,226us |   272,110us |   266,241us |
| C reselect平均              |    92,208us |    95,412us |    95,210us |
| C total平均                 |   404,957us |   412,193us |   403,798us |
| fixed macro Dijkstra平均    |   746,520us |   868,976us |   752,167us |
| transition matrix build平均 |   167,627us |   255,696us |   161,680us |

候補数を6へ戻したことで、内部処理時間は固定6版とほぼ同等へ戻った。

#### simulator計測

* time平均: `1.9799s`
* time最大: `5.7278s`
* time 95%ile: `3.6294s`

内部計測との差から、simulator並列実行環境の揺れが大きいと考えられる。

### キャッシュ・遷移行列

* Dijkstra実行数合計: `348,935`
* path query合計: `2,338,092`
* cache hit合計: `1,989,157`
* cache miss合計: `348,935`
* transition matrix build数: `900`

### 考察

* C探索対象を固定6からB上位6へ置換することで、候補数6を維持しながらdailyを316改善した。
* 和集合版との差は16に留まり、和集合版の改善の95.2%を維持した。
* B順位1位が80 seedで探索後bestとなり、B評価順位はC探索後の強さをよく予測していた。
* B順位1〜4で137/150 seedのbestを占めたが、順位5〜6も13 seedでbestとなったため、現時点では上位6を維持するのが安全。
* 和集合版でfixed-onlyがbestだった5 seedでは一部損失が出たが、全体影響は小さかった。
* 固定6を保険として残すために候補数を倍増する費用対効果は低い。
* B上位6版は140/150 seedで最終採用され、現在の主力候補となった。
* B上位6探索後のmacro_reselectは1 seed、gain 1だけで、平均約95msを使用した。
* macro_reselectは次の削減候補として非常に有力。
* B上位6への完全置換は正式採用候補と判断する。
* 次はmacro_reselectを無効化し、daily悪化1程度で約95msを削減できるか確認する。

### 次の判断

* C探索対象はB上位6を採用候補とする。
* 現行固定6は深い探索対象から外す。
* 次TODOは「B上位6系列のmacro_reselectを無効化する」とする。
* macro_reselect削除後の時間余裕を、真の4方向DP、マクロ候補探索、新近傍、SAへ再配分する。

## 2026-06-07 TODO: B評価上位6マクロと現行固定6マクロの和集合をmacro_greedy_search対象として比較する

### 変更内容

* B固定マクロ45候補のsafe評価結果をscore・候補定義順で順位付け。
* B上位6を既存評価結果から取得し、45候補の再評価は行わない。
* B上位6を順位順、現行固定6を定義順に追加して重複除去。
* 現行固定6のmacro_greedy / macro_greedy_search結果は従来どおり維持。
* B上位6にだけ含まれるマクロを追加でmacro_greedy生成・深い探索。
* 固定6bestとB-only bestから和集合bestを選択。
* 和集合best順序に対して固定マクロ45候補を再選択。
* 和集合候補をsafeかつ厳密改善時のみ最終比較へ追加。
* 反復数、近傍、safe判定、既存固定6候補は変更なし。

### 候補集合

* B上位6平均数: `6.00`
* 固定6数: `6.00`
* 平均重複数: `1.58`
* 平均和集合サイズ: `10.42`
* 平均B-only数: `4.42`
* 平均fixed-only数: `4.42`
* 和集合サイズ最小 / 最大: `8 / 12`

### 探索後best由来

| origin       | seed数 | 最終採用数 |
| ------------ | ----: | ----: |
| `b_only`     |    88 |    72 |
| `fixed_only` |     5 |     0 |
| `both`       |    57 |     0 |

※`both`は既存固定6候補と同一であり、同点では既存候補を優先するため最終採用0となる。

### B順位別best

|  B順位 | best seed数 | 最終採用数 |
| ---: | ---------: | ----: |
|    1 |         79 |    35 |
|    2 |         27 |    13 |
|    3 |         14 |     6 |
|    4 |         12 |     9 |
|    5 |          8 |     4 |
|    6 |          5 |     5 |
| B上位外 |          5 |     0 |

### スコア

* daily合計: `34,584`
* 50ケース換算: `11,528.00`
* 平均: `230.56`
* 中央値: `200.0`
* 最大: `729`
* 最小: `60`
* completed: `150/150`
* 最小slack: `61`

現行固定6版との比較:

* 変更前daily: `34,916`
* 変更後daily: `34,584`
* 改善: `-332`
* 改善seed: `72/150`
* 同値seed: `78/150`
* 悪化seed: `0/150`
* 最大改善: `14`

和集合候補と固定6 C候補の直接比較:

* 和集合改善seed数: `81/150`
* gain合計: `457`
* 改善seed平均gain: `5.64`
* gain最大: `20`
* macro_union最終採用数: `72/150`

候補合計:

* 固定6 macro_greedy_search候補合計: `35,047`
* 固定6 macro_reselect候補合計: `34,987`
* 和集合候補合計: `34,590`
* 和集合再選択後候補合計: `34,590`
* 最終score合計: `34,584`

### macro_reselect

* 和集合best順序に対する再選択改善seed: `0/150`
* gain合計: `0`
* 最大gain: `0`

和集合探索では、探索時マクロが探索後順序に対しても最良となり、追加の固定マクロ再選択は改善を生まなかった。

### 時間

* union build平均: `21,916us`
* union search平均: `206,391us`
* union total平均: `228,307us`
* 内部total平均:

  * 現行固定6版: `1,061,953us`
  * 和集合版: `1,291,445us`
  * 増加: `229,492us`
* simulator time平均:

  * 現行固定6版: `1.7509s`
  * 和集合版: `2.1129s`
* simulator time最大: `5.4543s`
* simulator time 95%ile: `3.9125s`

### 低レベル時間比較

| 項目                      |    現行固定6版 |      和集合版 |          差 |
| ----------------------- | --------: | --------: | ---------: |
| fixed macro Dijkstra    | 746,520us | 868,976us | +122,456us |
| transition matrix build | 167,627us | 255,696us |  +88,069us |
| C total                 | 404,957us | 412,193us |   +7,236us |
| union追加処理               |         - | 228,307us | +228,307us |

### 考察

* B上位6と現行固定6の重複は平均1.58個であり、両者は大きく異なる候補集合だった。
* B上位6にだけ含まれるマクロが88/150 seedで探索後bestとなり、72/150 seedで最終候補を改善した。
* 固定6にだけ含まれるマクロがbestとなったのは5 seedだけで、最終改善したseedは0だった。
* B評価上位マクロをC探索対象へ利用する方針は非常に有効だった。
* B順位1位が79 seedで探索後bestとなり、B順位とC探索後の強さには強い相関があった。
* B順位1〜3で120/150 seedのbestを占め、上位少数への絞り込み余地がある。
* B順位5〜6も合計13 seedでbestとなり、9 seedで最終改善したため、完全に無視はできない。
* 和集合候補は固定6候補に対して81 seed、gain合計457改善し、最終dailyを332改善した。
* 和集合best順序への固定マクロ再選択は全seedで改善0となり、この系列では再選択処理を削減できる可能性がある。
* 一方、候補数が平均10.42個へ増えたことで内部処理時間は平均約229ms、simulator平均は約362ms増加した。
* 提出時間制限2秒に対し、このままの和集合版は提出不可能。
* 次は固定6を残した最大12候補探索ではなく、C探索対象をB上位6へ完全置換し、候補数6のままで改善を維持できるか確認する。
* 完全置換でfixed-only 5 seedの損失が小さければ、B上位6適応型を正式採用できる。
* 必要ならB上位4＋固定保険2などの混合構成を比較する。

### 次の判断

* 次TODOは「C探索対象を現行固定6からB評価上位6へ置き換える」とする。
* 候補数を6に戻し、和集合版の改善をどこまで維持できるか確認する。
* 和集合版、固定6版、B上位6版の3者でscore・時間を比較する。
* B上位6版でもmacro_reselectが改善0に近い場合は、再選択処理削減を検討する。

## 2026-06-07 TODO: A・B・Cおよび固定マクロ評価の段階別実行時間を計測する

### 変更内容

* `std::time::Instant`で主要処理の段階別時間をマイクロ秒計測。
* A系列を通常順序探索・通常候補・route_biasに分離。
* B系列を固定マクロ45候補評価・fixed_order_searchに分離。
* C系列をmacro_greedy生成・macro_greedy_search・macro_reselectに分離。
* 固定マクロDijkstra、経路復元、4×4遷移行列構築を共通累積計測。
* 探索内容、反復数、RNG系列、候補比較、stdoutは変更なし。

### 段階別時間

| 項目                      |        合計us |      平均us |    全体比率 |
| ----------------------- | ----------: | --------: | ------: |
| precompute              |     465,831 |     3,106 |   0.29% |
| A order search          |  24,083,841 |   160,559 |  15.12% |
| A normal candidate      |     737,096 |     4,914 |   0.46% |
| A route bias            |     698,195 |     4,655 |   0.44% |
| A total                 |  25,519,132 |   170,128 |  16.02% |
| B fixed macro 45        |  68,394,255 |   455,962 |  42.94% |
| B fixed order search    |   4,158,582 |    27,724 |   2.61% |
| B total                 |  72,552,837 |   483,686 |  45.55% |
| C macro greedy build    |   6,678,529 |    44,524 |   4.19% |
| C transition matrix     |  21,002,380 |   140,016 |  13.18% |
| C macro greedy search   |  40,233,908 |   268,226 |  25.26% |
| C macro reselect        |  13,831,176 |    92,208 |   8.68% |
| C total                 |  60,743,613 |   404,957 |  38.13% |
| fixed macro Dijkstra    | 111,978,020 |   746,520 |  70.30% |
| path reconstruct        |     310,089 |     2,067 |   0.19% |
| transition matrix build |  25,144,088 |   167,627 |  15.78% |
| final select            |      10,327 |        69 |   0.01% |
| total                   | 159,292,945 | 1,061,953 | 100.00% |

※fixed macro Dijkstra、path reconstruct、transition matrix buildはA・B・C内部で発生する横断的な内訳であり、A・B・C合計へ別途加算しない。

### 確認結果

* daily 150ケース完走: OK
* daily合計: `34,916`
* 50ケース換算: `11,638.67`
* 平均: `232.77`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* 最小slack: `61`
* score一致: ITER30000基準版と一致
* 出力操作列一致: 別途outファイル比較結果を記載
* time平均: `1.7509s`
* time最大: `4.5259s`
* time 95%ile: `3.2667s`
* 内部`time_total_us`平均: `1.0620s`

### 候補群の寄与

* A strict best: `1/150`
* B strict best: `16/150`
* C strict best: `122/150`
* C同点込みbest: `133/150`

各系列を除外した場合のdaily悪化:

* A除外: `+1`
* B除外: `+68`
* C除外: `+1,490`

### 考察

* 最も時間を使っているのはB系列で、全体の45.55%を占めた。
* Bのうちfixed_order_searchは2.61%にすぎず、固定マクロ45候補評価だけで42.94%を占めた。
* Bの重さは順序探索ではなく、45マクロの初期評価にある。
* C系列は全体の38.13%で、30,000反復のmacro_greedy_searchは25.26%だった。
* 6マクロ×30,000反復の深い探索より、Bの固定マクロ45候補評価の方が大きな時間を使っている。
* A系列は16.02%で、その大部分は通常順序探索15.12%だった。
* Aの通常候補生成とroute_biasは合計1%未満であり、最終候補生成部分だけを削っても時間効果は小さい。
* Aの通常順序はBの初期順序として使われるため、Bを維持する限りA order searchも必要となる。
* fixed macro Dijkstraが横断的に全体の70.30%を占め、最も大きな低レベルボトルネックだった。
* path reconstructは0.19%であり、操作列復元だけを削っても大幅高速化にはならない。
* transition matrix buildは15.78%であり、Cの探索前固定費として無視できない。
* Bは16 seedでstrict bestとなり、削除するとdailyが68悪化する一方、全体時間の45.55%を使用している。
* Bを完全に削除できれば、A order searchも含めて大きな時間をCへ再配分できる可能性がある。
* ただしBが固定マクロDijkstraキャッシュを温めている可能性があり、段階時間がそのまま削除時短縮量になるとは限らない。
* 次はBを削除したアブレーションで、実際のscore悪化と時間削減を確認する価値が高い。
* Bを維持する場合は、固定マクロ45候補評価のcost-only化または候補絞り込みが最優先となる。
* macro_reselectも全体の8.68%を使用しており、45候補評価高速化はBとCの両方へ効く可能性がある。

### 次の判断

* 次TODO候補の第1案は「B系列を無効化したアブレーションを行う」とする。
* Aの通常順序探索を残したBなし版と、A order searchも削ったC中心版を分けて比較する。
* アブレーションではscore、実時間、Dijkstra実行数、C系列時間の変化を確認する。
* Bを維持する場合の次案は「固定マクロ45候補評価をcost-only化または段階評価化する」とする。
* 空いた時間は、Cの候補マクロ拡張、予備探索＋上位集中、真の4方向DP、マクロ文字列探索へ再配分する。

## 2026-06-07 TODO: macro_greedy_searchの反復数を増やして探索深度を検証する

### 背景

固定マクロ前提の順序探索では、以下の近傍を使用している。

* swap
* insert
* segment relocate

  * 区間長2〜4
* 近傍比率:

  * swap : insert : segment relocate = `4 : 4 : 2`

向き4状態DP、固定マクロ・タスク間4×4遷移行列、swap / insert / segment relocateのprefix差分評価を導入済みであり、近傍評価自体は軽量化されている。

一方、`macro_greedy_search`の反復数は当初20回であり、十分に探索できていない可能性があった。

そこで、現在の近傍・評価関数・候補生成方法を変えず、`MACRO_GREEDY_SEARCH_ITER`だけを段階的に増やし、スコア改善曲線と実行時間を確認した。

### 共通条件

* `FIXED_ORDER_SEARCH_ITER = 20`
* macro_greedy対象マクロ: 6候補
* 近傍比率:

  * swap : insert : segment relocate = `4 : 4 : 2`
* segment relocate区間長: 2〜4
* 改善時のみ受理
* macro_greedy_search後に固定マクロ45候補を1回再選択
* Solver内部seed: 変更なし
* RNG系列・候補生成順序: 各版の反復数変更以外は維持
* 差分評価:

  * swap
  * insert
  * segment relocate
* safe判定・最終候補比較: 維持
* completed、`V == M`、`A <= T`、`expanded <= T`: 全版150/150

---

### baseline: ITER20

* `MACRO_GREEDY_SEARCH_ITER = 20`
* local daily合計: `36,178`
* local 50ケース換算: `12,059.33`
* local平均: `241.19`
* local中央値: `209.5`
* local最大: `770`
* local最小: `60`
* 最小slack: `61`
* time平均: `1.5913s`
* time最大: `4.2463s`
* time 95%ile: `2.9591s`

この版を提出し、以下の結果を得た。

* submit score: `12,705`
* submit time: `1,686 ms`
* rank: `366位`
* relative score: `36,907,935,343`

---

## ITER100

### 設定

* `MACRO_GREEDY_SEARCH_ITER = 100`

### 結果

* local daily合計: `36,059`
* local 50ケース換算: `12,019.67`
* local平均: `240.39`
* local中央値: `209.5`
* local最大: `770`
* time平均: `1.6608s`

### ITER20との差

* daily改善: `-119`
* 50ケース換算改善: `-39.66`

### 考察

* 20反復では明らかに探索不足だった。
* 反復数を5倍にしただけでdailyを119改善した。
* 実行時間増加は小さく、差分評価された探索ループ自体は全体時間の支配要因ではないことが示唆された。

---

## ITER300

### 設定

* `MACRO_GREEDY_SEARCH_ITER = 300`

### 結果

* local daily合計: `35,828`
* local 50ケース換算: `11,942.67`
* local平均: `238.85`
* local中央値: `208.0`
* local最大: `770`
* time平均: `1.6364s`
* time最大: `4.4222s`
* time 95%ile: `3.0537s`

### ITER100との差

* daily改善: `-231`
* 改善seed: `66/150`
* 同値seed: `78/150`
* 悪化seed: `6/150`
* 最大改善: `12`
* 最大悪化: `5`

### 考察

* ITER100からさらに大きく改善した。
* 悪化seedは少数あり、反復数変更により後続マクロへ渡るRNG系列も変わるため、各版は完全な包含関係ではない。
* 全体として改善傾向は非常に強い。

---

## ITER1000

### 設定

* `MACRO_GREEDY_SEARCH_ITER = 1000`

### 結果

* local daily合計: `35,463`
* local 50ケース換算: `11,821.00`
* local平均: `236.42`
* local中央値: `204.0`
* local最大: `748`
* time平均: `1.6743s`
* time最大: `4.5037s`
* time 95%ile: `3.1679s`

### ITER300との差

* daily改善: `-365`
* 改善seed: `78/150`
* 同値seed: `59/150`
* 悪化seed: `13/150`
* 最大改善: `22`
* 最大悪化: `5`

### ITER100との差

* daily改善: `-596`
* 改善seed: `98/150`
* 同値seed: `48/150`
* 悪化seed: `4/150`

### 候補内部

* macro_greedy_search候補合計: `35,646`
* macro_reselect候補合計: `35,563`
* macro_greedy_search最終採用: `105/150`
* macro_reselect最終採用: `16/150`
* macro_greedy_search gain合計: `2,292`
* improve count合計: `6,849`

### 考察

* 1000反復でも改善は継続していた。
* macro_greedy_searchは105/150 seedで最終採用され、補助候補ではなく主力候補となった。
* 反復数を大きく増やしても実行時間増加は小さく、向き4状態DP・遷移行列・差分評価の効果が確認できた。

---

## ITER3000

### 設定

* `MACRO_GREEDY_SEARCH_ITER = 3000`

### 結果

* local daily合計: `35,132`
* local 50ケース換算: `11,710.67`
* local平均: `234.21`
* local中央値: `205.5`
* local最大: `754`
* time平均: `1.5998s`
* time 95%ile: `2.9711s`

### ITER1000との差

* daily改善: `-331`
* 50ケース換算改善: `-110.33`

### 候補内部

* macro_greedy_search候補合計: `35,285`
* macro_reselect候補合計: `35,206`
* macro_greedy_search最終採用: `115/150`
* macro_reselect最終採用: `17/150`
* macro_greedy_search gain合計: `2,653`
* improve count合計: `7,988`

### 考察

* 1000から3000でも大幅な改善が続いた。
* macro_greedy_searchの最終採用数は115/150まで増加した。
* この時点でも単純山登りの探索深度は不足していた。

---

## ITER10000

### 設定

* `MACRO_GREEDY_SEARCH_ITER = 10000`

### 結果

* local daily合計: `34,961`
* local 50ケース換算: `11,653.67`
* local平均: `233.07`
* local中央値: `203.0`
* local最大: `733`
* time平均: `1.6524s`
* time 95%ile: `3.0753s`

### ITER3000との差

* daily改善: `-171`
* 改善seed: `57/150`
* 同値seed: `66/150`
* 悪化seed: `27/150`
* 最大改善: `21`
* 最大悪化: `6`

### 主な改善seed

| seed | ITER3000 | ITER10000 | 改善 |
| ---: | -------: | --------: | -: |
|  130 |      754 |       733 | 21 |
|   75 |      520 |       507 | 13 |
|   71 |      514 |       502 | 12 |
|   34 |      450 |       439 | 11 |
|   55 |      487 |       478 |  9 |
|    0 |      305 |       296 |  9 |

### 候補内部

* macro_greedy_search候補合計: `35,101`
* macro_reselect候補合計: `35,031`
* macro_greedy_search最終採用: `114/150`
* macro_reselect最終採用: `14/150`
* macro_greedy_search gain合計: `2,837`
* improve count合計: `8,722`

### 考察

* 採用seed数はほぼ飽和したが、既に採用される候補の質がさらに改善した。
* 改善効率は低下し始めたが、10000反復でもdailyを171改善した。
* 新しいseedで勝つ段階から、主力seedを深掘りする段階へ移行した。

---

## ITER30000

### 設定

* `MACRO_GREEDY_SEARCH_ITER = 30000`

### 結果

* local daily合計: `34,916`
* local 50ケース換算: `11,638.67`
* local平均: `232.77`
* local中央値: `203.0`
* local最大: `729`
* local最小: `60`
* 最小slack: `61`
* completed: `150/150`
* `V == M`: `150/150`
* `A <= T`: `150/150`
* `expanded <= T`: `150/150`
* time平均: `1.7212s`
* time 95%ile: `3.2287s`

### ITER10000との差

* daily改善: `-45`
* 50ケース換算改善: `-15.00`
* time平均増加: `+0.0688s`
* time 95%ile増加: `+0.1534s`

### 候補内部

* macro_greedy_search候補合計:

  * ITER10000: `35,101`
  * ITER30000: `35,047`
  * 改善: `-54`
* macro_reselect候補合計:

  * ITER10000: `35,031`
  * ITER30000: `34,987`
  * 改善: `-44`
* macro_greedy_search gain合計:

  * ITER10000: `2,837`
  * ITER30000: `2,891`
* improve count:

  * ITER10000: `8,722`
  * ITER30000: `8,952`
* macro_greedy_search最終採用: `114/150`
* macro_reselect最終採用: `16/150`

### 考察

* 30000反復でも改善は続いたが、10000からの追加改善はdaily 45まで縮小した。
* 単純な反復数増加による改善はかなり飽和した。
* 採用seed数は変わらず、既存採用候補の小幅な深掘りが中心だった。
* 実行時間増加に対する改善効率は低下しており、30000より先へ単純に増やす優先度は低い。
* 次は同じ近傍をさらに回すより、探索対象マクロの絞り込み、新近傍、悪化許容探索、固定マクロ自体の探索を検討する段階と判断した。

---

## 反復数別まとめ

|    反復数 |  daily |   50ケース換算 | 前段階からの改善 |  time平均 |
| -----: | -----: | --------: | -------: | ------: |
|     20 | 36,178 | 12,059.33 |        - | 1.5913s |
|    100 | 36,059 | 12,019.67 |     -119 | 1.6608s |
|    300 | 35,828 | 11,942.67 |     -231 | 1.6364s |
|  1,000 | 35,463 | 11,821.00 |     -365 | 1.6743s |
|  3,000 | 35,132 | 11,710.67 |     -331 | 1.5998s |
| 10,000 | 34,961 | 11,653.67 |     -171 | 1.6524s |
| 30,000 | 34,916 | 11,638.67 |      -45 | 1.7212s |

### ITER20からITER30000までの累計改善

* daily:

  * `36,178 -> 34,916`
  * `-1,262`
* 50ケース換算:

  * `12,059.33 -> 11,638.67`
  * `-420.66`

---

## ITER30000版の提出結果

macro_greedy_search 30000反復版を提出した。

* submit score: `12,213`
* submit time: `1,990 ms`
* rank:

  * `366位 -> 330位`
* relative score: `38,170,216,301`

### 前回提出との比較

| 指標           |     前回提出 | ITER30000提出 |      差分 |
| ------------ | -------: | ----------: | ------: |
| submit score |   12,705 |      12,213 |    -492 |
| submit time  | 1,686 ms |    1,990 ms | +304 ms |
| rank         |     366位 |        330位 |   36位上昇 |

### 提出後考察

* macro_greedy_searchを30000反復まで増やした版は、提出でも大幅に有効だった。
* 絶対スコアは12,705から12,213へ492改善した。
* 順位は366位から330位へ上昇した。
* localで確認した反復数増加の改善傾向が、暫定50ケースでも再現した。
* 一方、提出時間は1,990msであり、2秒制限に対する余裕はほぼない。
* 現行版へ追加処理をそのまま載せることは危険である。
* 今後は低寄与処理の削減、固定処理の高速化、探索対象マクロの絞り込みにより時間を確保する必要がある。

---

## 総合考察

* `MACRO_GREEDY_SEARCH_ITER = 20`は明確に少なすぎた。
* 20から30000へ増やすことでdailyを1,262改善し、現在の主力改善となった。
* 1000〜3000付近までは非常に高い改善効率があった。
* 3000〜10000でも有意な改善が続いた。
* 10000〜30000では改善が45まで縮小し、単純な反復増加は飽和し始めた。
* 6マクロ×30000反復の探索ループ自体は、反復数の大きさに比べて時間増加が小さかった。
* 向き4状態DP、4×4遷移行列、swap / insert / segment relocate差分評価によって、深い探索を現実的な時間で実行できた。
* 現在の全体時間では、近傍探索以外の固定処理が大きな割合を占めている可能性が高い。
* 次はA・B・C各系列、固定マクロ45候補評価、macro_greedy構築、遷移行列構築、macro再選択の段階別時間を計測する。
* 計測結果をもとに、A・Bの維持・削減、45候補評価のcost-only化、Cの候補拡張・上位集中探索を判断する。

## 次の判断

* 現在の採用版は`MACRO_GREEDY_SEARCH_ITER = 30000`とする。
* 単純な反復数増加は一旦停止する。
* 次TODOは「A・B・Cおよび固定マクロ評価の段階別実行時間を計測する」とする。
* 計測後、以下を優先的に検討する。

  1. Aの低寄与処理削減
  2. Bの45固定マクロ評価高速化
  3. macro_reselectの45候補評価高速化
  4. Cの6マクロ固定を予備探索＋上位集中へ変更
  5. マクロ候補文字列の局所探索
  6. 真の4方向DP
  7. biased近傍、segment reverse、best insertion
  8. 上位マクロ限定SA

## 2026-06-06 TODO: 分析ログ・検証無効化が探索結果へ影響する原因を修正する

### 変更内容

* v15実装ベースで近傍比率が`3:4:3`になっていたため、v14_12提出版の`4:4:2`へ復元。
* 差分評価の検証頻度制御に、分析用`eval_count`とは独立したserialカウンタを追加。
* serialは詳細ログ・検証設定にかかわらず常に更新。
* 詳細ログ条件内には純粋な加算・最大値更新だけを残した。
* cache path queryなど、基本キャッシュ統計と内部差分計算に使う値は常時更新。
* 差分DP、prefix構築、Candidate再構成、safe判定、accept処理は常時実行。
* result JSON列は維持し、無効化した詳細分析項目は0を出力。

### 原因

* v14_12とv15で近傍比率が異なり、生成近傍列・受理順序・最良マクロが変化していた。
* 分析用`eval_count`と検証頻度制御が結合しており、ログ無効化時の責務分離が不十分だった。
* 主な探索結果変化の原因は、近傍比率が提出版の`4:4:2`ではなく`3:4:3`になっていたことだった。

### 確認結果

* daily 150ケース完走: OK
* daily合計:

  * v14_12: 36,178
  * v15_2: 36,178
* 50ケース換算:

  * v14_12: 12,059.33
  * v15_2: 12,059.33
* 最終score一致: 150/150
* 出力操作列一致: 別途outファイル比較結果を記載
* `candidate_baseline_score`一致: 150/150
* `candidate_fixed_macro_score`一致: 150/150
* `candidate_fixed_order_score`一致: 150/150
* `candidate_macro_greedy_score`一致: 150/150
* `candidate_macro_greedy_search_score`一致: 150/150
* `candidate_macro_reselect_score`一致: 150/150
* `macro_greedy_search_best_macro`一致: 150/150
* fixed_order_search関連一致: 150/150
* macro_greedy_search関連一致: 150/150
* macro_reselect関連一致: 150/150
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61

### 実行時間比較

| 指標          |  v14_12 |   v15_2 |      変化 |
| ----------- | ------: | ------: | ------: |
| time平均      | 1.5913s | 1.7950s | 12.8%悪化 |
| time最大      | 4.2463s | 4.7005s | 10.7%悪化 |
| time 95%ile | 2.9591s | 3.5380s | 19.6%悪化 |

### 考察

* 近傍比率を`4:4:2`へ戻し、制御用serialと分析用カウンタを分離することで、v14_12との探索結果完全一致を回復した。
* 最終score、各候補score、固定マクロ、探索結果、安全性項目はすべて150/150一致した。
* 分析ログ無効化条件が通常の差分DP・prefix更新・Candidate再構成・accept処理へ影響しない構造になった。
* 詳細分析項目は0となるが、探索結果を表す基本result JSON項目は正しい値を維持した。
* 今回の実行時間はv14_12より悪化したが、探索結果・キャッシュ基本統計が一致しているため、ローカル並列実行環境の測定揺れの可能性が高い。
* 少なくとも分析ログ・サンプリング検証無効化による明確な高速化は確認できなかった。
* 提出済みの12,705版を置き換える理由はなく、再提出は行わない。
* 今回の修正は責務分離と再現性確保のバグ修正として採用する。

### 次の判断

* v15_2は探索再現性を回復した修正版として保持してよい。
* 高速化目的の診断無効化はここで打ち切る。
* 現提出ベスト12,705、1,686msを維持する。
* 次は新しいスコア改善施策へ進む。
* 実行時間余裕が小さいため、次の探索強化は既存反復数の範囲内で行う。

## 2026-06-06 TODO: 提出用に差分評価のサンプリング検証と分析専用ログを無効化する

### 変更内容

* `ENABLE_DELTA_SAMPLING_VERIFY = false`を追加。
* swap / insert / segment relocate差分評価の16回ごとの全再計算DP検証を無効化。
* `ENABLE_DETAILED_ANALYSIS_LOG = false`を追加。
* 差分評価・遷移参照・近傍別の分析専用カウンタ更新を停止。
* 既存result JSON列は維持し、無効化した詳細項目は0を出力。
* 改善候補の操作列再構成、safe判定、DPとCandidateの一致確認は維持する設計とした。
* 探索、近傍、反復数、RNG系列、候補比較を維持する意図だった。

### 確認結果

* daily合計:

  * 変更前: 36,178
  * 変更後: 36,192
  * 差分: +14悪化
* 50ケース換算:

  * 変更前: 12,059.33
  * 変更後: 12,064.00
* score一致: 113/150
* 変更後が改善: 20/150
* 同値: 113/150
* 変更後が悪化: 17/150
* 最大改善: 6
* 最大悪化: 9
* 出力操作列完全一致: 未達
* 各候補score完全一致: 未達
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61
* time平均:

  * 変更前: 1.5913s
  * 変更後: 1.6071s
* time最大:

  * 変更前: 4.2463s
  * 変更後: 4.5740s
* time 95%ile:

  * 変更前: 2.9591s
  * 変更後: 3.0257s

### 既存候補一致

* `candidate_fixed_order_score`: 131/150
* `candidate_macro_greedy_search_score`: 89/150
* `candidate_macro_reselect_score`: 85/150
* `macro_greedy_search_best_macro`: 122/150
* 最終score: 113/150

### 考察

* 検証・分析ログだけを無効化する意図だったが、探索結果と各候補scoreが変化した。
* fixed_order_search、macro_greedy_search、macro_reselectの結果が変わっており、詳細ログ無効化の条件分岐が探索処理へ影響している可能性が高い。
* segment relocate関連カウンタがすべて0になっただけでなく、swap / insertの試行・改善内容も変化した。
* Dijkstra実行数、cache miss、path queryも一部変化しており、実際に評価した順序・マクロ・候補が変化している。
* score完全一致と出力操作列完全一致を満たしていないため、純粋な提出用軽量化として採用できない。
* 実行時間も平均・最大・95%ileのすべてで悪化しており、軽量化効果は確認できなかった。
* v15は不採用とし、提出済みv14_12を安定版として維持する。

### 次の判断

* 次TODOは「分析ログ無効化が探索結果へ影響する原因を修正する」とする。
* カウンタ更新のみを条件分岐し、近傍生成・評価・受理・prefix更新・RNG呼び出しを条件の外へ出す。
* 差分サンプリング検証は、無効化前後でcurrent評価やprefix状態を変えていないか確認する。
* 修正後は、最終score、各候補score、探索関連項目、出力操作列の150/150一致を必須とする。
* 完全一致しても実行時間改善が確認できない場合は、診断無効化を撤退する。

### 近傍比率4:4:2比較

* 近傍比率をswap : insert : segment relocate = 4 : 4 : 2へ変更。
* 総探索反復数、区間長2〜4、受理条件は維持。
* daily合計: 36,178
* 50ケース換算: 12,059.33
* 平均: 241.19
* 中央値: 209.5
* 最大: 770
* 最小: 60
* completed: 150/150
* 最小slack: 61
* time平均 / 最大 / 95%ile:
  * 1.5913s / 4.2463s / 2.9591s
* segment try / improve / accept:
  * 3,989 / 486 / 247
* segment gain合計: 735
* segment mismatch / fallback: 0 / 0

#### segmentなし版との比較

* daily: 36,187 -> 36,178
* 差分: -9
* 改善seed: 18/150
* 同値seed: 116/150
* 悪化seed: 16/150
* 最大改善: 6
* 最大悪化: 5

#### 3:4:3版との比較

* daily: 36,192 -> 36,178
* 差分: -14
* time平均: 1.6051s -> 1.5913s
* time最大: 4.4558s -> 4.2463s
* time 95%ile: 3.0762s -> 2.9591s

#### 考察

* segment relocateを30%から20%へ減らすことで、既存swap / insertの探索量を戻しながら大近傍の効果を維持できた。
* segmentなし版からdailyを9改善し、現在のローカルベストを更新した。
* segment relocateは20%程度の配分が、現行HC20では適切と考えられる。
* 実行時間も3:4:3版およびsegmentなし版より改善した。
* 提出価値はあるが、実行時間制限2秒への余裕は小さい。
* 提出前に差分評価のサンプリング検証と分析専用ログを無効化する軽量化を検討する。

### 提出結果

* submit score: 12,705
* submit time: 1,686 ms
* rank: 373位 -> 366位
* relative score: 36,907,935,343
* 前回submit score: 12,794
* submit score差分: -89
* 前回submit time: 1,547 ms
* submit time差分: +139 ms

### 提出後考察

* segment relocate 20%を含む現行探索強化版は、提出でも有効だった。
* 絶対スコアは12,794から12,705へ89改善し、順位も373位から366位へ上昇した。
* local 50ケース換算12,059.33に対し、提出scoreは12,705で、改善方向は一致した。
* relative scoreは下がったが、他参加者の更新や相対評価再計算の影響があるため、絶対スコアと順位を優先して判断する。
* 実行時間は1,686msで2秒以内に収まったが、余裕は約314msと小さい。
* 現状のまま探索反復数や近傍種類を増やすのはTLEリスクが高い。
* 次は差分評価のサンプリング検証と分析専用ログを提出用に無効化し、探索結果を維持したまま実行時間余裕を確保する。

## 2026-06-06 TODO: 固定マクロ前提探索にsegment relocate近傍を導入する

### 変更内容

* fixed_order_searchとmacro_greedy_searchにsegment relocate近傍を追加。
* 連続区間長を2〜4に限定。
* 区間削除後の配列に対して挿入位置を選択。
* 近傍比率をswap : insert : segment relocate = 3 : 4 : 3へ変更。
* 総探索反復数は維持。
* 候補順序とcurrent順序の最初の差分位置からprefix DPを再計算。
* 16回に1回、差分評価と全再計算DPを比較。
* mismatch時は全再計算DPとprefix再構築へフォールバック。
* 改善時のみ受理し、既存の再構成・safe判定・一致確認を維持。

### segment relocate設定

* 区間長: 2〜4
* 近傍比率:

  * swap: 30%
  * insert: 40%
  * segment relocate: 30%
* 総探索反復数: 変更なし
* 受理条件: 厳密改善時のみ
* 適用対象:

  * fixed_order_search
  * macro_greedy_search
* 差分評価:

  * current順序と候補順序の最初の相違位置から再計算
* 検証:

  * 16回に1回、全再計算DPと比較

### 追加 result JSON

* `fixed_macro_segment_relocate_enabled`
* `fixed_macro_segment_relocate_version`
* `fixed_macro_segment_relocate_min_len`
* `fixed_macro_segment_relocate_max_len`
* `fixed_macro_segment_relocate_try_count`
* `fixed_macro_segment_relocate_improve_count`
* `fixed_macro_segment_relocate_accept_count`
* `fixed_macro_segment_relocate_gain`
* `fixed_macro_segment_relocate_max_gain`
* `fixed_macro_segment_relocate_eval_count`
* `fixed_macro_segment_relocate_recomputed_task_count`
* `fixed_macro_segment_relocate_full_task_count`
* `fixed_macro_segment_relocate_match_count`
* `fixed_macro_segment_relocate_mismatch_count`
* `fixed_macro_segment_relocate_fallback_count`
* 区間長2・3・4別try / improve / gain

### 確認結果

* daily 150ケース完走: OK
* daily合計: 36,192
* 50ケース換算: 12,064.00
* 平均: 241.28
* 中央値: 209.5
* 最大: 774
* 最小: 60
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61
* segment try: 6,008
* segment improve: 723
* segment accept: 369
* segment gain合計: 1,041
* segment最大1回gain: 16
* mismatch / fallback: 0 / 0
* time平均 / 最大 / 95%ile:

  * 1.6051s / 4.4558s / 3.0762s

### 前版とのscore比較

* 変更前daily: 36,187
* 変更後daily: 36,192
* 差分: +5
* 改善seed: 28/150
* 同値seed: 97/150
* 悪化seed: 25/150
* 最大改善: 5
* 最大悪化: 9

### segment relocate集計

* improve / try: 12.03%
* accept / try: 6.14%
* gain / try: 0.1733
* gain / accept: 2.82
* 差分評価再計算タスク: 72,885
* 全再計算相当タスク: 99,420
* 再計算削減率: 26.69%
* サンプリングmatch: 310
* mismatch: 0
* fallback: 0

### 区間長別結果

| 長さ |   try | improve | gain | improve / try | gain / try |
| -: | ----: | ------: | ---: | ------------: | ---------: |
|  2 | 1,857 |     220 |  306 |        11.85% |     0.1648 |
|  3 | 2,117 |     269 |  362 |        12.71% |     0.1710 |
|  4 | 2,034 |     234 |  373 |        11.50% |     0.1834 |

### 既存近傍の試行数変化

| 近傍                         |    変更前 |   変更後 |
| -------------------------- | -----: | ----: |
| fixed_order swap           |    757 |   591 |
| fixed_order insert         |  1,123 |   686 |
| macro_greedy_search swap   |  7,315 | 5,695 |
| macro_greedy_search insert | 10,645 | 6,860 |

### 既存近傍のgain変化

| 近傍                         |   変更前 |   変更後 |      差 |
| -------------------------- | ----: | ----: | -----: |
| fixed_order swap           |    51 |    20 |    -31 |
| fixed_order insert         |    58 |    43 |    -15 |
| macro_greedy_search swap   | 1,517 | 1,012 |   -505 |
| macro_greedy_search insert | 1,923 | 1,340 |   -583 |
| segment relocate           |     - | 1,041 | +1,041 |

### 候補別比較

| 候補                            |  変更前合計 |  変更後合計 |   差 |
| ----------------------------- | -----: | -----: | --: |
| candidate_fixed_order         | 36,405 | 36,412 |  +7 |
| candidate_macro_greedy_search | 37,524 | 37,522 |  -2 |
| candidate_macro_reselect      | 37,331 | 37,303 | -28 |
| 最終score                       | 36,187 | 36,192 |  +5 |

### 考察

* segment relocateは6,008回中723回でDP上の改善を検出し、正式受理369回、gain合計1,041となった。
* 最大1回gainは16であり、swap / insertでは得にくい大きな構造変更を実現できている。
* 区間長2〜4のすべてで改善があり、現時点では区間長を削減する根拠はない。
* 区間長3は改善頻度、区間長4はgain / tryが最も高かった。
* mismatchとfallbackは0で、segment relocate差分評価は正しく動作した。
* 一方、総反復数を維持したままsegmentへ30%割り当てたため、既存swap / insertの試行数とgainが大きく減少した。
* segment gain 1,041に対し、既存近傍gainの減少は合計1,134であり、現在の30%配分では既存近傍の機会損失を回収できなかった。
* dailyは36,187から36,192へ5悪化した。改善28 seed、悪化25 seedであり、異なる探索領域には入っているが全体としてはわずかにマイナスだった。
* macro_reselect候補は合計28改善しており、segment relocateで得た順序は別マクロへの再選択と相性がよい可能性がある。
* segment relocate自体は有望なため撤退せず、比率を30%から20%へ下げて再比較するのがよい。

### 次の判断

* segment relocate近傍は維持する。
* 次TODOは近傍比率を`swap : insert : segment relocate = 4 : 4 : 2`へ変更する。
* 総探索反復数と区間長2〜4は維持する。
* 比率調整後にdailyが改善すれば、新比率を採用する。
* 改善しない場合はsegment relocateをmacro_greedy_searchだけへ限定する案、または悪化許容SAへ進む案を検討する。

## 2026-06-06 TODO: 固定マクロ順序DPにinsert差分評価を導入する

### 変更内容

* fixed_order_searchとmacro_greedy_searchのinsert近傍にprefix差分評価を導入。
* 現行insertの`remove(from)`後に`insert(to)`する仕様を維持。
* 再計算開始位置を`min(from, to)`とし、それ以前のcurrent prefixを再利用。
* swap近傍は既存swap差分評価を維持。
* insert受理時だけcurrent順序・Candidate・DP評価・prefixを同時更新。
* 16回に1回、insert差分評価と全再計算DPを比較。
* mismatch時は全再計算DPとprefix全再構築へフォールバック。
* 探索反復数、近傍生成、RNG系列、受理条件は変更なし。

### insert差分評価設定

* `fixed_macro_insert_delta_enabled = true`
* 適用対象:

  * fixed_order_search
  * macro_greedy_search
* 再計算開始位置:

  * `min(from, to)`
* 検証:

  * 16回に1回、差分評価と全再計算DPを比較
* mismatch時:

  * 全再計算DPへフォールバック
  * prefix DPを全再構築

### 追加 result JSON

* `fixed_macro_insert_delta_enabled`
* `fixed_macro_insert_delta_version`
* `fixed_macro_insert_delta_eval_count`
* `fixed_macro_insert_delta_recomputed_task_count`
* `fixed_macro_insert_delta_full_task_count`
* `fixed_macro_insert_delta_match_count`
* `fixed_macro_insert_delta_mismatch_count`
* `fixed_macro_insert_delta_fallback_count`
* `fixed_macro_insert_delta_accept_count`

### 確認結果

* daily 150ケース完走: OK
* daily合計: 36,187
* 50ケース換算: 12,062.33
* 平均: 241.25
* 中央値: 209.5
* 最大: 765
* 最小: 60
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61
* score完全一致: 150/150
* 出力操作列完全一致: 別途outファイル比較結果を記載
* DP mismatch / fallback: 0 / 0
* swap delta mismatch / fallback: 0 / 0
* insert delta eval: 11,768
* insert recomputed task: 134,520
* insert full task: 194,316
* insert再計算削減率: 30.77%
* insert match: 667
* insert mismatch: 0
* insert fallback: 0
* insert accept: 676
* time平均: 1.6376s
* time最大: 4.6165s
* time 95%ile: 3.1464s

### insert差分評価集計

* 1 seedあたりinsert delta eval 平均/最大: 78.45 / 101
* 1 insert評価あたり再計算タスク数: 11.43
* 1 insert評価あたり全再計算タスク数: 16.51
* 削減タスク数合計: 59,796
* 再計算削減率: 30.77%

### swap・insert差分評価合計

| 近傍     |   評価回数 |  再計算タスク |  全再計算相当 |    削減率 |
| ------ | -----: | ------: | ------: | -----: |
| swap   |  8,072 |  93,492 | 133,144 | 29.78% |
| insert | 11,768 | 134,520 | 194,316 | 30.77% |
| 合計     | 19,840 | 228,012 | 327,460 | 30.37% |

### DP・遷移行列比較

| 指標                 | insert差分前 | insert差分後 |       差分 |
| ------------------ | --------: | --------: | -------: |
| 全再計算DP回数           |    13,197 |     2,096 |  -11,101 |
| 全再計算DP削減率          |         - |         - |   84.12% |
| 行列lookup数          | 1,352,260 | 1,116,104 | -236,156 |
| 行列lookup削減率        |         - |         - |   17.46% |
| 行列build数           |       951 |       951 |        0 |
| 行列entry数           | 4,921,292 | 4,921,292 |        0 |
| 行列構築path query     | 1,292,335 | 1,292,335 |        0 |
| 全path query        | 2,091,853 | 2,091,853 |        0 |
| Dijkstra実行数        |   362,082 |   362,082 |        0 |
| reconstructed path |   799,518 |   799,518 |        0 |

### 実行時間比較

| 指標          | insert差分前 | insert差分後 |      変化 |
| ----------- | --------: | --------: | ------: |
| daily合計     |    36,187 |    36,187 |    完全一致 |
| 50ケース換算     | 12,062.33 | 12,062.33 |    完全一致 |
| time平均      |   1.6106s |   1.6376s | 1.67%悪化 |
| time最大      |   4.5010s |   4.6165s | 2.57%悪化 |
| time 95%ile |   3.0327s |   3.1464s | 3.75%悪化 |

### 考察

* score、探索結果、既存候補値は変更前と完全一致した。
* insert差分評価のmismatchとfallbackはいずれも0で、`remove(from)`後に`insert(to)`する現行仕様との整合を確認できた。
* insert評価で再計算するタスク数は194,316から134,520へ減り、約30.8%削減できた。
* swapとinsertを合わせると、再計算タスク数を約30.4%削減した。
* 全再計算DP回数は13,197から2,096へ約84.1%削減した。
* 遷移行列lookup数も約17.5%削減した。
* 一方、平均・最大・95%ileの実行時間はいずれも小幅に悪化した。
* 探索反復数が20と少なく、差分評価による削減よりprefix配列管理・コピー・サンプリング検証などの固定費が大きいと考えられる。
* 遷移行列構築やDijkstra実行数は変化しておらず、現在の全体時間では近傍評価以外の比重も大きい。
* insert差分評価は現HC20の高速化にはつながらなかったが、今後探索量を増やすための正しい差分評価基盤として利用できる。
* 次は微細な高速化を続けず、segment relocateなどの区間大近傍でスコア改善を狙う。

### 次の判断

* insert差分評価は、将来の探索強化基盤として維持する。
* 次TODOは「固定マクロ前提探索にsegment relocate近傍を導入する」とする。
* 初回は区間長2〜4、改善時のみ受理、既存の総反復数を増やさない設計を優先する。
* segment relocateの寄与を確認してからsegment reverseや悪化許容SAへ進む。
* 差分評価導入版を提出候補にするかは、実行時間リスクを踏まえて別途判断する。

## 2026-06-06 TODO: 固定マクロ順序DPにswap差分評価を導入する

### 変更内容

* fixed_order_searchとmacro_greedy_searchのswap近傍にprefix差分評価を導入。
* swap位置の小さい方より前のprefixを再利用し、変更開始位置から末尾だけ再計算。
* insert近傍は従来の全再計算DPを維持。
* swap受理時だけcurrent順序・評価・prefixを同時更新。
* 16回に1回、差分評価と全再計算DPを比較。
* mismatch時は全再計算評価とprefix再構築へフォールバック。
* 既存の操作列再構成、safe判定、DP一致確認は維持。
* 探索反復数、近傍生成、RNG系列、受理条件は変更なし。

### swap差分評価設定

* `fixed_macro_swap_delta_enabled = true`
* version: `prefix_recompute_from_min_index_verify16_v1`
* 適用対象:

  * fixed_order_search
  * macro_greedy_search
* insert近傍:

  * 従来の全再計算DP
* 検証:

  * 16回に1回、swap差分評価と全再計算DPを比較
* mismatch時:

  * 全再計算DPへフォールバック
  * prefix DPを再構築

### 追加 result JSON

* `fixed_macro_swap_delta_enabled`
* `fixed_macro_swap_delta_version`
* `fixed_macro_swap_delta_eval_count`
* `fixed_macro_swap_delta_recomputed_task_count`
* `fixed_macro_swap_delta_full_task_count`
* `fixed_macro_swap_delta_match_count`
* `fixed_macro_swap_delta_mismatch_count`
* `fixed_macro_swap_delta_fallback_count`
* `fixed_macro_swap_delta_accept_count`

### 確認結果

* daily 150ケース完走: OK
* daily合計: 36,187
* 50ケース換算: 12,062.33
* 平均: 241.25
* 中央値: 209.5
* 最大: 765
* 最小: 60
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61
* score完全一致: 150/150
* 出力操作列完全一致: 別途outファイル比較結果を記載
* DP mismatch / fallback: 0 / 0
* swap delta eval: 8,072
* recomputed task: 93,492
* full task: 133,144
* 再計算削減率: 29.78%
* swap delta match: 437
* swap delta mismatch: 0
* swap delta fallback: 0
* swap delta accept: 450
* time平均: 1.6106s
* time最大: 4.5010s
* time 95%ile: 3.0327s

### 差分評価集計

* 1 seedあたりswap delta eval 平均/最大: 53.81 / 72
* 1 swap評価あたり再計算タスク数: 11.58
* 1 swap評価あたり全再計算タスク数: 16.49
* 削減タスク数合計: 39,652
* DP全再計算評価回数:

  * 変更前: 20,832
  * 変更後: 13,197
  * 削減: 7,635
  * 削減率: 36.65%

### 遷移行列・キャッシュ比較

| 指標                 |   swap差分前 |   swap差分後 |      差分 |
| ------------------ | --------: | --------: | ------: |
| 行列build数           |       951 |       951 |       0 |
| 行列reuse数           |        41 |        41 |       0 |
| 行列entry数           | 4,921,292 | 4,921,292 |       0 |
| 行列lookup数          | 1,375,332 | 1,352,260 | -23,072 |
| 行列構築path query     | 1,292,335 | 1,292,335 |       0 |
| 全path query        | 2,091,853 | 2,091,853 |       0 |
| Dijkstra実行数        |   362,082 |   362,082 |       0 |
| reconstructed path |   799,518 |   799,518 |       0 |

### 実行時間比較

| 指標          |   swap差分前 |   swap差分後 |      変化 |
| ----------- | --------: | --------: | ------: |
| daily合計     |    36,187 |    36,187 |    完全一致 |
| 50ケース換算     | 12,062.33 | 12,062.33 |    完全一致 |
| time平均      |   1.6096s |   1.6106s | 0.07%悪化 |
| time最大      |   4.4188s |   4.5010s | 1.86%悪化 |
| time 95%ile |   3.0395s |   3.0327s | 0.22%改善 |

### 考察

* score、探索結果、既存候補値は変更前と完全一致した。
* swap差分評価のmismatchとfallbackはいずれも0であり、prefix差分評価の正しさを確認できた。
* swap評価で再計算するタスク数は133,144から93,492へ減り、約29.8%削減できた。
* 全再計算DPの実行回数も20,832から13,197へ約36.7%減少した。
* 一方、遷移行列lookup数の削減は約1.7%に留まり、平均実行時間はほぼ変化しなかった。
* 遷移行列構築、insert全再計算、prefix配列管理、サンプリング検証などのコストが残っている。
* swap差分評価単体では明確な高速化にならなかったが、正しいprefix差分評価基盤を構築できた。
* 次は試行数の多いinsert近傍にも差分評価を導入し、全再計算DPの割合をさらに下げるのがよい。

### 次の判断

* swap差分評価は維持する。
* 次TODOは「固定マクロ順序DPにinsert差分評価を導入する」とする。
* insert差分評価でも完全一致とmismatch 0を最優先する。
* insertまで導入しても時間改善が出ない場合は、prefix配列コピー削減、検証頻度、遷移行列の構築範囲を再検討する。

## 2026-06-06 TODO: 固定マクロ・タスク間の4×4遷移行列を事前構築する

### 変更内容

* fixed_order_searchとmacro_greedy_search用に、固定マクロ単位の遷移行列を遅延構築。
* マクロ登録後状態から各タスクへの遷移と、タスクiからタスクjへの4×4遷移をフラット配列で保持。
* 探索中のDP評価をDijkstraキャッシュ参照から配列参照へ変更。
* 同一固定マクロの行列をfixed_order_searchとmacro_greedy_searchで再利用。
* DP一致確認、mismatch時フォールバック、最終操作列再構成は維持。
* 探索反復数、近傍、RNG系列、受理条件は変更なし。

### 遷移行列設定

* `fixed_macro_transition_matrix_enabled = true`
* version: `lazy_flat_4x4_canonical_v1`
* 構築単位: 固定マクロ
* 保持内容:

  * マクロ登録後状態から各タスクへの遷移
  * タスクiからタスクjへの開始方向4通り・終了方向4通りの遷移
* 探索中の順序評価:

  * 事前構築済みフラット配列を参照
* 最終候補:

  * 既存処理で操作列を再構成
  * 既存evaluate_candidateでsafe確認

### 追加 result JSON

* `fixed_macro_transition_matrix_enabled`
* `fixed_macro_transition_matrix_version`
* `fixed_macro_transition_matrix_build_count`
* `fixed_macro_transition_matrix_reuse_count`
* `fixed_macro_transition_matrix_entry_count`
* `fixed_macro_transition_matrix_lookup_count`
* `fixed_macro_transition_matrix_build_path_query_count`

### 確認結果

* ビルド: OK
* quick: OK
* daily 150ケース完走: OK
* daily合計: 36,187
* 50ケース換算: 12,062.33
* 平均: 241.25
* 中央値: 209.5
* 最大: 765
* 最小: 60
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61
* score完全一致: 150/150
* 出力操作列完全一致: 別途outファイル比較結果を記載
* DP mismatch: 0
* DP fallback: 0
* time平均: 1.6096s
* time最大: 4.4188s
* time 95%ile: 3.0395s

### 遷移行列集計

* 行列build数: 951
* 行列reuse数: 41
* 行列entry数: 4,921,292
* 行列lookup数: 1,375,332
* 行列構築path query: 1,292,335
* 1 seedあたりbuild数 平均: 6.34
* 1 buildあたりentry数 平均: 5,175.91
* 1 DP評価あたりlookup数: 66.02

### DP集計

* DP評価回数: 20,832
* DP検証match数: 2,118
* DP mismatch数: 0
* DP fallback数: 0
* DP transition query数: 1,292,335

### キャッシュ比較

| 指標                 |    行列化前DP |      行列化後 |       差分 |
| ------------------ | --------: | --------: | -------: |
| path query         | 1,487,184 | 2,091,853 | +604,669 |
| cache hit          | 1,193,460 | 1,729,771 | +536,311 |
| cache miss         |   293,724 |   362,082 |  +68,358 |
| Dijkstra実行数        |   293,724 |   362,082 |  +68,358 |
| reconstructed path |   799,518 |   799,518 |        0 |
| cache hit率         |    80.25% |    82.69% |  +2.44pt |
| fallback           |         0 |         0 |        0 |

### 実行時間比較

| 指標          |    行列化前DP |      行列化後 |    改善率 |
| ----------- | --------: | --------: | -----: |
| daily合計     |    36,187 |    36,187 |   完全一致 |
| 50ケース換算     | 12,062.33 | 12,062.33 |   完全一致 |
| time平均      |   1.7185s |   1.6096s | 6.3%改善 |
| time最大      |   4.2811s |   4.4188s | 3.2%悪化 |
| time 95%ile |   2.9714s |   3.0395s | 2.3%悪化 |

参考として、向き4状態DP導入前のtime平均1.6675sに対しても、行列化後は約3.5%改善した。

### 考察

* score、探索結果、候補値は変更前と完全一致した。
* DP mismatchとfallbackはいずれも0で、遷移行列化後も現行評価を維持できた。
* 探索中のDijkstraキャッシュ参照をフラット配列参照へ置き換えたことで、平均時間は1.7185sから1.6096sへ約6.3%改善した。
* 向き4状態DP導入前の1.6675sも下回り、評価分離と高速化を両立できた。
* 一方、行列構築時にタスク間遷移をまとめて計算するため、path queryは604,669、Dijkstra実行数は68,358増加した。
* 追加Dijkstraを含めても平均時間は改善しており、探索中の反復キャッシュ参照が大きなオーバーヘッドだったことが分かる。
* 最大時間と95%ileは小幅に悪化しており、タスク数が多いseedでは行列の全構築コストが重い可能性がある。
* 現在の遷移行列は、swap / insert差分評価へ進むための基盤として有効。
* 次は初回をswapに限定して差分評価を導入し、完全一致と高速化を確認してからinsertへ拡張する。

### 次の判断

* 今回の遷移行列化は採用する。
* 次TODOは「固定マクロ順序DPにswap差分評価を導入する」とする。
* swap差分評価で完全一致を確認後、insert差分評価へ進む。
* 遷移行列のentry単位遅延構築や使用ペア限定構築は、最大時間・95%ile改善の将来TODO候補として残す。

## 2026-06-06 TODO: 固定マクロ順序評価を向き4状態DPへ分離する

### 変更内容

* fixed_order_searchとmacro_greedy_searchの近傍評価を、操作列を構築しない固定マクロ順序コスト評価へ変更。
* 各移動について、既存Dijkstraキャッシュの目的位置・終了方向4通りのコストを参照。
* 出力操作数、展開後基本操作数、終了方向tie-breakを現行処理と一致させた。
* DP上で改善した近傍だけ既存処理で操作列を再構成し、evaluate_candidateでsafe確認。
* DP評価と既存評価が不一致の場合は既存評価へフォールバック。
* 探索反復数、近傍生成、RNG系列、候補生成順序、最終比較は変更なし。
* swap / insert差分評価、prefix / suffix DP、区間合成は未実装。

### DP設定

* `ENABLE_FIXED_MACRO_ORDER_DP = true`
* `FIXED_MACRO_ORDER_DP_VERSION = "full_recompute_4dir_canonical_v1"`
* 適用対象:

  * fixed_order_search
  * macro_greedy_search
* 評価方式:

  * 全タスク列を先頭から再計算
  * 各移動で終了方向4通りを比較
  * 第1比較: 出力操作数
  * 第2比較: 展開後基本操作数
  * 完全同点: 小さい方向番号
* 最終候補:

  * 既存build_fixed_macro_candidateで再構成
  * 既存evaluate_candidateでsafe確認

### 追加 result JSON

* `fixed_macro_order_dp_enabled`
* `fixed_macro_order_dp_version`
* `fixed_macro_order_dp_eval_count`
* `fixed_macro_order_dp_match_count`
* `fixed_macro_order_dp_mismatch_count`
* `fixed_macro_order_dp_fallback_count`
* `fixed_macro_order_dp_transition_query_count`

### ビルド・quick確認

* `cargo build --release` => OK
* quick seedでpanicなし => OK
* stdout提出形式 => OK
* stderr JSON => OK
* DP mismatch count: 0
* DP fallback count: 0

### daily確認

* daily 150ケース完走 => OK
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61
* daily合計: 36,187
* 50ケース換算: 12,062.33
* 平均: 241.25
* 中央値: 209.5
* 最大: 765
* 最小: 60
* time平均: 1.7185s
* time最大: 4.2811s
* time 95%ile: 2.9714s

### 変更前との完全一致

* 最終score: 150/150
* 最終出力操作列: 別途outファイル比較結果を記載
* `candidate_baseline_score`: 150/150
* `candidate_fixed_macro_score`: 150/150
* `candidate_fixed_order_score`: 150/150
* `candidate_macro_greedy_score`: 150/150
* `candidate_macro_greedy_search_score`: 150/150
* `candidate_macro_reselect_score`: 150/150
* fixed_order_search関連項目: 150/150
* macro_greedy_search関連項目: 150/150
* macro_reselect関連項目: 150/150
* 各候補completed / A / expanded / slack: 150/150
* DP mismatch合計: 0
* DP fallback合計: 0

### DP集計

* DP評価回数: 20,832
* DP遷移参照回数: 687,666
* 既存評価との検証回数: 2,118
* match数: 2,118
* mismatch数: 0
* fallback数: 0
* 1 seedあたりDP評価回数 平均/最大: 138.88 / 147
* 1 DP評価あたり遷移参照数: 33.01

### キャッシュ比較

| 指標                 |       変更前 |       変更後 |       差分 |
| ------------------ | --------: | --------: | -------: |
| path query         | 1,420,330 | 1,487,184 |  +66,854 |
| cache hit          | 1,126,606 | 1,193,460 |  +66,854 |
| cache miss         |   293,724 |   293,724 |        0 |
| Dijkstra実行数        |   293,724 |   293,724 |        0 |
| reconstructed path | 1,420,330 |   799,518 | -620,812 |
| cache hit率         |    79.32% |    80.25% |  +0.93pt |
| fallback           |         0 |         0 |        0 |

### 実行時間比較

| 指標          |       変更前 |       変更後 |   削減率 |
| ----------- | --------: | --------: | ----: |
| daily合計     |    36,187 |    36,187 |  完全一致 |
| 50ケース換算     | 12,062.33 | 12,062.33 |  完全一致 |
| time平均      |   1.6675s |   1.7185s | -3.1% |
| time最大      |   4.1535s |   4.2811s | -3.1% |
| time 95%ile |   2.9392s |   2.9714s | -1.1% |

※削減率が負であるため、実行時間は悪化した。

### 考察

* score、探索結果、候補値は変更前と完全一致した。
* DP mismatch、fallbackはいずれも0であり、現行評価と同じ結果を返す順序評価基盤を構築できた。
* DP上で改善した2,118候補だけを既存評価で再構成・検証し、すべて一致した。
* 操作列再構成数は620,812回、約43.7%削減できた。
* 一方、全再計算DPでは各近傍評価で順序全体を走査し、終了方向4通りのコストを参照するため、path queryが66,854増加した。
* cache missとDijkstra実行数は増えておらず、追加参照はすべてcache hitだった。
* 操作列復元削減の効果より、4方向DPとキャッシュ参照のオーバーヘッドが大きく、平均時間は約3.1%悪化した。
* 今回の全再計算DP単体では高速化にならなかったが、順序コスト評価と最終操作列再構成を分離できた点は、差分評価へ進む基盤として有効。
* 次は差分評価へ直接進む前に、固定マクロ・タスク間の4×4遷移行列を事前構築し、探索中のDijkstraキャッシュ照会を配列参照へ置き換えるのがよい。

### 次の判断

* 今回のDP実装は、正しさと評価分離の基盤として維持する。
* 高速化版としては現状採用根拠が弱いため、提出候補判断は行わない。
* 次TODOは「固定マクロ・タスク間の4×4遷移行列を事前構築する」とする。
* 遷移行列化で完全一致と高速化を確認した後、swap / insert差分評価へ進む。
* 真の大域4状態最適化は、現行探索結果を変更する別戦略として引き続き分離する。

## 2026-06-06 TODO: 探索後順序に対して固定マクロを再選択する

### 変更内容

* macro_greedy_searchの6マクロ中で最良となった探索後順序を保持。
* 最良順序を固定したまま、既存固定マクロ45候補を1回再評価。
* 最良マクロM1で操作列を再構成し、safe候補として既存最終比較の最後に追加。
* 同点では既存候補を優先し、厳密改善時のみ採用。
* 再選択後の2回目の順序探索、fixed_order_search起点の再選択は実施していない。
* 固定マクロDijkstra遅延キャッシュを共通利用。
* 既存RNG系列、Solver内部seed、stdout形式を維持。

### 再選択設定

* `ENABLE_MACRO_RESELECT = true`
* `macro_reselect_source = "macro_greedy_search_best"`
* 対象順序数: 1
* 再評価マクロ数: 45
* 再選択ラウンド数: 1
* 再選択後の順序探索: なし
* 採用条件:

  * safe
  * 既存最終候補よりscoreが厳密に小さい

### 追加 result JSON

* `macro_reselect_enabled`
* `macro_reselect_source`
* `macro_reselect_initial_macro`
* `macro_reselect_best_macro`
* `macro_reselect_macro_changed`
* `macro_reselect_score`
* `macro_reselect_gain`
* `macro_reselect_selected`
* `macro_reselect_candidate_count`
* `candidate_macro_reselect_score`
* `candidate_macro_reselect_completed`
* `candidate_macro_reselect_A`
* `candidate_macro_reselect_expanded`
* `candidate_macro_reselect_slack`

### 確認結果

* `cargo build --release` => OK
* quick seedでpanicなし => OK
* stdout提出形式 => OK
* stderr JSON => OK
* daily 150ケース完走 => OK
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61
* daily合計: 36,187
* 50ケース換算: 12,062.33
* 平均: 241.25
* 中央値: 209.5
* 最大: 765
* 最小: 60
* time 平均/最大/95%ile: 1.6675s / 4.1535s / 2.9392s

### 再選択効果

* `M0 != M1` seed数: 56/150
* `macro_reselect_gain > 0` seed数: 48/150
* gain合計: 193
* 改善seed平均gain: 4.02
* 最大gain: 14
* 最終採用seed数: 9/150
* M0とM1が同じseed数: 94/150
* 再選択候補がmacro_greedy_search候補と同scoreのseed数: 102/150
* 最終候補としてのgain合計: 20
* 最終候補としての最大gain: 5

### 主なM0 → M1 組み合わせ

| M0            | M1           | seed数 | gain合計 | 最終採用数 |
| ------------- | ------------ | ----: | -----: | ----: |
| `FFFFFFRF`    | `FFFFRF`     |     - |      7 |     2 |
| `FFFFFFRFF`   | `FFFFFFFRF`  |     - |     13 |     1 |
| `FFFFFFFFLFF` | `FFFFFFFFFR` |     - |      7 |     1 |
| `FFFFFFLFF`   | `FFFFLF`     |     - |      7 |     1 |
| `FFFFFFLF`    | `FFFFFFFLF`  |     - |      4 |     1 |
| `FFFFFFLF`    | `FFFFFFRF`   |     - |      3 |     1 |
| `FFFFFFRFF`   | `FFFFRFF`    |     - |      3 |     1 |
| `FFFFFFLF`    | `FFFFFFFRF`  |     - |      2 |     1 |

### 再選択後マクロ分布

| macro        | 最良seed数 | 改善seed数 | 最終採用数 | gain合計 |
| ------------ | ------: | ------: | ----: | -----: |
| `FFFFFFFRF`  |       6 |       5 |     2 |     35 |
| `FFFFFRF`    |       3 |       3 |     2 |     12 |
| `FFFFFFFFFR` |       2 |       2 |     1 |      9 |
| `FFFFFFLFF`  |      19 |       4 |     1 |      8 |
| `FFFFLF`     |       1 |       1 |     1 |      7 |
| `FFFFRFF`    |       2 |       2 |     1 |      6 |
| `FFFFFFFLF`  |       4 |       3 |     1 |      5 |

### 改善が大きいseed

| seed | search score | reselect score | gain | M0            | M1            | 最終採用  |
| ---: | -----------: | -------------: | ---: | ------------- | ------------- | ----- |
|   42 |          233 |            219 |   14 | `FFFFFFRFF`   | `FFFFFFFFLFF` | false |
|   90 |          343 |            329 |   14 | `FFFFFFFFRFF` | `FFFFLFF`     | false |
|  100 |          173 |            160 |   13 | `FFFFFFRFF`   | `FFFFFFFRF`   | true  |
|   40 |          207 |            198 |    9 | `FFFFFFLF`    | `FFFFFFFFLF`  | false |
|   97 |          278 |            270 |    8 | `FFFFFFFFRFF` | `FFFFFFFRF`   | false |
|   67 |          266 |            258 |    8 | `FFFFFFFFRFF` | `FFFFFFFRF`   | false |
|  101 |          105 |             98 |    7 | `FFFFFFLFF`   | `FFFFLF`      | true  |
|  108 |          113 |            106 |    7 | `FFFFFFFFLFF` | `FFFFFFFFFR`  | true  |

### キャッシュ・実行時間

* path query合計: 1,420,330
* cache hit合計: 1,126,606
* cache miss合計: 293,724
* Dijkstra実行数: 293,724
* cache hit率: 79.32%
* fallback: 0
* 変更前time平均: 1.5843s
* 変更後time平均: 1.6675s
* 変更前time最大: 4.1076s
* 変更後time最大: 4.1535s
* 変更前time 95%ile: 2.4854s
* 変更後time 95%ile: 2.9392s
* path query増加: 217,710
* Dijkstra実行数増加: 51,713

### 既存候補完全一致

* `candidate_baseline_score`: 150/150
* `candidate_fixed_macro_score`: 150/150
* `candidate_fixed_order_score`: 150/150
* `candidate_macro_greedy_score`: 150/150
* `candidate_macro_greedy_search_score`: 150/150
* `macro_greedy_best_macro`: 150/150
* `macro_greedy_search_best_macro`: 150/150
* macro_greedy_search関連項目: 150/150
* fixed_order_search関連項目: 150/150
* 最終score改善seed: 9/150
* 最終score同値seed: 141/150
* 最終score悪化seed: 0/150

### 比較

| 指標          | macro_greedy_search |  macro再選択 |
| ----------- | ------------------: | --------: |
| daily合計     |              36,207 |    36,187 |
| 50ケース換算     |           12,069.00 | 12,062.33 |
| 最終改善seed    |                   - |     9/150 |
| 最終gain合計    |                   - |        20 |
| time平均      |             1.5843s |   1.6675s |
| time最大      |             4.1076s |   4.1535s |
| time 95%ile |             2.4854s |   2.9392s |
| path query  |           1,202,620 | 1,420,330 |
| Dijkstra実行数 |             242,011 |   293,724 |
| cache hit率  |              79.88% |    79.32% |

### 考察

* 探索後順序に対する固定マクロ再選択は有効だった。
* 56/150 seedで探索時マクロM0と再選択後マクロM1が異なり、順序変更後に最適マクロが変わる仮説を確認できた。
* 48/150 seedでmacro_greedy_search候補自体は改善し、候補内gain合計は193、最大gainは14だった。
* 一方、既存の他候補が既に強いため、最終採用は9/150 seed、daily改善は20に留まった。
* 長い6マクロは順序生成・探索の誘導には有効だが、探索後順序の最終圧縮では短いマクロや別系統のマクロが最良になる場合がある。
* 再選択によりDijkstra実行数が51,713回増え、平均時間は約5%、95%ileは約18%悪化した。
* 改善方向は正しいが、現状の全45候補再評価は費用対効果が高いとはいえない。
* fixed_order_search起点への単純拡張や複数回交互最適化は、現時点では実行時間リスクに対して改善期待が小さい。
* 次は向き4状態DPによる順序評価の分離・高速化を優先し、その後に再選択や交互最適化を安価に広げるのがよい。

### 次の判断

* 今回のmacro_reselect候補はdailyを悪化なしで20改善しているため、ローカルベストとして維持してよい。
* ただし、次TODOはfixed_order_search後順序への再選択ではなく、既存予定どおり「固定マクロ順序評価を向き4状態DPへ分離する」を優先する。
* DP高速化後に、fixed_order_search起点の再選択、全6探索後順序の再評価、複数回交互最適化を再検討する。

## 2026-06-06 TODO: macro_greedy順序に固定マクロ前提探索を適用する

### 変更内容

* macro_greedy対象6マクロそれぞれの貪欲順序を初期解として保持。
* 各マクロについて、同じ固定マクロを評価関数にしたswap / insert山登りを20反復実行。
* 改善時のみ受理し、6マクロの探索後候補中の最良を `macro_greedy_search` 候補として追加。
* 既存fixed_order_searchとswap / insert近傍生成処理を共通化。
* 新探索は既存RNGのcloneを使い、既存候補の乱数系列を維持。
* 固定マクロDijkstra遅延キャッシュを探索中も共通利用。
* 最終候補比較ではmacro_greedyの後に追加し、厳密改善時のみ採用。

### 探索設定

* `ENABLE_MACRO_GREEDY_SEARCH = true`
* `MACRO_GREEDY_SEARCH_ITER = 20`
* `MACRO_GREEDY_SEARCH_VERSION = "hc20_swap4_insert6_v1"`
* swap / insert比率: 4:6
* 受理条件:

  * `eval.safe`
  * `eval.score < current_eval.score`
* 対象マクロ数: 6
* 最大近傍評価数: 120

### 追加 result JSON

* `macro_greedy_search_enabled`
* `macro_greedy_search_version`
* `macro_greedy_search_iter`
* `macro_greedy_search_selected`
* `macro_greedy_search_best_macro`
* `macro_greedy_search_score`
* `macro_greedy_search_gain`
* `macro_greedy_search_improve_count`
* `candidate_macro_greedy_search_score`
* `candidate_macro_greedy_search_completed`
* `candidate_macro_greedy_search_A`
* `candidate_macro_greedy_search_expanded`
* `candidate_macro_greedy_search_slack`
* `macro_greedy_search_swap_try_count`
* `macro_greedy_search_insert_try_count`
* `macro_greedy_search_swap_improve_count`
* `macro_greedy_search_insert_improve_count`
* `macro_greedy_search_swap_gain`
* `macro_greedy_search_insert_gain`
* `macro_greedy_search_swap_max_gain`
* `macro_greedy_search_insert_max_gain`
* `macro_greedy_search_improved_macro_count`
* `macro_greedy_search_best_initial_score`
* `macro_greedy_search_best_final_score`
* `macro_greedy_search_best_order_diff_count`
* `macro_greedy_search_best_macro_use_count`

### 確認結果

* `cargo build --release` => OK
* quick seedでpanicなし => OK
* stdout提出形式 => OK
* stderr JSON => OK
* daily 150ケース完走 => OK
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61
* daily合計: 36,207
* 50ケース換算: 12,069.00
* 平均: 241.38
* 中央値: 209.5
* 最大: 765
* 最小: 60
* macro_greedy_search採用seed数: 20/150
* 最終候補としてのgain 合計/平均/最大: 59 / 2.95 / 9
* macro_greedyに対するsearch gain 合計/平均/最大: 414 / 2.76 / 19
* improve count 合計/平均/最大: 1,078 / 7.19 / 22
* improved macro count 合計/平均/最大: 608 / 4.05 / 6
* swap try: 7,315
* insert try: 10,645
* swap improve: 429
* insert improve: 649
* swap gain: 1,517
* insert gain: 1,923
* time 平均/最大/95%ile: 1.5843s / 4.1076s / 2.4854s
* cache path query: 1,202,620
* cache hit: 960,609
* cache miss: 242,011
* Dijkstra実行数: 242,011
* cache hit率: 79.88%
* fallback: 0

### 既存候補完全一致

* `candidate_baseline_score`: 150/150
* `candidate_fixed_macro_score`: 150/150
* `candidate_fixed_order_score`: 150/150
* `candidate_macro_greedy_score`: 150/150
* `macro_greedy_best_macro`: 150/150
* `macro_greedy_order_diff_count`: 150/150
* fixed_order_search関連項目: 150/150
* 最終score悪化seed: 0/150

### 比較

| 指標                            | cache導入後macro_greedy | macro_greedy_search追加 |
| ----------------------------- | -------------------: | --------------------: |
| daily合計                       |               36,266 |                36,207 |
| 50ケース換算                       |            12,088.67 |             12,069.00 |
| macro_greedy_search採用数        |                    - |                20/150 |
| 最終gain合計                      |                    - |                    59 |
| macro_greedyに対するsearch gain合計 |                    - |                   414 |
| time平均                        |              1.5790s |               1.5843s |
| time最大                        |              3.8569s |               4.1076s |
| time 95%ile                   |              2.6795s |               2.4854s |
| Dijkstra実行数                   |              238,862 |               242,011 |
| cache hit率                    |               61.65% |                79.88% |

### 近傍別集計

| 指標             |   swap | insert |
| -------------- | -----: | -----: |
| try            |  7,315 | 10,645 |
| improve        |    429 |    649 |
| gain           |  1,517 |  1,923 |
| improve / try  |  5.86% |  6.10% |
| gain / try     | 0.2074 | 0.1806 |
| gain / improve |   3.54 |   2.96 |

### マクロ分布

| macro         | 探索後最良seed数 | 最終採用seed数 | 最終gain合計 |
| ------------- | ---------: | --------: | -------: |
| `FFFFFFFFLFF` |         23 |         3 |       12 |
| `FFFFFFRFF`   |         28 |         4 |       12 |
| `FFFFFFFFRFF` |         31 |         2 |        7 |
| `FFFFFFLFF`   |         22 |         5 |       14 |
| `FFFFFFRF`    |         18 |         1 |        1 |
| `FFFFFFLF`    |         28 |         5 |       13 |

### 考察

* macro_greedy順序への固定マクロ前提探索は有効だった。
* dailyは36,266から36,207へ59改善し、20/150 seedで最終採用された。
* macro_greedy候補自身に対しては、search gain合計414の改善が得られた。
* 1 seed平均で6マクロ中約4マクロが20反復だけで改善している。
* macro_greedy順序は良い初期解だが、swap / insert近傍に対して局所最適ではない。
* swapは改善1回あたりgainが大きく、insertは改善頻度がやや高い。両方とも有効。
* 特定マクロだけに改善が集中しておらず、現時点では対象6マクロを維持する。
* path queryは約58万増えたが、Dijkstra実行数の増加は3,149回に留まり、キャッシュが追加探索をほぼ吸収した。
* 平均時間はほぼ維持できており、キャッシュは探索強化基盤として有効。
* seed 50と149では試行数が100であり、他seedの120と異なるため、1マクロ分が探索対象外になった理由を確認する。
* 次は探索後順序に対して固定マクロ候補を再評価し、順序とマクロの片方向最適化を解消する。

## 2026-06-06 TODO: 固定マクロごとの状態間最短路を前計算する

### 変更内容

* 固定マクロ用Dijkstraを `(macro, start_state)` 単位で遅延キャッシュ。
* Dijkstraの全状態distと親状態・親操作を保存し、目的位置ごとに経路を復元。
* 固定マクロ45候補、macro_greedy、fixed_order_searchで共通キャッシュを利用。
* 既存のコスト比較、遷移順、親更新、目的方向tie-break、操作列復元を維持。
* 探索ロジック、候補セット、safe判定、Solver内部seed、stdout形式は変更なし。

### キャッシュ設計

* 方式: 開始状態ごとの遅延Dijkstraキャッシュ
* バージョン: `lazy_start_state_v1`
* キー:

  * 固定マクロ識別値
  * `start_state = position * 4 + direction`
* 値:

  * 全状態への `(output_cost, expanded_cost)`
  * 親状態
  * 親操作
* ライフサイクル:

  * 入力1ケース内のみ
  * seed間共有なし

### 追加 result JSON

* `fixed_macro_cache_enabled`
* `fixed_macro_cache_version`
* `fixed_macro_cache_macro_count`
* `fixed_macro_cache_dijkstra_run_count`
* `fixed_macro_cache_hit_count`
* `fixed_macro_cache_miss_count`
* `fixed_macro_cache_start_state_count`
* `fixed_macro_cache_path_query_count`
* `fixed_macro_cache_reconstructed_path_count`
* `fixed_macro_cache_fallback_count`
* `fixed_macro_cache_total_state_count`
* `fixed_macro_cache_peak_entries`

### 完全一致確認

* `cargo build --release` => OK
* quick seedでpanicなし => OK
* stdout提出形式 => OK
* stderr JSON => OK
* daily 150ケース完走 => OK
* daily合計: 36,266
* 変更前 `36,266` と一致 => 一致
* seed別score一致: 150/150
* macro_greedy_selected一致: 150/150
* macro_greedy_best_macro一致: 150/150
* candidate_macro_greedy_score一致: 150/150
* fixed_order_search_selected一致: 150/150
* fixed_order_search_gain一致: 150/150
* expanded一致: 150/150
* slack一致: 150/150
* macro_greedyのP使用数一致: 150/150
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61
* 出力操作列一致: 人間によるoutファイル比較結果を記載

### キャッシュ集計

* path query合計: 622,860
* Dijkstra実行合計: 238,862
* cache hit合計: 383,998
* cache miss合計: 238,862
* cache hit率: 61.65%
* unique start state合計: 238,862
* reconstructed path合計: 622,860
* fallback合計: 0
* peak entries最大: 4,013
* cache macro count平均/最大: 45.0 / 45

### 実行時間比較

| 指標              |    キャッシュ前 |    キャッシュ後 |
| --------------- | --------: | --------: |
| daily 合計        |    36,266 |    36,266 |
| 50ケース換算         | 12,088.67 | 12,088.67 |
| seed別score一致    |         - |   150/150 |
| macro_greedy採用数 |        23 |        23 |
| time 平均         |   2.1624s |   1.5790s |
| time 最大         |   7.6918s |   3.8569s |
| time 95%ile     |   4.8749s |   2.6795s |
| 平均時間改善率         |         - |     27.0% |
| 最大時間改善率         |         - |     49.9% |
| 95%ile改善率       |         - |     45.0% |
| Dijkstra実行回数    |       未計測 |   238,862 |
| cache hit数      |         - |   383,998 |
| cache miss数     |         - |   238,862 |
| fallback数       |         - |         0 |

### 整合確認

* `hit + miss = path_query` => 383,998 + 238,862 = 622,860
* `Dijkstra実行数 = miss数` => 238,862 = 238,862
* `start_state_count = miss数` => 238,862 = 238,862
* `fallback = 0` => 成立
* `reconstructed_path_count = path_query` => 622,860 = 622,860

### 考察

* score、探索結果、展開長、安全性を維持したまま実行時間を大幅に改善できた。
* 平均時間は約27%、最大時間は約50%、95%ileは約45%短縮した。
* cache hit率は61.65%で、固定マクロDijkstraの重複実行が大きなボトルネックだったことを確認した。
* 遅延キャッシュ方式は既存tie-breakと操作列復元を維持しやすく、安全な高速化として有効だった。
* 一方、キャッシュ後もDijkstra実行は1 seed平均約1,592回、最大4,013回残っている。
* 今後さらに探索量を増やす場合は、全開始状態前計算、目的位置ごとの逆向き最短路、向き4状態DP、差分評価を検討する。
* このキャッシュを固定マクロ前提SA・大近傍・交互最適化の共通基盤として採用する。
* 次はmacro_greedy順序を起点とした固定マクロ前提探索を追加し、貪欲初期解からの改善余地を確認する。

## 2026-06-06 TODO: 固定マクロ前提で初期タスク順序を生成する

### 変更内容

* 固定マクロ登録後の状態から、`F/R/L/P` 出力コストで貪欲タスク順序を生成する `macro_greedy` 候補を追加。
* 対象マクロは現在の45候補から採用実績の強い6候補に限定。
* 各対象マクロについて、生成順序を同じ固定マクロで操作列化し、safe候補の最良を選択。
* 既存の baseline / fixed_macro / fixed_order_search 比較後に追加し、厳密改善時だけ採用。
* 通常探索、fixed_order_search、固定マクロ45候補、Solver内部seedは変更なし。

### 対象マクロ

* `FFFFFFFFLFF`
* `FFFFFFRFF`
* `FFFFFFFFRFF`
* `FFFFFFLFF`
* `FFFFFFRF`
* `FFFFFFLF`

### 候補セット

* `ENABLE_MACRO_GREEDY_ORDER = true`
* `MACRO_GREEDY_CANDIDATE_SET_VERSION = "top6_v1"`
* 候補数: 6

### 貪欲評価

* 主評価: pickup経路出力長 + `S` + delivery経路出力長 + `S`
* 第2評価: 展開後基本操作数
* 最終tie-break: task ID
* 開始状態: `M + macro + M` 実行後の位置・向き
* 経路生成: 既存の固定マクロ用 `F/R/L/P` Dijkstra

### 追加 result JSON

* `macro_greedy_enabled`
* `macro_greedy_candidate_count`
* `macro_greedy_candidate_set_version`
* `macro_greedy_selected`
* `macro_greedy_best_macro`
* `macro_greedy_score`
* `macro_greedy_gain`
* `candidate_macro_greedy_score`
* `candidate_macro_greedy_completed`
* `candidate_macro_greedy_A`
* `candidate_macro_greedy_expanded`
* `candidate_macro_greedy_slack`
* `macro_greedy_order_diff_count`
* `macro_greedy_order_same_position_count`
* `macro_greedy_best_macro_use_count`
* `macro_greedy_best_macro_def_len`
* `macro_greedy_best_expanded`
* `macro_greedy_best_slack`

### 確認結果

* `cargo build --release` => OK
* quick seedでpanicなし => OK
* stderr JSON => OK
* stdoutが提出用操作列のみ => OK
* `python .\simulator.py` => OK
* daily 合計: 36,266
* 50ケース換算: 12,088.67
* 平均: 241.77
* 中央値: 209.5
* 最大: 765
* 最小: 60
* completed: 150/150
* `V == M`: 150/150
* `A <= T`: 150/150
* `expanded <= T`: 150/150
* 最小slack: 61
* macro_greedy採用seed数: 23/150
* macro_greedy採用gain 合計/平均/最大: 138 / 6.00 / 19
* `macro_greedy_gain` 全seed合計/平均/最大/最小: -1,424 / -9.49 / 19 / -47
* 順序差 平均/最大: 14.73 / 38
* `P`使用数 平均/最大: 66.84 / 227
* 実行時間 平均/最大/95パーセンタイル: 2.1624s / 7.6918s / 4.8749s

### 比較

| 指標                   |   現行条件付き版 |    ITER20 | macro_greedy追加版 |
| -------------------- | --------: | --------: | --------------: |
| daily 合計             |    36,404 |    36,366 |          36,266 |
| 50ケース換算              | 12,134.67 | 12,122.00 |       12,088.67 |
| macro_greedy採用数      |         - |         - |          23/150 |
| macro_greedy採用gain合計 |         - |         - |             138 |
| time 平均              | 1.4064s前後 |   1.3958s |         2.1624s |
| time 最大              | 3.7040s前後 |   3.6319s |         7.6918s |
| time 95%ile          | 2.6711s前後 |   2.5165s |         4.8749s |

### マクロ分布

| macro         | 最良seed数 | 採用seed数 | 採用gain合計 |
| ------------- | ------: | ------: | -------: |
| `FFFFFFFFLFF` |      23 |       1 |        6 |
| `FFFFFFRFF`   |      25 |       5 |       21 |
| `FFFFFFFFRFF` |      31 |       6 |       65 |
| `FFFFFFLFF`   |      20 |       4 |       12 |
| `FFFFFFRF`    |      25 |       2 |        6 |
| `FFFFFFLF`    |      26 |       5 |       28 |

### 改善が大きいseed

| seed | 既存最良 | macro_greedy | gain | macro         | 順序差 | P使用数 |
| ---: | ---: | -----------: | ---: | ------------- | --: | ---: |
|    0 |  338 |          319 |   19 | `FFFFFFFFRFF` |  26 |   81 |
|   68 |  336 |          317 |   19 | `FFFFFFFFRFF` |  26 |   75 |
|  143 |  275 |          260 |   15 | `FFFFFFRFF`   |  23 |   67 |
|   72 |  304 |          291 |   13 | `FFFFFFFFRFF` |  19 |   67 |
|  129 |  265 |          257 |    8 | `FFFFFFLF`    |  23 |   61 |
|   24 |  256 |          248 |    8 | `FFFFFFFFRFF` |  22 |   54 |
|   59 |  285 |          278 |    7 | `FFFFFFLF`    |  21 |   74 |
|  149 |   79 |           73 |    6 | `FFFFFFLFF`   |   5 |   15 |
|   95 |  208 |          203 |    5 | `FFFFFFFFRFF` |  13 |   39 |
|   61 |  229 |          224 |    5 | `FFFFFFLFF`   |  20 |   50 |

### 考察

* macro_greedy候補は23/150 seedで採用され、dailyを現行条件付き版から138改善した。
* ITER20版と比較しても100改善しており、固定マクロ前提の初期順序生成は有効だった。
* 通常距離ベースの順序と固定マクロ適用後に良い順序には明確なずれがある。
* 採用seedの平均gainは6.00、最大gainは19で、単なる微小改善ではない。
* 順序差は平均14.73、最大38であり、macro_greedyは既存順序とは異なる探索領域に入っている。
* 6候補すべてで採用seedが存在した。
* 特に `FFFFFFFFRFF`, `FFFFFFLF`, `FFFFFFRFF` の寄与が大きい。
* 一方、実行時間は平均2.16s、最大7.69s、95%ile 4.87sまで悪化した。
* 現状のままでは提出不可であり、候補数追加や順序探索強化には進めない。
* 次は固定マクロごとの状態間最短路を前計算し、貪欲順序生成中の反復Dijkstraを削減する。
* 高速化後、macro_greedy順序への固定マクロ前提探索、順序とマクロの交互最適化、SA・大近傍へ進む。

## 2026-06-06 TODO: 固定マクロ前提探索の近傍寄与を分析する

### 変更内容

* fixed_order_search の各反復について、swap / insert の試行数を記録。
* 改善受理数、accept数、gain合計、1回最大gain、最後に改善した近傍種別を記録。
* 近傍生成確率、生成方法、受理条件、反復数、条件付き実行ゲート、候補比較は変更なし。
* 追加の乱数呼び出し、候補生成、候補評価は行わない。
* stdout は採用候補の操作列のみを維持。

### 追加 result JSON

* `fixed_order_swap_try_count`
* `fixed_order_insert_try_count`
* `fixed_order_swap_improve_count`
* `fixed_order_insert_improve_count`
* `fixed_order_swap_gain`
* `fixed_order_insert_gain`
* `fixed_order_swap_accept_count`
* `fixed_order_insert_accept_count`
* `fixed_order_swap_max_gain`
* `fixed_order_insert_max_gain`
* `fixed_order_last_improve_neighbor`

### カウント定義

* try:

  * 近傍を生成し、fixed macro候補を構築・評価した回数。
  * 現在の実装では無効近傍の事前除外はなく、探索実行seedでは swap_try + insert_try = 20。
* improve:

  * `eval.safe && eval.score < best_eval.score` を満たして受理された回数。
* gain:

  * 各改善受理時の `受理前score - 受理後score` の合計。
* accept:

  * 現在は改善時のみ受理するため improve と一致。
* max_gain:

  * 1回の受理で得られた最大gain。
* last_improve_neighbor:

  * `"swap"`, `"insert"`, `"none"` のいずれか。

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* stdout が提出用操作列のみ => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 36,404
* 50ケース換算: 12,134.67
* 平均スコア: 242.69
* 中央値: 209.5
* 最大スコア: 765
* 最小スコア: 60
* ログ追加前とのseed別score一致: 150/150
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 45
* fixed_order_search 実行seed数: 94/150
* skip seed数: 56/150
* selected seed数: 41/150
* 実行時間 平均/最大/95パーセンタイル: 1.4515s / 3.7906s / 2.6979s

### 近傍別集計

| 指標             |   swap | insert |
| -------------- | -----: | -----: |
| try数           |    757 |  1,123 |
| improve数       |     21 |     27 |
| accept数        |     21 |     27 |
| gain合計         |     51 |     58 |
| 最大1回gain       |     10 |      4 |
| improve / try  |  2.77% |  2.40% |
| gain / try     | 0.0674 | 0.0516 |
| gain / improve |   2.43 |   2.15 |

### 最後に改善した近傍種別

| 近傍     | seed数 |
| ------ | ----: |
| swap   |    18 |
| insert |    23 |
| none   |   109 |

### 整合確認

* `swap_try + insert_try = 実際の評価近傍数` => 1,880 = 1,880
* 探索実行seedで `swap_try + insert_try = 20` => 94/94
* `swap_improve + insert_improve = fixed_order_search_improve_count` => 21 + 27 = 48
* `swap_accept = swap_improve` => 一致
* `insert_accept = insert_improve` => 一致
* `swap_gain + insert_gain` と探索開始・終了score差の一致 => 51 + 58 = 109
* `swap_gain + insert_gain` と既存 `fixed_order_search_gain` の差異 => 差異なし

### 考察

* swap は insert より試行あたりの改善効率が高かった。
* improve / try は swap 2.77%、insert 2.40%。
* gain / try は swap 0.0674、insert 0.0516で、swapが約30%高い。
* gain / improve も swap 2.43、insert 2.15で、swapがやや高い。
* 最大1回gainは swap 10、insert 4で、大きな改善はswapから出ている。
* 一方でinsertも改善27回、gain合計58であり、総gainの半分以上を担っている。
* insertを削除してswapだけにする根拠はない。
* 両近傍には異なる役割があり、混合は維持すべき。
* 次は swap / insert 比率を現在の4:6から5:5へ変更し、同じITER20でスコアと時間を比較するのがよい。
* 5:5が有効なら、次に6:4を比較する。

## 2026-06-04 TODO: 固定マクロ前提探索を効きそうなケースに限定して軽量化する

### 変更内容

* fixed_order_search の実行前に、固定マクロ候補の強さによるゲートを追加。
* 条件は `candidate_fixed_macro_score >= 180 || fixed_macro_selected_gain >= 40` 相当。
* `FIXED_ORDER_SEARCH_ITER = 20`、safe 候補比較、stdout 提出形式、Solver内部seedは維持。
* 条件未達の場合は fixed_order_search をスキップし、既存の fixed_macro 候補をそのまま使用。
* result JSON に fixed_order_search の skip / condition / run flag を追加。

### 追加 result JSON

* `fixed_order_search_skipped`
* `fixed_order_search_skip_reason`
* `fixed_order_search_condition_fixed_score`
* `fixed_order_search_condition_fixed_gain`
* `fixed_order_search_run_count_flag`
* `fixed_order_search_condition_passed`
* `fixed_order_search_gate_version`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 36,404
* 50ケース換算: 12,134.67
* 平均スコア: 242.69
* 中央値: 209.5
* 最大スコア: 765
* 最小スコア: 60
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 45
* fixed_order_search 実行 seed 数: 94/150
* fixed_order_search skip seed 数: 56/150
* fixed_order_search selected seed 数: 41/150
* fixed_order_search_improve_count 合計/平均/最大: 48 / 0.32 / 3
* fixed_order_search_gain 合計/平均/最大: 109 / 0.73 / 10
* `candidate_fixed_macro_score` 合計: 36,514
* `candidate_fixed_order_score` 合計: 36,405
* 採用後 score 合計: 36,404
* 実行時間 平均/最大/95パーセンタイル: 1.4064s / 3.7040s / 2.6711s

### 比較

| 指標                 |     45候補版 |    ITER20 |      条件付き |
| ------------------ | --------: | --------: | --------: |
| daily 合計           |    36,513 |    36,366 |    36,404 |
| 50ケース換算            | 12,171.00 | 12,122.00 | 12,134.67 |
| 平均                 |    243.42 |    242.44 |    242.69 |
| 最大                 |       774 |       765 |       765 |
| fixed_order実行数     |         - |   150/150 |    94/150 |
| fixed_order採用数     |         - |    53/150 |    41/150 |
| fixed_order_gain合計 |         - |       146 |       109 |
| time 平均            |   1.4131s |   1.3958s |   1.4064s |
| time 最大            |   3.0508s |   3.6319s |   3.7040s |
| time 95%ile        |   2.3368s |   2.5165s |   2.6711s |

### 条件付き実行の内訳

| 区分                      | seed数 |    平均時間 |    最大時間 |  95%ile |
| ----------------------- | ----: | ------: | ------: | ------: |
| fixed_order_search skip |    56 | 0.8838s | 1.3605s | 1.0807s |
| fixed_order_search run  |    94 | 1.7177s | 3.7040s | 3.0048s |

### 改善が大きい seed

| seed | 採用score | fixed_macro | fixed_order | gain | 評価マクロ         | improve |
| ---: | ------: | ----------: | ----------: | ---: | ------------- | ------: |
|   34 |     457 |         467 |         457 |   10 | `FFFFFFFFRFF` |       1 |
|  130 |     765 |         774 |         765 |    9 | `FFFFFFFFRFF` |       2 |
|   41 |     192 |         198 |         192 |    6 | `FFFFFFFR`    |       2 |
|  115 |     227 |         233 |         227 |    6 | `FFFFL`       |       2 |
|  111 |     286 |         291 |         286 |    5 | `FFFFFFFFLFF` |       3 |
|   70 |     350 |         354 |         350 |    4 | `FFFFFFFFLFF` |       1 |
|   74 |     196 |         200 |         196 |    4 | `FFFFFFRFF`   |       1 |
|  114 |     278 |         282 |         278 |    4 | `FFFFFFRF`    |       1 |

### 考察

* 条件付き実行により、fixed_order_search 実行数は 150/150 から 94/150 へ減った。
* 一方で、daily 合計は ITER20 の 36,366 から 36,404 へ +38 悪化した。
* 45候補版 36,513 よりは -109 改善しており、fixed_order_search の効果は一部維持できている。
* ITER20 の fixed_order_gain 146 のうち、今回の条件付き版では 109 を回収できた。
* ただし、実行時間は平均・最大・95%ile すべてで ITER20 より悪化した。
* skip した seed は平均 0.8838s と軽く、run した seed は平均 1.7177s と重い。
* 今回のゲートは、軽い seed を多く skip し、重い seed を残す傾向があり、軽量化目的には合わなかった。
* ITER20 で改善が大きかった seed 13, 149, 1, 88 などを条件で落としており、スコア面でも改善漏れが発生した。
* この条件のまま新 baseline にする価値は低い。
* 次に同方向を試すなら、実行対象を 70〜80 seed 程度までさらに絞る強いゲートを試す。
* あるいは、次 TODO の fixed_order_search 近傍寄与分析へ進み、swap / insert の効率を見て近傍評価自体を軽量化する方がよい。

## 2026-05-30 TODO: 固定マクロ前提タスク順序探索を軽量化する

### 変更内容

* 固定マクロ前提タスク順序探索の反復数を `40 -> 20` に変更。
* 評価マクロは、現在のタスク順序で best になった固定マクロ1個を使う方式を維持。
* 近傍は swap / insert を維持。
* 受理は fixed_macro評価score が改善した場合のみ採用する山登りを維持。
* baseline候補、fixed_macro候補、fixed_order_search候補の safe 候補比較も維持。
* stdout は採用候補の操作列のみを維持。

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `fixed_order_search_iter`: 20
* `python .\simulator.py` => OK
* daily 合計スコア: 36,366
* 50ケース換算: 12,122.00
* 平均スコア: 242.44
* 中央値: 209.5
* 最大スコア: 765
* 最小スコア: 60
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 52
* `fixed_order_search_selected = true` seed数: 53/150
* `fixed_order_search_improve_count` 合計/平均/最大: 64 / 0.43 / 3
* `fixed_order_search_gain` 合計/平均/最大: 146 / 0.97 / 10
* `candidate_fixed_macro_score` 合計: 36,514
* `candidate_fixed_order_score` 合計: 36,367
* 採用後 score 合計: 36,366
* 実行時間 平均/最大/95パーセンタイル: 1.3958s / 3.6319s / 2.5165s

### 比較

| 指標                   |     45候補版 |    ITER80 |    ITER40 |    ITER20 |
| -------------------- | --------: | --------: | --------: | --------: |
| daily 合計             |    36,513 |    36,128 |    36,267 |    36,366 |
| 50ケース換算              | 12,171.00 | 12,042.67 | 12,089.00 | 12,122.00 |
| 平均                   |    243.42 |    240.85 |    241.78 |    242.44 |
| 最大                   |       774 |       762 |       764 |       765 |
| fixed_order_selected |         - |   101/150 |    78/150 |    53/150 |
| fixed_order_gain合計   |         - |       384 |       245 |       146 |
| time 平均              |   1.4131s |   2.1458s |   1.5964s |   1.3958s |
| time 最大              |   3.0508s |   7.1151s |   4.3419s |   3.6319s |
| time 95%ile          |   2.3368s |   4.5311s |   3.0602s |   2.5165s |

### 45候補版との差分

* ITER20 が45候補版より改善: 53 seed
* 同値: 97 seed
* 悪化: 0 seed
* daily差分: -147
* 最大改善: 10

### 改善が大きい seed

| seed | 採用score | fixed_macro | fixed_order | gain | 評価マクロ         | improve |
| ---: | ------: | ----------: | ----------: | ---: | ------------- | ------: |
|   13 |     137 |         147 |         137 |   10 | `FFFFFFFFR`   |       3 |
|   34 |     457 |         467 |         457 |   10 | `FFFFFFFFRFF` |       1 |
|  130 |     765 |         774 |         765 |    9 | `FFFFFFFFRFF` |       2 |
|  149 |      72 |          79 |          72 |    7 | `FFFFFFFFLFF` |       1 |
|   41 |     192 |         198 |         192 |    6 | `FFFFFFFR`    |       2 |
|    1 |     153 |         159 |         153 |    6 | `FFFFFFFFLFF` |       2 |
|  115 |     227 |         233 |         227 |    6 | `FFFFL`       |       2 |
|  111 |     286 |         291 |         286 |    5 | `FFFFFFFFLFF` |       3 |
|   74 |     196 |         200 |         196 |    4 | `FFFFFFRFF`   |       1 |
|   70 |     350 |         354 |         350 |    4 | `FFFFFFFFLFF` |       1 |

### 考察

* ITER20でも固定マクロ前提タスク順序探索の効果は残った。
* daily 合計は45候補版の 36,513 から 36,366 へ改善した。
* ITER80の改善量 385 のうち、ITER20では 147 を回収できている。
* fixed_order_search は 53/150 seed で採用され、悪化seedは候補比較により発生していない。
* 実行時間はITER40より大きく改善し、平均は45候補版並みまで戻った。
* local最大と95%ileは45候補版より少し重いが、提出候補として試す価値はある。

### 提出結果

- submit score: 12,794
- submit time: 1,547 ms
- rank: 340
- relative score: 37,243,056,454
- 前回提出 score: 12,834
- submit score 差分: -40
- 前回 relative score: 37,097,989,722
- relative score 差分: +145,066,732

### 提出後考察

- 固定マクロ前提タスク順序探索 ITER20 は提出でも有効だった。
- local 50ケース換算 12,122.00 に対し、提出 score は 12,794。
- 改善幅は小さいが、固定マクロ評価でタスク順序を寄せる方針が提出でも効くことを確認できた。
- 実行時間は 1,547 ms で、今後さらに重い処理を足す余裕は小さくなっている。
- 次は、固定マクロ前提探索の軽量化・効率化、または固定マクロ候補の絞り込みと組み合わせるのがよい。

## 2026-05-30 TODO: 固定マクロ前提タスク順序探索を軽量化する

### 変更内容

* 固定マクロ前提タスク順序探索の反復数を `80 -> 40` に変更。
* 評価マクロは、現在のタスク順序で best になった固定マクロ1個を使う方式を維持。
* 近傍は swap / insert を維持。
* 受理は fixed_macro評価score が改善した場合のみ採用する山登りを維持。
* baseline候補、fixed_macro候補、fixed_order_search候補の safe 候補比較も維持。
* stdout は採用候補の操作列のみを維持。

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `fixed_order_search_iter`: 40
* `python .\simulator.py` => OK
* daily 合計スコア: 36,267
* 50ケース換算: 12,089.00
* 平均スコア: 241.78
* 中央値: 209.5
* 最大スコア: 764
* 最小スコア: 60
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 52
* `fixed_order_search_selected = true` seed数: 78/150
* `fixed_order_search_improve_count` 合計/平均/最大: 117 / 0.78 / 5
* `fixed_order_search_gain` 合計/平均/最大: 245 / 1.63 / 12
* `candidate_fixed_macro_score` 合計: 36,514
* `candidate_fixed_order_score` 合計: 36,268
* 採用後 score 合計: 36,267
* 実行時間 平均/最大/95パーセンタイル: 1.5964s / 4.3419s / 3.0602s

### 比較

| 指標                   |     45候補版 |    ITER80 |    ITER40 |
| -------------------- | --------: | --------: | --------: |
| daily 合計             |    36,513 |    36,128 |    36,267 |
| 50ケース換算              | 12,171.00 | 12,042.67 | 12,089.00 |
| 平均                   |    243.42 |    240.85 |    241.78 |
| 最大                   |       774 |       762 |       764 |
| fixed_order_selected |         - |   101/150 |    78/150 |
| fixed_order_gain合計   |         - |       384 |       245 |
| time 平均              |   1.4131s |   2.1458s |   1.5964s |
| time 最大              |   3.0508s |   7.1151s |   4.3419s |
| time 95%ile          |   2.3368s |   4.5311s |   3.0602s |

### ITER80との差分

* ITER40 が ITER80 より悪化: 55 seed
* 同値: 95 seed
* ITER40 が ITER80 より改善: 0 seed
* daily差分: +139
* 最大悪化: +17

### 45候補版との差分

* ITER40 が45候補版より改善: 78 seed
* 同値: 72 seed
* 悪化: 0 seed
* daily差分: -246
* 最大改善: 12

### 改善が大きい seed

| seed | 採用score | fixed_macro | fixed_order | gain | 評価マクロ         | improve |
| ---: | ------: | ----------: | ----------: | ---: | ------------- | ------: |
|   13 |     135 |         147 |         135 |   12 | `FFFFFFFFR`   |       5 |
|   88 |     128 |         139 |         128 |   11 | `FFFFFL`      |       4 |
|   34 |     457 |         467 |         457 |   10 | `FFFFFFFFRFF` |       1 |
|  130 |     764 |         774 |         764 |   10 | `FFFFFFFFRFF` |       3 |
|   41 |     189 |         198 |         189 |    9 | `FFFFFFFR`    |       3 |
|  149 |      72 |          79 |          72 |    7 | `FFFFFFFFLFF` |       1 |
|  111 |     285 |         291 |         285 |    6 | `FFFFFFFFLFF` |       4 |
|  119 |     134 |         140 |         134 |    6 | `FFFFFR`      |       2 |
|  115 |     227 |         233 |         227 |    6 | `FFFFL`       |       2 |
|    1 |     153 |         159 |         153 |    6 | `FFFFFFFFLFF` |       2 |

### 考察

* ITER40 でも固定マクロ前提のタスク順序探索は有効。
* daily 合計は45候補版の 36,513 から 36,267 へ改善した。
* ITER80 の改善量 385 のうち、ITER40 でも 246 を回収できている。
* fixed_order_search は 78/150 seed で採用され、広く小さく効いている。
* 一方で、実行時間はまだ重く、local最大 4.34s、95パーセンタイル 3.06s。
* ITER80よりは大きく改善したが、提出TLEリスクを考えるとまだ少し怖い。
* 次は `FIXED_ORDER_SEARCH_ITER = 20` を試し、提出安全性と改善幅のバランスを見るのがよい。

## 2026-05-30 TODO: 固定マクロ前提でタスク順序探索を行う

### 変更内容

- 固定マクロ45候補版をベースに、固定マクロ前提のタスク順序探索候補を追加。
- 現在のタスク順序で best になった固定マクロ1個を評価マクロとして使用。
- `FIXED_ORDER_SEARCH_ITER = 80` の小さな山登りを実行。
- 近傍は swap / insert。
- fixed_macro評価scoreが改善した場合のみ受理。
- baseline候補、fixed_macro候補、fixed_order_search候補の safe 候補を比較し、score 最小の候補を採用。
- stdout は採用候補の操作列のみを維持。

### 追加 result JSON

- `fixed_order_search_enabled`
- `fixed_order_search_selected`
- `fixed_order_search_score`
- `fixed_order_search_gain`
- `fixed_order_search_eval_macro`
- `fixed_order_search_iter`
- `fixed_order_search_improve_count`
- `candidate_fixed_order_score`
- `candidate_fixed_order_completed`
- `candidate_fixed_order_A`
- `candidate_fixed_order_expanded`
- `candidate_fixed_order_slack`

### 確認結果

- `cargo build --release` => OK
- quick seed で stderr JSON を確認 => OK
- `python .\simulator.py` => OK
- daily 合計スコア: 36,128
- 50ケース換算: 12,042.67
- 平均スコア: 240.85
- 中央値: 209.5
- 最大スコア: 762
- 最小スコア: 60
- completed: 150/150
- `V == M`, `A <= T`, `expanded <= T`: 150/150
- 最小 slack: 52
- `fixed_order_search_selected = true` seed数: 101/150
- `fixed_order_search_improve_count` 合計/平均/最大: 186 / 1.24 / 6
- `fixed_order_search_gain` 合計/平均/最大: 384 / 2.56 / 17
- `candidate_fixed_macro_score` 合計: 36,514
- `candidate_fixed_order_score` 合計: 36,129
- 採用後 score 合計: 36,128
- 実行時間 平均/最大/95パーセンタイル: 2.1458s / 7.1151s / 4.5311s

### 45候補版との比較

| 指標 | 45候補版 | 固定順序探索あり |
|---|---:|---:|
| daily 合計 | 36,513 | 36,128 |
| 50ケース換算 | 12,171.00 | 12,042.67 |
| 平均 | 243.42 | 240.85 |
| 最大 | 774 | 762 |
| fixed_order_selected | - | 101/150 |
| time 平均 | 1.4131s | 2.1458s |
| time 最大 | 3.0508s | 7.1151s |
| time 95%ile | 2.3368s | 4.5311s |

### 改善が大きい seed

| seed | 採用score | fixed_macro | fixed_order | gain | 評価マクロ | improve |
|---:|---:|---:|---:|---:|---|---:|
| 0 | 321 | 338 | 321 | 17 | `FFFFFFFFFRF` | 4 |
| 43 | 336 | 351 | 336 | 15 | `FFFFFFFFLFF` | 6 |
| 13 | 134 | 147 | 134 | 13 | `FFFFFFFFR` | 6 |
| 130 | 762 | 774 | 762 | 12 | `FFFFFFFFRFF` | 4 |
| 34 | 456 | 467 | 456 | 11 | `FFFFFFFFRFF` | 2 |
| 88 | 128 | 139 | 128 | 11 | `FFFFFFL` | 4 |
| 41 | 188 | 198 | 188 | 10 | `FFFFFFFR` | 4 |
| 111 | 282 | 291 | 282 | 9 | `FFFFFFFFLFF` | 5 |
| 67 | 242 | 251 | 242 | 9 | `FFFFFFRF` | 3 |
| 68 | 328 | 336 | 328 | 8 | `FFFFFFRFF` | 3 |

### 考察

- 固定マクロ前提のタスク順序探索は有効。
- daily 合計は 36,513 から 36,128 へ改善した。
- `fixed_order_search_selected` は 101/150 seed で、広く小さく効いている。
- 評価マクロ1個・80反復の山登りでも改善が出ており、固定マクロscoreを評価関数にする方針は有望。
- 一方で実行時間は大きく悪化し、local最大 7.1s、95パーセンタイル 4.53s となった。
- このまま提出するにはTLEリスクがあるため、次は `FIXED_ORDER_SEARCH_ITER` を 40 程度に下げる、または探索を軽量化する必要がある。

## 2026-05-30 TODO: 固定マクロ候補セットを採用実績ベースで整理する

### 変更内容

* 固定マクロ候補セットを45個から30個へ削減。
* 採用数・gainが大きいと見込まれる候補を中心に残した。
* `FF`, `FFF`, `FFR`, `FFL`, `FFRF`, `FFLF`, `FFFR`, `FFFL`, `FFFRF`, `FFFLF` など、短すぎて効果が小さいと見込まれる候補を削除。
* `F^kRF`, `F^kLF`, `F^kRFF`, `F^kLFF` 系の強候補は優先して維持。
* 固定マクロ評価・safe判定・baseline比較採用ロジックは変更なし。
* stdout は採用候補の操作列のみを維持。
* result JSON に候補セット整理用の項目を追加。

### 追加 result JSON

* `fixed_macro_pruned_candidate_count`
* `fixed_macro_candidate_set_version`
* `fixed_macro_removed_count`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 36,542
* 50ケース換算: 12,180.67
* 平均スコア: 243.61
* 中央値: 210.0
* 最大スコア: 774
* 最小スコア: 62
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 45
* `fixed_macro_candidate_count`: 30
* `fixed_macro_pruned_candidate_count`: 45
* `fixed_macro_removed_count`: 15
* `fixed_macro_selected = true` seed数: 146/150
* `fixed_macro_selected_gain` 合計/平均/最大: 7,324 / 48.83 / 215
* 実行時間 平均/最大/95パーセンタイル: 1.1108s / 2.5140s / 1.7989s

### 45候補版との比較

| 指標                   |     45候補版 |     30候補版 |
| -------------------- | --------: | --------: |
| daily 合計             |    36,513 |    36,542 |
| 50ケース換算              | 12,171.00 | 12,180.67 |
| 差分                   |         - |       +29 |
| fixed_macro_selected |   148/150 |   146/150 |
| time 平均              |   1.4131s |   1.1108s |
| time 最大              |   3.0508s |   2.5140s |
| time 95%ile          |   2.3368s |   1.7989s |

### 45候補版との差分

* 30候補版が悪化: 11 seed
* 同値: 139 seed
* 30候補版が改善: 0 seed
* daily差分: +29
* 最大悪化: +6

### 悪化に関係した削除候補

| 削除候補     | 該当seed数 | loss合計 |
| -------- | ------: | -----: |
| `FFFFFR` |       3 |     10 |
| `FFF`    |       1 |      6 |
| `FFFFFL` |       2 |      4 |
| `FFFR`   |       1 |      3 |
| `FFFRF`  |       2 |      3 |
| `FFRF`   |       1 |      2 |
| `FFFFL`  |       1 |      1 |

### 考察

* 30候補への削減により、daily は 36,513 から 36,542 へ +29 悪化した。
* 一方で、実行時間は大きく改善し、平均 1.4131s -> 1.1108s、95パーセンタイル 2.3368s -> 1.7989s となった。
* スコア悪化は小さく、軽量 baseline としては十分有効。
* 悪化 seed は11個のみで最大悪化も+6。
* 悪化に関係した削除候補は限定的であり、`FFFFFR`, `FFFFFL`, `FFFRF`, `FFRF` などを戻すことで、スコアをほぼ45候補版に近づけつつ実行時間を抑えられる可能性がある。
* 次は、削除候補の一部だけを戻した中間候補セットを試す価値がある。

## 2026-05-30 TODO: 固定マクロ候補の派生をさらに深掘りする

### 変更内容

* 固定マクロ候補セットを27個から45個へ拡張。
* 既存候補および前回追加候補は維持。
* 今回追加候補は `F^kRF`, `F^kLF`, `F^kR`, `F^kL`, `F^kRFF`, `F^kLFF` 系を中心に18個追加。
* `FIXED_MACRO_CANDIDATES` の第3要素は、今回追加候補のみ `true` とした。
* 固定マクロ評価・safe判定・baseline比較採用ロジックは変更なし。
* stdout は採用候補の操作列のみを維持。

### 今回追加候補

* `FFRF`
* `FFLF`
* `FFFRF`
* `FFFLF`
* `FFR`
* `FFL`
* `FFFFFFFFFFR`
* `FFFFFFFFFFL`
* `FFFFFFFFFRF`
* `FFFFFFFFFLF`
* `FFFFFFFFFFRF`
* `FFFFFFFFFFLF`
* `FFFFRFF`
* `FFFFLFF`
* `FFFFFFRFF`
* `FFFFFFLFF`
* `FFFFFFFFRFF`
* `FFFFFFFFLFF`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 36,513
* 50ケース換算: 12,171.00
* 平均スコア: 243.42
* 中央値: 209.5
* 最大スコア: 774
* 最小スコア: 60
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 45
* `fixed_macro_candidate_count`: 45
* `fixed_macro_selected = true` seed数: 148/150
* `fixed_macro_new_candidate_selected = true` seed数: 59/150
* `fixed_macro_selected_gain` 合計/平均/最大: 7,357 / 49.05 / 215
* `candidate_baseline_score` 合計: 43,871
* `candidate_fixed_macro_score` 合計: 36,514
* 良い方採用後 score 合計: 36,513
* 実行時間 平均/最大/95パーセンタイル: 1.4131s / 3.0508s / 2.3368s

### 27候補版との比較

| 指標                   |     27候補版 |     45候補版 |
| -------------------- | --------: | --------: |
| daily 合計             |    36,974 |    36,513 |
| 50ケース換算              | 12,324.67 | 12,171.00 |
| 平均                   |    246.49 |    243.42 |
| 中央値                  |     213.5 |     209.5 |
| 最大                   |       800 |       774 |
| fixed_macro_selected |   147/150 |   148/150 |
| time 平均              |   1.1793s |   1.4131s |
| time 最大              |   2.5290s |   3.0508s |
| time 95%ile          |   1.8801s |   2.3368s |

### 27候補版との差分

* 45候補版が改善: 59 seed
* 同値: 91 seed
* 悪化: 0 seed
* daily 差分: -461
* 最大改善: 31

### `fixed_macro_selected_name` 分布

| macro          | seed数 | gain合計 |
| -------------- | ----: | -----: |
| `FFFFFFFFLFF`  |    13 |  1,100 |
| `FFFFFFRFF`    |    11 |    949 |
| `FFFFFRF`      |     8 |    273 |
| `FFFFFLF`      |     8 |    244 |
| `FFFFRFF`      |     8 |    124 |
| `FFFFFFFFRFF`  |     7 |    796 |
| `FFFFFFFFLF`   |     7 |    482 |
| `FFFFFFRF`     |     7 |    409 |
| `FFFFFFLF`     |     6 |    263 |
| `FFFFFFLFF`    |     5 |    383 |
| `FFFFFFFL`     |     5 |    228 |
| `FFFFFFFRF`    |     5 |    201 |
| `FFFFFR`       |     5 |    105 |
| `FFFFFFFR`     |     5 |    102 |
| `FFFFR`        |     5 |     78 |
| `FFFFFFFLF`    |     4 |    209 |
| `FFFFFFFFFR`   |     4 |    180 |
| `FFFFLF`       |     3 |     54 |
| `FFFFFL`       |     3 |     52 |
| `FFFFFFFFFFLF` |     2 |    227 |
| `FFFFLFF`      |     2 |    136 |
| `FFFFFFFFFFRF` |     2 |    135 |
| `FFFFFFFFFFL`  |     2 |    127 |
| `FFFFFFFFFRF`  |     2 |    109 |
| `FFFFFFFFFLF`  |     2 |     49 |
| `FFFFL`        |     2 |     46 |
| `FFFR`         |     2 |     22 |
| `FFFRF`        |     2 |     18 |
| `FFFFFFFFRF`   |     1 |     75 |
| `FFFFFFFFR`    |     1 |     33 |
| `FFFF`         |     1 |     11 |
| `FFF`          |     1 |      6 |
| `FFRF`         |     1 |      2 |

### 改善が大きい seed

| seed | 45候補 | 27候補 | 改善 | 新macro         | 旧macro      |
| ---: | ---: | ---: | -: | -------------- | ----------- |
|   82 |  652 |  683 | 31 | `FFFFFFFFFFLF` | `FFFFFFFLF` |
|  130 |  774 |  800 | 26 | `FFFFFFFFRFF`  | `FFFFFFFLF` |
|  103 |  487 |  510 | 23 | `FFFFFFFFRFF`  | `FFFFFFFRF` |
|   71 |  520 |  543 | 23 | `FFFFFFRFF`    | `FFFFFFRF`  |
|   99 |  179 |  198 | 19 | `FFFFFFLFF`    | `FFFFFLF`   |
|   19 |  367 |  385 | 18 | `FFFFFFLFF`    | `FFFFFFRF`  |
|   75 |  557 |  573 | 16 | `FFFFFFFFFFL`  | `FFFFFFFLF` |
|   55 |  502 |  518 | 16 | `FFFFFFRFF`    | `FFFFFFRF`  |
|  122 |   78 |   91 | 13 | `FFFFRFF`      | `FFFFRF`    |
|   29 |  377 |  389 | 12 | `FFFFFFFFLFF`  | `FFFFFFLF`  |

### 考察

* 固定マクロ候補のさらなる深掘りは有効。
* daily 合計は 36,974 から 36,513 へ改善した。
* 今回追加候補は 59/150 seed で採用され、27候補版から悪化 seed なしで改善した。
* 特に `F^kRFF` / `F^kLFF` 系が強く、曲がった後に2歩進むマクロが有効だった。
* `FFFFFFFFLFF`, `FFFFFFRFF`, `FFFFFFFFRFF`, `FFFFFFLFF` などが大きく効いている。
* 一方で候補数45個により実行時間は悪化し、local最大は 3.05s となった。
* 提出価値は高いが、提出後または次TODOでは採用実績ベースの候補削減を検討する。

### 提出結果

- submit score: 12,834
- submit time: 1,060 ms
- rank: 339
- relative score: 37,097,989,722
- 前回提出 score: 12,981
- submit score 差分: -147
- 前回 relative score: 36,791,224,004
- relative score 差分: +306,765,718

### 提出後考察

- 固定マクロ候補のさらなる深掘りは提出でも有効だった。
- local 50ケース換算 12,171.00 に対し、提出 score は 12,834 でやや高めだが、改善方向は一致。
- 実行時間は 1,060 ms まで増加し、今後さらに候補を増やすには注意が必要。
- 次は採用実績ベースで固定マクロ候補セットを整理し、スコアを維持しながら実行時間を下げるのがよい。

## 2026-05-30 TODO: 固定マクロ候補の派生を追加して比較する

### 変更内容

* 固定マクロ候補セットに派生候補を追加。
* 既存候補13個に加え、`F^kR`, `F^kRF`, `F^kL`, `F^kLF` 系の14候補を追加し、合計27候補にした。
* `FIXED_MACRO_CANDIDATES` を `(&str, &[char], bool)` の定数配列に変更し、今回追加候補かどうかを保持。
* 固定マクロ評価・採用ロジックは既存のまま維持。
* baseline と fixed_macro best の比較採用ロジックも維持。
* result JSON に候補追加効果を見る項目を追加。

### 追加候補

* `FFFFFR`
* `FFFFFFFR`
* `FFFFFFFFFR`
* `FFFFFRF`
* `FFFFFFRF`
* `FFFFFFFRF`
* `FFFFFFFFRF`
* `FFFFFL`
* `FFFFFFFL`
* `FFFFFFFFL`
* `FFFFFLF`
* `FFFFFFLF`
* `FFFFFFFLF`
* `FFFFFFFFLF`

### 追加 result JSON

* `fixed_macro_candidate_count`
* `fixed_macro_new_candidate_selected`
* `fixed_macro_selected_def_len`
* `fixed_macro_selected_use_count`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 36,974
* 50ケース換算: 12,324.67
* 平均スコア: 246.49
* 中央値: 213.5
* 最大スコア: 800
* 最小スコア: 62
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 68
* `fixed_macro_selected = true` seed数: 147/150
* `fixed_macro_new_candidate_selected = true` seed数: 110/150
* `fixed_macro_selected_gain` 合計/平均/最大: 6,896 / 45.97 / 201
* `candidate_baseline_score` 合計: 43,871
* `candidate_fixed_macro_score` 合計: 36,975
* 良い方採用後 score 合計: 36,974
* `fixed_macro_candidate_count`: 27
* `fixed_macro_selected_use_count` 平均/最大: 64.89 / 243
* 実行時間 平均/最大/95パーセンタイル: 1.1793s / 2.5290s / 1.8801s

### 比較

| 指標                   | 前 baseline |        今回 |
| -------------------- | ---------: | --------: |
| daily 合計             |     38,086 |    36,974 |
| 50ケース換算              |  12,695.33 | 12,324.67 |
| 平均                   |     253.91 |    246.49 |
| 中央値                  |      219.0 |     213.5 |
| 最大                   |        833 |       800 |
| fixed_macro_selected |    145/150 |   147/150 |
| time 平均              |    1.1087s |   1.1793s |
| time 最大              |    2.0442s |   2.5290s |
| time 95%ile          |    1.5683s |   1.8801s |

### `fixed_macro_selected_name` 分布

| macro        | seed数 | gain合計 |
| ------------ | ----: | -----: |
| `FFFFFFFFLF` |    15 |  1,163 |
| `FFFFFFFRF`  |    13 |  1,109 |
| `FFFFFFRF`   |    12 |    858 |
| `FFFFFLF`    |    11 |    329 |
| `FFFFFRF`    |    10 |    342 |
| `FFFFFFLF`   |     9 |    457 |
| `FFFFFFFLF`  |     8 |    498 |
| `FFFFR`      |     8 |    109 |
| `FFFFRF`     |     8 |    199 |
| `FFFFLF`     |     7 |    204 |
| `FFFFFFFL`   |     6 |    279 |
| `FFFFFR`     |     6 |    114 |
| `FFFFFFFFRF` |     6 |    558 |
| `FFFFFFFR`   |     6 |    107 |
| `FFFFFFFFFR` |     4 |    180 |
| `FFFF`       |     4 |     72 |
| `FFFFFL`     |     3 |     52 |
| `FFFR`       |     3 |     27 |
| `FFFFL`      |     2 |     46 |
| `FFF`        |     2 |     21 |
| `FFFFFFFFR`  |     1 |     33 |
| `FFFFFFFFL`  |     1 |    113 |
| `FFFFFF`     |     1 |     22 |
| `FFFL`       |     1 |      5 |

### 新規候補の採用分布

| macro        | seed数 |
| ------------ | ----: |
| `FFFFFFFFLF` |    15 |
| `FFFFFFFRF`  |    13 |
| `FFFFFFRF`   |    12 |
| `FFFFFLF`    |    11 |
| `FFFFFRF`    |    10 |
| `FFFFFFLF`   |     9 |
| `FFFFFFFLF`  |     8 |
| `FFFFFFFL`   |     6 |
| `FFFFFFFR`   |     6 |
| `FFFFFR`     |     6 |
| `FFFFFFFFRF` |     6 |
| `FFFFFFFFFR` |     4 |
| `FFFFFL`     |     3 |
| `FFFFFFFFL`  |     1 |

### 改善が大きい seed

| seed | 採用score | baseline | fixed | gain | macro       | P使用回数 |
| ---: | ------: | -------: | ----: | ---: | ----------- | ----: |
|   32 |     753 |      954 |   753 |  201 | `FFFFFFFRF` |   243 |
|   63 |     741 |      936 |   741 |  195 | `FFFFFFRF`  |   215 |
|  130 |     800 |      989 |   800 |  189 | `FFFFFFFLF` |   207 |
|   14 |     551 |      726 |   551 |  175 | `FFFFFFFRF` |   172 |
|  138 |     552 |      717 |   552 |  165 | `FFFFFFFRF` |   178 |
|   71 |     543 |      703 |   543 |  160 | `FFFFFFRF`  |   177 |
|   55 |     518 |      657 |   518 |  139 | `FFFFFFFRF` |   142 |
|   82 |     683 |      813 |   683 |  130 | `FFFFFFFLF` |   198 |
|   60 |     545 |      662 |   545 |  117 | `FFFFFFFLF` |   147 |
|  120 |     426 |      539 |   426 |  113 | `FFFFFFFL`  |   102 |

### baseline が採用された seed

| seed | 採用score | baseline | fixed | gain |
| ---: | ------: | -------: | ----: | ---: |
|   37 |      62 |       62 |    62 |    0 |
|   78 |     166 |      166 |   166 |    0 |
|  108 |     107 |      107 |   108 |   -1 |

### 考察

* 固定マクロ派生候補の追加は大きく有効。
* daily 合計は 38,086 から 36,974 へ改善した。
* 新規派生候補が 110/150 seed で採用されており、候補追加の効果は明確。
* 特に `F^kRF` / `F^kLF` 系が強く、曲がった後の1歩まで含めるマクロが有効だった。
* `FFFFFFFFLF`, `FFFFFFFRF`, `FFFFFFRF` の gain が大きく、今後の候補展開でもこの周辺を深掘りする価値がある。
* 一方で候補数が 27 に増えたため、実行時間最大は 2.53s まで上がった。
* 提出価値は高いが、提出後または次TODOで候補セット削減・整理を検討する。

### 提出結果

- submit score: 12,981
- submit time: 669 ms
- rank: 340
- relative score: 36,791,224,004
- 前回提出 score: 13,325
- submit score 差分: -344
- 前回 relative score: 36,185,258,595
- relative score 差分: +605,965,409

### 提出後考察

- 固定マクロ派生候補の追加は、提出でも有効だった。
- local 50ケース換算 12,324.67 に対し、提出 score は 12,981 でやや高めだが、改善方向は一致。
- 実行時間は 669 ms で安全圏。
- `F^kRF` / `F^kLF` 系の派生候補は今後も深掘り価値がある。
- 一方、候補数は27個に増えているため、次に候補セット削減または採用実績ベースの整理を挟むとよい。

## 2026-05-30 TODO: 提出用に重い分析ログを無効化・整理する

### 変更内容

* 提出用デフォルトとして `ENABLE_EXTRA_ANALYSIS = false` を追加。
* `macro2_*`, `multi_macro_*`, `macro2_safe_*`, `macro2_switch_*`, `r_only_*` の分析呼び出しを無効化。
* route_bias の詳細 pattern count を `ENABLE_DETAILED_ROUTE_BIAS_ANALYSIS = false` で無効化。
* baseline候補生成、route_bias候補生成、baseline内比較採用、固定マクロ候補生成、baseline vs fixed_macro比較採用は維持。
* result JSON を提出前確認に必要な最小限へ整理。
* stdout は採用候補の操作列のみを維持。

### 維持した result JSON

* `score`
* `V`
* `M`
* `A`
* `T`
* `expanded`
* `slack`
* `completed`
* `sa_iter_limit`
* `local_search_pass_limit`
* `route_bias_selected`
* `fixed_macro_selected`
* `fixed_macro_selected_gain`
* `fixed_macro_selected_name`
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
* `candidate_current_score`
* `candidate_route_bias_score`
* `candidate_current_completed`
* `candidate_route_bias_completed`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 38,086
* 50ケース換算: 12,695.33
* 平均スコア: 253.91
* 中央値: 219.0
* 最大スコア: 833
* 最小スコア: 62
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 68
* `fixed_macro_selected = true` seed数: 145/150
* `route_bias_selected = true` seed数: 139/150
* `fixed_macro_selected_gain` 合計/平均/最大: 5,783 / 38.55 / 174
* `candidate_baseline_score` 合計: 43,871
* `candidate_fixed_macro_score` 合計: 38,088
* `candidate_fixed_macro_completed` true seed数: 150/150
* 実行時間 平均/最大/95パーセンタイル: 1.1087s / 2.0442s / 1.5683s

### `fixed_macro_selected_name` 分布

| macro       | seed数 | gain合計 |
| ----------- | ----: | -----: |
| `FFFFFFFFR` |    33 |  2,081 |
| `FFFFFFR`   |    29 |  1,552 |
| `FFFFRF`    |    24 |    702 |
| `FFFFLF`    |    21 |    632 |
| `FFFFR`     |    11 |    206 |
| `FFFF`      |    10 |    161 |
| `FFFFL`     |     6 |    117 |
| `FFFFFF`    |     4 |    226 |
| `FFFR`      |     3 |     27 |
| `FFF`       |     2 |     21 |
| `FFFFFFFF`  |     1 |     55 |
| `FFFL`      |     1 |      5 |

### 整理前後比較

| 指標                   |       整理前 |       整理後 |
| -------------------- | --------: | --------: |
| daily 合計             |    38,086 |    38,086 |
| 50ケース換算              | 12,695.33 | 12,695.33 |
| completed            |   150/150 |   150/150 |
| 最小 slack             |        68 |        68 |
| fixed_macro_selected |   145/150 |   145/150 |
| time 平均              |   1.1873s |   1.1087s |
| time 最大              |   2.5332s |   2.0442s |
| time 95%ile          |   1.9740s |   1.5683s |

### 考察

* 重い分析ログの無効化・整理により、スコアを維持したまま実行時間を改善できた。
* daily 合計は 38,086 で固定マクロ採用版から変化なし。
* `fixed_macro_selected` の seed数、候補分布、candidate score も維持されており、無効化した分析処理は採用ロジックに影響していない。
* 実行時間は平均・最大・95パーセンタイルすべて改善した。
* この整理版を新 baseline とし、次は固定マクロ候補の派生追加や固定マクロ前提探索へ進む。


## 2026-05-30 TODO: 固定マクロプリミティブ候補を採用する

### 変更内容

* SA8000 + route_bias 採用版 baseline 候補と、固定マクロプリミティブ候補を両方生成。
* 固定マクロ候補は、直前TODOと同じ13候補を評価。
* 各候補について `score`, `A`, `expanded`, `completed`, `slack` を計算。
* `completed && A <= T && expanded <= T` を満たす safe 候補を優先し、両方 safe なら score が小さい方を採用。
* 同点なら baseline を採用。
* stdout は採用候補の操作列のみを出力。
* result JSON の `score`, `A`, `expanded`, `completed`, `slack`, `V` は採用候補に対する値に変更。

### 追加 result JSON

* `fixed_macro_selected`
* `fixed_macro_selected_gain`
* `fixed_macro_selected_name`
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

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 38,086
* 50ケース換算: 12,695.33
* 平均スコア: 253.91
* 中央値: 219.0
* 最大スコア: 833
* 最小スコア: 62
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 68
* `fixed_macro_selected = true` seed数: 145/150
* `fixed_macro_selected_gain` 合計/平均/最大: 5,783 / 38.55 / 174
* `candidate_baseline_score` 合計: 43,871
* `candidate_fixed_macro_score` 合計: 38,088
* `candidate_fixed_macro_completed` true seed数: 150/150
* 実行時間 平均/最大/95パーセンタイル: 1.1873s / 2.5332s / 1.9740s

### 比較

| 指標       |  baseline | fixed_macro |     良い方採用 |
| -------- | --------: | ----------: | --------: |
| daily 合計 |    43,871 |      38,088 |    38,086 |
| 50ケース換算  | 14,623.67 |   12,696.00 | 12,695.33 |
| 平均       |    292.47 |      253.92 |    253.91 |
| 最大       |       989 |         833 |       833 |
| 最小 slack |       139 |          68 |        68 |

### `fixed_macro_selected_name` 分布

| macro       | seed数 | gain合計 |
| ----------- | ----: | -----: |
| `FFFFFFFFR` |    33 |  2,081 |
| `FFFFFFR`   |    29 |  1,552 |
| `FFFFRF`    |    24 |    702 |
| `FFFFLF`    |    21 |    632 |
| `FFFFR`     |    11 |    206 |
| `FFFF`      |    10 |    161 |
| `FFFFL`     |     6 |    117 |
| `FFFFFF`    |     4 |    226 |
| `FFFR`      |     3 |     27 |
| `FFF`       |     2 |     21 |
| `FFFFFFFF`  |     1 |     55 |
| `FFFL`      |     1 |      5 |

### 改善が大きい seed

| seed | 採用score | baseline | fixed | gain | macro       | P使用回数 |
| ---: | ------: | -------: | ----: | ---: | ----------- | ----: |
|   32 |     780 |      954 |   780 |  174 | `FFFFFFFFR` |   213 |
|  130 |     833 |      989 |   833 |  156 | `FFFFFFFFR` |   199 |
|   71 |     553 |      703 |   553 |  150 | `FFFFFFR`   |   164 |
|  138 |     568 |      717 |   568 |  149 | `FFFFFFR`   |   157 |
|   14 |     582 |      726 |   582 |  144 | `FFFFFFFFR` |   161 |
|   63 |     794 |      936 |   794 |  142 | `FFFFFFR`   |   193 |
|   55 |     544 |      657 |   544 |  113 | `FFFFRF`    |   170 |
|   60 |     553 |      662 |   553 |  109 | `FFFFFFFFR` |   128 |
|   82 |     707 |      813 |   707 |  106 | `FFFFFF`    |   212 |
|  120 |     446 |      539 |   446 |   93 | `FFFFFFFFR` |   105 |

### baseline が採用された seed

| seed | 採用score | baseline | fixed | gain |
| ---: | ------: | -------: | ----: | ---: |
|   37 |      62 |       62 |    62 |    0 |
|   78 |     166 |      166 |   166 |    0 |
|   94 |     105 |      105 |   106 |   -1 |
|  108 |     107 |      107 |   108 |   -1 |
|  109 |     128 |      128 |   128 |    0 |

### 考察

* 固定マクロプリミティブ候補の採用は非常に有効。
* daily 合計は SA8000 + route_bias baseline の 43,871 から 38,086 へ改善した。
* 50ケース換算は 14,623.67 から 12,695.33 へ改善した。
* fixed_macro候補は 145/150 seed で採用され、baseline悪化 seed は比較採用により回避できている。
* 最良マクロは `FFFFFFFFR`, `FFFFFFR`, `FFFFRF`, `FFFFLF` に集中しており、長めの直進 + 回転系プリミティブが強い。
* `F` が壁で止まる仕様を利用した固定マクロ経路生成は、AHC066の本命方針と判断できる。
* 実行時間最大は 2.53s と重いため、提出後または次TODOでは固定マクロ候補数削減や分析ログ無効化を検討する。

### 提出結果

- submit score: 13,325
- submit time: 627 ms
- rank: 331
- relative score: 36,185,258,595
- 前回提出 score: 15,454
- submit score 差分: -2,129
- 前回順位: 581
- 順位差分: 581 -> 331
- 前回 relative score: 31,945,827,363
- relative score 差分: +4,239,431,232

### 提出後考察

- 固定マクロプリミティブ候補の採用は提出でも大きく有効だった。
- local 50ケース換算 12,695.33 に対し、提出 score は 13,325 でやや高めだが、方向性は一致。
- 実行時間は 627 ms で安全圏。
- `F^kR` / `F^kRF` 系を移動プリミティブとして使う方針は、今後の主戦略とする。

## 2026-05-30 TODO: 固定マクロプリミティブによる経路生成を分析する

### 変更内容

* SA8000 + route_bias 採用 baseline は維持。
* 固定マクロ候補 `FF`, `FFF`, `FFFF`, `FFFFFF`, `FFFFFFFF`, `FFFR`, `FFFFR`, `FFFFRF`, `FFFFFFR`, `FFFFFFFFR`, `FFFL`, `FFFFL`, `FFFFLF` を追加。
* 各候補について、先頭に `M macro M` を置き、その後の各移動を `F/R/L/P` の Dijkstra で生成。
* `P` 遷移では、固定マクロを現在状態から展開実行した後の位置・向きへ遷移。
* `F` が壁に当たる場合は移動しない仕様を反映。
* 候補全体を `simulate_ops()` で評価し、`completed && A <= T && expanded <= T` の safe 候補だけを best 対象にした。
* 今回は分析のみで、stdout は既存 baseline の採用候補を維持。

### 追加 result JSON

* `fixed_macro_best_name`
* `fixed_macro_best_score`
* `fixed_macro_best_A`
* `fixed_macro_best_expanded`
* `fixed_macro_best_completed`
* `fixed_macro_best_slack`
* `fixed_macro_gain_vs_current`
* `fixed_macro_candidate_count`
* `fixed_macro_best_use_count`
* `fixed_macro_best_def_len`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 43,871
* 50ケース換算: 14,623.67
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150

### 固定マクロ候補分析結果

* `fixed_macro_best_score` 合計/平均/最小/最大: 38,088 / 253.92 / 62 / 833
* `fixed_macro_gain_vs_current` 合計/平均/最大: 5,783 / 38.55 / 174
* `fixed_macro_gain_vs_current > 0` seed数: 145/150
* `fixed_macro_gain_vs_current = 0` seed数: 3/150
* `fixed_macro_gain_vs_current < 0` seed数: 2/150
* baseline と固定マクロ候補の良い方採用時の推定 daily 合計: 38,086
* baseline と固定マクロ候補の良い方採用時の50ケース換算: 12,695.33
* `fixed_macro_best_completed` true seed数: 150/150
* `fixed_macro_best_slack` 最小: 68
* `fixed_macro_best_use_count` 平均/最大: 64.36 / 213
* `fixed_macro_best_def_len` 平均: 6.43
* 実行時間 平均/最大/95パーセンタイル: 1.1978s / 2.5547s / 2.0967s

### `fixed_macro_best_name` 分布

| macro       | seed数 | gain合計 |
| ----------- | ----: | -----: |
| `FFFFFFFFR` |    33 |  2,081 |
| `FFFFFFR`   |    29 |  1,552 |
| `FFFFRF`    |    24 |    702 |
| `FFFFLF`    |    21 |    632 |
| `FFFFR`     |    11 |    206 |
| `FFFF`      |    10 |    161 |
| `FFF`       |     6 |     19 |
| `FFFFL`     |     6 |    117 |
| `FFFFFF`    |     4 |    226 |
| `FFFR`      |     4 |     27 |
| `FFFL`      |     1 |      5 |
| `FFFFFFFF`  |     1 |     55 |

### 改善が大きい seed

| seed | baseline | fixed | gain | best macro  | P使用回数 |
| ---: | -------: | ----: | ---: | ----------- | ----: |
|   32 |      954 |   780 |  174 | `FFFFFFFFR` |   213 |
|  130 |      989 |   833 |  156 | `FFFFFFFFR` |   199 |
|   71 |      703 |   553 |  150 | `FFFFFFR`   |   164 |
|  138 |      717 |   568 |  149 | `FFFFFFR`   |   157 |
|   14 |      726 |   582 |  144 | `FFFFFFFFR` |   161 |
|   63 |      936 |   794 |  142 | `FFFFFFR`   |   193 |
|   55 |      657 |   544 |  113 | `FFFFRF`    |   170 |
|   60 |      662 |   553 |  109 | `FFFFFFFFR` |   128 |
|   82 |      813 |   707 |  106 | `FFFFFF`    |   212 |
|  120 |      539 |   446 |   93 | `FFFFFFFFR` |   105 |

### 悪化・同値 seed

| seed | baseline | fixed | gain | best macro |
| ---: | -------: | ----: | ---: | ---------- |
|   37 |       62 |    62 |    0 | `FFFR`     |
|   78 |      166 |   166 |    0 | `FFF`      |
|   94 |      105 |   106 |   -1 | `FFF`      |
|  108 |      107 |   108 |   -1 | `FFF`      |
|  109 |      128 |   128 |    0 | `FFF`      |

### 考察

* 固定マクロプリミティブによる経路生成は非常に有望。
* 分析上、固定マクロ候補の daily 合計は 38,088 相当であり、SA8000 + route_bias baseline の 43,871 から大幅改善する。
* baseline と固定マクロ候補の良い方を採用すれば、推定 daily 合計は 38,086 まで下がる。
* 最良マクロは `FFFFFFFFR`, `FFFFFFR`, `FFFFRF`, `FFFFLF` など、長めの直進 + 右左折系に集中している。
* 特に `F` が壁で止まる仕様を利用した長い `F^kR` 系が強いと考えられる。
* これは、後処理でマクロ候補を探すより、マクロを移動プリミティブとして経路生成する方針が有効であることを示している。
* 一方で、候補13個を全て試すため実行時間最大が 2.55s と重い。
* 次は、固定マクロ候補を採用する実装へ進む。ただし提出用には候補数削減や分析ログ無効化が必要。

## 2026-05-30 TODO: route_bias 採用版を baseline として探索強化する

### 変更内容

* route_bias 採用版 baseline のまま、SA反復回数を `5000 -> 8000` と `5000 -> 10000` で比較。
* 温度、swap/insert比率、LOCAL_SEARCH_MAX_PASSES、Solver内部seedは変更なし。
* 現行候補生成、route_bias候補生成、両候補への1マクロ後処理圧縮、候補比較採用ロジックは維持。
* result JSON に `sa_iter_limit`, `local_search_pass_limit` を追加。
* stdout は採用候補の操作列のみを維持。

### 追加 result JSON

* `sa_iter_limit`
* `local_search_pass_limit`

### 確認結果: SA 8000

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 43,871
* 50ケース換算: 14,623.67
* 平均スコア: 292.47
* 中央値: 250.5
* 最大スコア: 989
* 最小スコア: 62
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 139
* `route_bias_selected = true` seed数: 139/150
* `route_bias_selected_gain` 合計/平均/最大: 3,027 / 20.18 / 91
* `candidate_current_score` 合計: 46,919
* `candidate_route_bias_score` 合計: 43,892
* `sa_gain` 合計: 657
* `sa_best_update_count` 合計: 242
* `sa_accept_count` 合計: 242,999
* `sa_improve_count` 合計: 143,111
* 実行時間 平均/最大/95パーセンタイル: 1.0752s / 2.4300s / 1.7577s

### 確認結果: SA 10000

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 43,933
* 50ケース換算: 14,644.33
* 平均スコア: 292.89
* 中央値: 248.0
* 最大スコア: 975
* 最小スコア: 62
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* 最小 slack: 139
* `route_bias_selected = true` seed数: 141/150
* `route_bias_selected_gain` 合計/平均/最大: 2,961 / 19.74 / 92
* `candidate_current_score` 合計: 46,911
* `candidate_route_bias_score` 合計: 43,950
* `sa_gain` 合計: 765
* `sa_best_update_count` 合計: 267
* `sa_accept_count` 合計: 300,777
* `sa_improve_count` 合計: 176,497
* 実行時間 平均/最大/95パーセンタイル: 1.0842s / 2.4455s / 1.8323s

### 比較

| 指標            |  baseline |   SA 8000 |  SA 10000 |
| ------------- | --------: | --------: | --------: |
| daily 合計      |    44,046 |    43,871 |    43,933 |
| baseline差分    |         - |      -175 |      -113 |
| 50ケース換算       | 14,682.00 | 14,623.67 | 14,644.33 |
| 平均            |    293.64 |    292.47 |    292.89 |
| 最大            |       989 |       989 |       975 |
| route_bias採用数 |       139 |       139 |       141 |
| time平均        |   1.0247s |   1.0752s |   1.0842s |
| time最大        |   2.1567s |   2.4300s |   2.4455s |

### 8000 vs 10000 seed差分

* 10000 が改善: 35 seed
* 8000 が改善: 44 seed
* 同値: 71 seed
* 10000 - 8000 の差分合計: +62

### 考察

* SA 反復回数増加は有効で、8000 は新 baseline 44,046 から 43,871 へ改善した。
* 10000 は `sa_gain` や `sa_best_update_count` は増えるが、最終的な候補比較後スコアでは 8000 より悪い。
* 現時点では `SA_ITER = 8000` を採用候補とするのがよい。
* ただし、実行時間最大が 2.43s とローカルでは危険域である。
* 次は提出用に重い分析ログを無効化し、スコアを維持したまま実行時間を安全側に戻すのがよい。

## 2026-05-30 TODO: 右回り・直進継続寄せ候補を採用する

### 変更内容

* 現行1マクロ圧縮候補と route_bias 1マクロ圧縮候補を両方生成。
* 各候補について `score`, `A`, `expanded`, `completed`, `slack` を評価。
* `completed`, `A <= T`, `expanded <= T` を満たす safe 候補を優先し、両方 safe なら score が小さい方を採用。
* 同点なら現行候補を採用。
* stdout は採用候補の操作列のみを出力。
* result JSON の `score`, `A`, `expanded`, `completed`, `slack` は採用候補に対する値に変更。

### 追加 result JSON

* `route_bias_selected`
* `route_bias_selected_gain`
* `candidate_current_score`
* `candidate_route_bias_score`
* `candidate_current_completed`
* `candidate_route_bias_completed`
* `candidate_current_A`
* `candidate_route_bias_A`
* `candidate_current_expanded`
* `candidate_route_bias_expanded`
* `candidate_current_slack`
* `candidate_route_bias_slack`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 44,046
* 50ケース換算: 14,682.00
* 平均スコア: 293.64
* 中央値: 248.0
* 最大スコア: 989
* 最小 slack: 139
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* `route_bias_selected = true` seed数: 139/150
* `route_bias_selected_gain` 合計/平均/最大: 3,001 / 20.01 / 89
* `candidate_current_score` 合計: 47,069
* `candidate_route_bias_score` 合計: 44,068
* 良い方採用後 score 合計: 44,046
* 実行時間 平均/最大/95パーセンタイル: 1.0247s / 2.1567s / 1.5850s

### 比較

| 指標       |      現行候補 | route_bias候補 |     良い方採用 |
| -------- | --------: | -----------: | --------: |
| daily 合計 |    47,069 |       44,068 |    44,046 |
| 50ケース換算  | 15,689.67 |    14,689.33 | 14,682.00 |
| 平均       |    313.79 |       293.79 |    293.64 |
| 最大       |     1,065 |          989 |       989 |
| 最小 slack |       132 |          139 |       139 |

### route_bias 採用状況

* route_bias 採用: 139 seed
* 現行候補採用: 11 seed
* 改善 seed: 139
* 同値 seed: 5
* route_bias 悪化 seed: 6

### 改善分布

|  gain | seed数 |
| ----: | ----: |
|  51以上 |    14 |
| 21〜50 |    35 |
| 11〜20 |    40 |
|  1〜10 |    50 |
|     0 |     5 |
|     負 |     6 |

### 改善が大きい seed

| seed | 採用score |    現行 | route_bias | gain |
| ---: | ------: | ----: | ---------: | ---: |
|  138 |     717 |   806 |        717 |   89 |
|   32 |     955 | 1,035 |        955 |   80 |
|  136 |     632 |   712 |        632 |   80 |
|   34 |     570 |   646 |        570 |   76 |
|  130 |     989 | 1,065 |        989 |   76 |
|   58 |     246 |   315 |        246 |   69 |
|   55 |     657 |   723 |        657 |   66 |
|   63 |     936 |   998 |        936 |   62 |

### 現行候補が採用された seed

| seed | 採用score |  現行 | route_bias | gain |
| ---: | ------: | --: | ---------: | ---: |
|   33 |     346 | 346 |        350 |   -4 |
|   56 |     273 | 273 |        275 |   -2 |
|   65 |     127 | 127 |        132 |   -5 |
|   77 |     149 | 149 |        149 |    0 |
|   84 |     149 | 149 |        149 |    0 |
|   87 |     229 | 229 |        232 |   -3 |
|   93 |     126 | 126 |        126 |    0 |
|   98 |     122 | 122 |        128 |   -6 |
|  112 |     120 | 120 |        122 |   -2 |
|  115 |     261 | 261 |        261 |    0 |
|  141 |      96 |  96 |         96 |    0 |

### 考察

* 右回り・直進継続寄せ候補の採用は大きく有効。
* daily 合計は 47,069 から 44,046 へ改善し、50ケース換算では 15,689.67 から 14,682.00 へ改善した。
* route_bias候補単体でも 44,068 と強く、現行候補との良い方採用でさらに 22 改善した。
* route_bias候補は 139/150 seed で採用され、重い seed にも大きく効いている。
* completed, `A <= T`, `expanded <= T` は全 seed で成立しており、安全性も問題ない。
* 一方で実行時間最大が 2.1567s と少し危険域に入っている。
* 次は提出前に、不要な分析ログや重い分析処理を無効化するフラグを追加し、実行時間を安全側に戻すのがよい。

### 提出結果

- submit score: 15,454
- submit time: 421 ms
- rank: 509
- relative score: 31,976,588,941
- 前回提出 score: 16,406
- submit score 差分: -952
- 前回順位: 564
- 順位差分: 564 -> 509
- 前回 relative score: 31,014,393,476
- relative score 差分: +962,195,465

### 提出後考察

- 右回り・直進継続寄せ候補の採用は、提出でも明確に改善した。
- local 50ケース換算 14,682.00 に対し、提出 score は 15,454 でやや高めだが、前回提出 16,406 から十分改善。
- 実行時間は 421 ms で提出上は安全圏。
- route_bias 方針は有効と判断し、今後はこの版を新 baseline とする。

## 2026-05-30 TODO: 経路生成時点で右回り・直進継続に寄せる

### 変更内容

* 現行のタスク順序・局所探索・SAは変更せず、同じタスク順序から右回り・直進継続寄せの候補操作列を別生成。
* 全点間最短距離を使い、最短距離を保てる次マスの中から、直進、右折、Uターン、左折の順で優先する移動生成を追加。
* 右回り寄せ候補に対して、既存の1マクロ候補分析と1マクロ試験圧縮を実施。
* 右回り寄せ候補の `completed`, `expanded`, `slack` を確認。
* `FFR`, `FFFR`, `FFFFR`, `FFFFRF` の非重複出現回数を出力。
* stdout、score、A、expanded、completed、既存1マクロ圧縮処理は変更なし。

### 追加 result JSON

* `route_bias_enabled`
* `route_bias_base_len`
* `route_bias_macro_best_len`
* `route_bias_macro_best_occ`
* `route_bias_macro_best_saving`
* `route_bias_output_len_before_macro`
* `route_bias_output_len_after_macro`
* `route_bias_actual_saving`
* `route_bias_gain_vs_current`
* `route_bias_completed`
* `route_bias_expanded`
* `route_bias_slack`
* `route_bias_pattern_ffr_occ`
* `route_bias_pattern_fffr_occ`
* `route_bias_pattern_ffffr_occ`
* `route_bias_pattern_ffffrf_occ`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 47,069
* 50ケース換算: 15,689.67
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* `route_bias_completed` true seed数: 150/150
* `route_bias_base_len` 合計/平均/最大: 68,644 / 457.63 / 1,619
* 現行 `macro_output_len_before` 合計/平均/最大: 70,563 / 470.42 / 1,657
* `route_bias_macro_best_saving` 合計/平均/最大: 24,576 / 163.84 / 664
* 現行 `macro_best_saving` 合計/平均/最大: 23,494 / 156.63 / 628
* `route_bias_actual_saving` 合計/平均/最大: 24,576 / 163.84 / 664
* `route_bias_output_len_after_macro` 合計/平均/最大: 44,068 / 293.79 / 989
* `route_bias_gain_vs_current` 合計/平均/最大: 3,001 / 20.01 / 89
* `route_bias_gain_vs_current > 0` seed数: 139/150
* `route_bias_gain_vs_current = 0` seed数: 5/150
* `route_bias_gain_vs_current < 0` seed数: 6/150
* `route_bias_slack` 最小: 139
* `route_bias_pattern_ffr_occ` 合計/平均/最大: 3,579 / 23.86 / 86
* `route_bias_pattern_fffr_occ` 合計/平均/最大: 2,755 / 18.37 / 72
* `route_bias_pattern_ffffr_occ` 合計/平均/最大: 2,104 / 14.03 / 58
* `route_bias_pattern_ffffrf_occ` 合計/平均/最大: 2,034 / 13.56 / 54
* 実行時間 平均/最大/95パーセンタイル: 1.0268s / 2.1378s / 1.5769s

### 改善内訳

| 指標             |     現行 | route_bias |     差分 |
| -------------- | -----: | ---------: | -----: |
| 圧縮前基本操作列合計     | 70,563 |     68,644 | -1,919 |
| 1マクロ saving 合計 | 23,494 |     24,576 | +1,082 |
| 圧縮後出力長合計       | 47,069 |     44,068 | -3,001 |

### seed別差分

* 改善 seed: 139
* 同値 seed: 5
* 悪化 seed: 6
* 最大改善: seed 138, 806 -> 717, -89
* 最大悪化: seed 98, 122 -> 128, +6

### 改善が大きい seed

| seed | 現行score | route_bias後 | gain |
| ---: | ------: | ----------: | ---: |
|  138 |     806 |         717 |   89 |
|   32 |   1,035 |         955 |   80 |
|  136 |     712 |         632 |   80 |
|   34 |     646 |         570 |   76 |
|  130 |   1,065 |         989 |   76 |
|   58 |     315 |         246 |   69 |
|   55 |     723 |         657 |   66 |
|   63 |     998 |         936 |   62 |

### 考察

* 右回り・直進継続寄せは非常に有望。
* 後処理の `L -> RRR` 変換は daily 合計で大きく悪化したが、経路生成時点で寄せる方式では daily 合計で 3,001 相当改善した。
* 改善は、基本操作列長の短縮 `70,563 -> 68,644` と、1マクロ saving 増加 `23,494 -> 24,576` の両方から来ている。
* 右回り・直進継続寄せは、単にマクロ一致率を上げるだけでなく、移動経路自体も短くしている。
* `route_bias_completed` は 150/150、`expanded <= T` も全 seed で成立しており、安全性も高い。
* 悪化 seed は 6/150 のみで、最大悪化も +6 と小さい。
* 次は、現行候補と右回り寄せ候補を比較し、score が小さい方を採用するアンサンブル実装へ進むのがよい。
* route_bias 候補を全採用した場合の推定 daily 合計は 44,068。
* 現行候補と route_bias 候補の良い方を採用した場合の推定 daily 合計は 44,046。
* 分析処理が重くなっているため、提出前には不要な分析ログを無効化する方針も検討する。


## 2026-05-30 TODO: R縛り操作列のマクロ圧縮効果を分析する

### 変更内容

* 圧縮前の基本操作列に対して、`L -> RRR` 変換した R縛り候補列を生成。
* R縛り候補列に対して、既存の `macro_best_*` と同じ非重複出現回数・saving式でマクロ候補分析を実施。
* R縛り候補列に対して、1マクロ後処理圧縮を試験適用し、出力長・actual saving・現行出力との差分を出力。
* R縛り候補について、`expanded`, `slack`, `completed` を軽く確認。
* `FFR`, `FFFR`, `FFFFR`, `FFFFRF` の非重複出現回数も出力。
* stdout、score、A、expanded、completed、既存1マクロ圧縮処理は変更なし。

### 追加 result JSON

* `r_only_l_count`
* `r_only_base_len`
* `r_only_len_increase`
* `r_only_macro_best_len`
* `r_only_macro_best_occ`
* `r_only_macro_best_saving`
* `r_only_output_len_before_macro`
* `r_only_output_len_after_macro`
* `r_only_actual_saving`
* `r_only_gain_vs_current`
* `r_only_expanded`
* `r_only_slack`
* `r_only_completed`
* `r_only_pattern_ffr_occ`
* `r_only_pattern_fffr_occ`
* `r_only_pattern_ffffr_occ`
* `r_only_pattern_ffffrf_occ`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 47,069
* 50ケース換算: 15,689.67
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* `r_only_completed` true seed数: 150/150
* `r_only_slack` 最小: 110
* `r_only_len_increase` 合計/平均/最大: 9,566 / 63.77 / 258
* `r_only_macro_best_saving` 合計/平均/最大: 24,252 / 161.68 / 628
* `r_only_actual_saving` 合計/平均/最大: 24,252 / 161.68 / 628
* `r_only_gain_vs_current` 合計/平均/最大: -8,808 / -58.72 / -6
* `r_only_gain_vs_current > 0` seed数: 0/150
* `r_only_pattern_ffr_occ` 合計/平均/最大: 6,641 / 44.27 / 169
* `r_only_pattern_fffr_occ` 合計/平均/最大: 4,880 / 32.53 / 133
* `r_only_pattern_ffffr_occ` 合計/平均/最大: 3,671 / 24.47 / 113
* `r_only_pattern_ffffrf_occ` 合計/平均/最大: 2,171 / 14.47 / 59
* 実行時間 平均/最大/95パーセンタイル: 1.1962s / 2.3857s / 1.8689s

### `r_only_macro_best_len` 分布

| len | seed数 |
| --: | ----: |
|   2 |     2 |
|   3 |    86 |
|   4 |    48 |
|   5 |    11 |
|   6 |     2 |
|   7 |     1 |

### 現行 `macro_best_len` 分布

| len | seed数 |
| --: | ----: |
|   2 |    18 |
|   3 |   101 |
|   4 |    27 |
|   5 |     4 |

### 考察

* 単純な `L -> RRR` によるR縛り後処理は明確に悪化した。
* R縛りにより `macro_best_saving` は合計 23,494 から 24,252 へ増えたが、基本操作列長の増加が合計 9,566 と大きすぎた。
* その結果、R縛り1マクロ圧縮後の出力長は現行より daily 合計で 8,808 悪化した。
* `r_only_gain_vs_current > 0` の seed は 0/150 であり、単純な後処理R縛りは撤退と判断する。
* 一方で、`FFR`, `FFFR`, `FFFFR`, `FFFFRF` は多く出現しており、右回り系マクロ自体の可能性は残る。
* 次に試すなら、既存経路を後からR縛りにするのではなく、経路生成時点で右回り・直進継続・`FFFFR` 系に寄せる方式を検討する。
* 分析処理が重くなっており最大 time が 2.3857s のため、提出前には分析ログを無効化するフラグ追加または分析コード削除が必要。

## 2026-05-30 TODO: 既存1マクロの使用区間を打ち切る2フェーズ再構成を分析する

### 変更内容

* 1マクロ後処理圧縮後の最終出力列に対して、2フェーズ切替分析を追加。
* 既存出力列上の `P` 直後を `cut` 候補とし、`cut` 以降の既存 `P` を展開に戻して後半区間を分析。
* `lost_p_saving = cut以降のP個数 * (macro1_len - 1)` とし、2個目マクロ候補の saving との差分を `macro2_switch_best_net_saving` として出力。
* 後半の2個目マクロ候補は `F/R/L/S` の基本操作のみ。
* stdout、score、A、expanded、completed、既存1マクロ圧縮処理は変更なし。

### 追加 result JSON

* `macro2_switch_best_net_saving`
* `macro2_switch_best_cut`
* `macro2_switch_second_saving`
* `macro2_switch_lost_p_saving`
* `macro2_switch_best_len`
* `macro2_switch_best_occ`
* `macro2_switch_candidate_count`
* `macro2_switch_profitable_count`
* `macro2_switch_eval_count`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 47,069
* 50ケース換算: 15,689.67
* 平均スコア: 313.79
* 中央値: 272.5
* 最大スコア: 1,065
* 最小 slack: 132
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* `macro2_switch_best_net_saving` 合計/平均/最大: 165 / 1.10 / 13
* `macro2_switch_best_net_saving > 0` seed数: 49/150
* `macro2_switch_second_saving` 合計/平均/最大: 3,998 / 26.65 / 481
* `macro2_switch_lost_p_saving` 合計/平均/最大: 3,833 / 25.55 / 474
* `macro2_switch_eval_count` 平均/最大: 57.23 / 80
* 実行時間 平均/最大/95パーセンタイル: 1.1714s / 2.5617s / 1.8573s

### net saving 分布

| net saving | seed数 |
| ---------: | ----: |
|          0 |   101 |
|          1 |    13 |
|          2 |    15 |
|        3〜5 |    10 |
|       6〜10 |    10 |
|      11〜20 |     1 |
|       21以上 |     0 |

### net saving が大きい seed

| seed | score | net | second | lost | len | occ | cut |
| ---: | ----: | --: | -----: | ---: | --: | --: | --: |
|  136 |   712 |  13 |    208 |  195 |   3 | 106 | 348 |
|  135 |   598 |   9 |    175 |  166 |   4 |  60 | 347 |
|  120 |   567 |   8 |     52 |   44 |   4 |  19 | 504 |
|   14 |   792 |   8 |     94 |   86 |   4 |  33 | 591 |
|   32 |  1035 |   7 |    481 |  474 |   4 | 162 | 226 |
|   60 |   681 |   7 |    166 |  159 |   7 |  29 | 522 |
|  142 |   228 |   7 |     42 |   35 |   5 |  12 | 115 |
|  111 |   390 |   7 |     34 |   27 |   3 |  19 | 304 |
|  103 |   663 |   7 |    277 |  270 |   4 |  94 | 224 |
|  137 |   490 |   6 |    160 |  154 |   4 |  55 | 208 |

### 考察

* 2フェーズ切替は positive ではあるが、改善幅は小さい。
* `macro2_switch_second_saving` 合計は 3,998 あるが、既存 `P` を展開に戻す損失 `macro2_switch_lost_p_saving` が 3,833 あり、差し引き net は 165 に留まる。
* `macro2_switch_best_net_saving > 0` は 49/150 seed だが、ほとんどが小さい改善であり、最大でも 13。
* 単純に既存1マクロを途中で打ち切って2個目マクロに切り替えるだけでは、実装コストに対して改善が小さい。
* 既存1マクロの `P` がすでに効率よく使われているため、それを捨てる損失が大きい。
* 次は、既存1マクロを捨てるのではなく、記録中 `P` を利用して既存マクロを材料に新しい長いマクロを構築する再帰的・多層マクロ構築を分析するのが有望。
* 分析処理が重くなっており最大 time が 2.56s のため、提出前には分析ログを無効化するフラグ追加または分析コード削除が必要。

## 2026-05-30 TODO: 安全区間に限定した2個目マクロ候補を分析する

### 変更内容

* 1マクロ後処理圧縮後の最終出力列に対して、安全区間限定の2個目マクロ候補分析を追加。
* 安全区間は、最終出力列における最後の既存 `P` より後ろの区間とした。
* 候補部分列は `F/R/L/S` の基本操作のみ。
* 既存 `macro_best_*` と同じ非重複出現回数・saving式で分析。
* stdout、score、A、expanded、completed、既存1マクロ圧縮処理は変更なし。

### 追加 result JSON

* `macro2_safe_best_len`
* `macro2_safe_best_occ`
* `macro2_safe_best_saving`
* `macro2_safe_best_start`
* `macro2_safe_candidate_count`
* `macro2_safe_profitable_count`
* `macro2_safe_region_count`
* `macro2_safe_region_len`
* `macro2_safe_basic_only`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 47,069
* 50ケース換算: 15,689.67
* 平均スコア: 313.79
* 中央値: 272.5
* 最大スコア: 1,065
* 最小 slack: 132
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* `macro2_safe_best_saving` 合計/平均/最大: 9 / 0.06 / 4
* `macro2_safe_best_saving > 0` seed数: 4/150
* `macro2_safe_region_len` 平均/最小/最大: 3.49 / 1 / 27
* `macro2_safe_candidate_count` 合計/平均/最大: 1,605 / 10.70 / 310
* `macro2_safe_profitable_count` 合計/平均/最大: 29 / 0.19 / 12
* 実行時間 平均/最大/95パーセンタイル: 1.0056s / 1.8441s / 1.4695s

### saving が出た seed

| seed | score | safe saving | len | occ | safe region len | basic saving | 全体 macro2 saving |
| ---: | ----: | ----------: | --: | --: | --------------: | -----------: | ---------------: |
|   19 |   548 |           4 |   3 |   4 |              27 |           55 |               55 |
|   18 |   164 |           2 |   3 |   3 |              13 |           22 |               22 |
|   87 |   229 |           2 |   5 |   2 |              25 |           23 |               23 |
|  144 |   223 |           1 |   4 |   2 |              15 |           34 |               34 |

### 考察

* 最後の既存 `P` より後ろだけを安全区間にする制約では、2個目マクロ候補はほぼ残らなかった。
* `macro2_safe_best_saving` 合計は 9 に留まり、前回の `macro2_basic_best_saving` 合計 4,993 と比べて極めて小さい。
* 安全区間の平均長は 3.49 と短く、登録コスト `M ... M` を回収できるだけの繰り返しがほぼ存在しない。
* したがって、「既存Pを完全に使い切った末尾だけで2個目マクロを使う」方式は撤退と判断する。
* 一方で、1マクロ適用後の出力列全体には `macro2_best_saving` 合計 5,434、基本操作のみでも 4,993 の余地が残っている。
* 次は、既存1マクロの使用区間を途中で打ち切り、後半を2個目マクロで再圧縮する2フェーズ再構成を分析するのがよい。
* 具体的には、ある切替位置までは既存1マクロを使い、以降の既存 `P` は展開済みの基本操作に戻した上で、新しい2個目マクロ候補を探す方式を検討する。


## 2026-05-30 TODO: 区間分割型の複数マクロ候補分析を行う

### 変更内容

* 圧縮前の基本操作列に対して、区間分割型の複数マクロ候補分析を追加。
* 候補を `[start_pos, end_pos)` の有効区間つき候補として扱い、非重複区間DPで最大4フェーズまでの推定 saving を計算。
* 全出現候補に加え、prefix / suffix / 小さめの連続ブロック候補も生成。
* stdout、score、A、expanded、completed、既存1マクロ圧縮処理は変更なし。

### 追加 result JSON

* `multi_macro_candidate_count`
* `multi_macro_profitable_count`
* `multi_macro_best_saving_2`
* `multi_macro_best_saving_3`
* `multi_macro_best_saving_4`
* `multi_macro_best_phase_count_2`
* `multi_macro_best_phase_count_3`
* `multi_macro_best_phase_count_4`
* `multi_macro_best_uses_split_interval`
* `multi_macro_best_max_phase_len`
* `multi_macro_top_candidate_saving`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 合計スコア: 47,069
* 50ケース換算: 15,689.67
* 平均スコア: 313.79
* 中央値: 272.5
* 最大スコア: 1,065
* 最小 slack: 132
* completed: 150/150
* `V == M`, `A <= T`, `expanded <= T`: 150/150
* `multi_macro_best_saving_2` 合計/平均/最大: 23,505 / 156.70 / 628
* `multi_macro_best_saving_3` 合計/平均/最大: 23,509 / 156.73 / 628
* `multi_macro_best_saving_4` 合計/平均/最大: 23,510 / 156.73 / 628
* `multi_macro_top_candidate_saving` 合計/平均/最大: 23,494 / 156.63 / 628
* 実行時間 平均/最大/95パーセンタイル: 1.0082s / 1.8050s / 1.4230s

### フェーズ数分布

| 指標                               | 分布                                                              |
| -------------------------------- | --------------------------------------------------------------- |
| `multi_macro_best_phase_count_2` | 1フェーズ: 145 seed / 2フェーズ: 5 seed                                 |
| `multi_macro_best_phase_count_3` | 1フェーズ: 142 seed / 2フェーズ: 2 seed / 3フェーズ: 6 seed                 |
| `multi_macro_best_phase_count_4` | 1フェーズ: 142 seed / 2フェーズ: 2 seed / 3フェーズ: 4 seed / 4フェーズ: 2 seed |

### 1候補との差分

| 比較           | 追加 gain 合計 | 改善 seed数 | 最大追加 gain |
| ------------ | ---------: | -------: | --------: |
| 2フェーズ vs 1候補 |        +11 |    5/150 |        +6 |
| 3フェーズ vs 1候補 |        +15 |    7/150 |        +6 |
| 4フェーズ vs 1候補 |        +16 |    7/150 |        +6 |

### 考察

* 今回の区間分割型候補分析では、複数フェーズにしても既存の1マクロ候補からほとんど伸びなかった。
* `multi_macro_top_candidate_saving` 合計は 23,494 で、既存の `macro_best_saving` 合計と一致する。
* `multi_macro_best_saving_4` 合計は 23,510 であり、1候補との差分は daily 合計 +16 に留まる。
* ほとんどの seed で最適なフェーズ数は 1 であり、非重複区間DPは実質的に既存1マクロを再発見している。
* 圧縮前の基本操作列を非重複区間に分ける方式では、最強の1マクロ候補が広い区間を覆ってしまい、追加候補が入りにくい。
* 前回の `macro2_best_saving` 合計 5,434 は、1マクロ適用後の `M` / `P` を含む出力列に対する追加圧縮余地であり、今回の基本操作列ベースの区間DPとは異なる構造を見ている。
* したがって、現時点では区間分割型2マクロ実適用へ進む優先度は低い。
* 次は、1マクロ適用後の出力列を対象に、既存 `P` を壊さない、または壊しても再構成する形で2個目マクロを扱う方針が有望。
* 特に、安全区間限定の2個目マクロ適用、または既存マクロを材料にする再帰的・多層マクロ構築を検討する価値が高い。


## 2026-05-30 TODO: 1マクロ適用後の追加マクロ候補分析を行う

### 変更内容

* 1マクロ後処理圧縮後の最終出力列に対して、追加マクロ候補分析を追加。
* 既存の `macro_best_*` と同じ非重複出現回数・saving式で `macro2_*` を計算。
* 最良候補に `M` / `P` が含まれるかを `macro2_contains_macro_op` として出力。
* 基本操作のみ候補の最良値として `macro2_basic_*` も追加。
* stdout、score、A、expanded、completed、既存1マクロ圧縮処理は変更なし。

### 追加 result JSON

* `macro2_best_len`
* `macro2_best_occ`
* `macro2_best_saving`
* `macro2_best_start`
* `macro2_candidate_count`
* `macro2_profitable_count`
* `macro2_contains_macro_op`
* `macro2_basic_best_len`
* `macro2_basic_best_occ`
* `macro2_basic_best_saving`
* `macro2_basic_profitable_count`

### 確認結果

* `cargo build --release` => OK
* quick seed で stderr JSON を確認 => OK
* `python .\simulator.py` => OK
* daily 150ケースで `completed` 全 true => OK
* daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
* daily 合計スコア: 47,069
* 50ケース換算: 15,689.67
* 平均スコア: 313.79
* 中央値: 272.5
* 最大スコア: 1,065
* 最小 slack: 132
* `macro2_best_saving` 合計/平均/最大: 5,434 / 36.23 / 132
* `macro2_contains_macro_op = true` seed数: 58/150
* `macro2_basic_best_saving` 合計/平均/最大: 4,993 / 33.29 / 132
* `macro2_best_saving > 0`: 150/150
* `macro2_basic_best_saving > 0`: 150/150

### 実行時間

* 平均 time: 0.9578s
* 最大 time: 1.9657s
* 95パーセンタイル time: 1.3432s

### `macro2_best_len` 分布

| len | seed数 |
| --: | ----: |
|   2 |    55 |
|   3 |    72 |
|   4 |    15 |
|   5 |     5 |
|   6 |     1 |
|  13 |     1 |
|  28 |     1 |

### `macro2_basic_best_len` 分布

| len | seed数 |
| --: | ----: |
|   2 |    67 |
|   3 |    68 |
|   4 |    13 |
|   5 |     2 |

### `macro2_best_saving` 分布

| saving  | seed数 |
| ------- | ----: |
| 1〜10    |     7 |
| 11〜20   |    36 |
| 21〜50   |    73 |
| 51〜100  |    31 |
| 101〜200 |     3 |
| 201以上   |     0 |

### saving が大きい seed

| seed | score | saving | len | occ | M/P含む | basic saving |
| ---: | ----: | -----: | --: | --: | ----: | -----------: |
|   63 |   998 |    132 |   3 |  68 | false |          132 |
|   32 |  1035 |    122 |   3 |  63 |  true |          103 |
|  130 |  1065 |    107 |   2 | 110 | false |          107 |
|   14 |   792 |    100 |   3 |  52 |  true |           91 |
|   82 |   872 |     98 |   3 |  51 | false |           98 |
|  138 |   806 |     98 |   3 |  51 | false |           98 |
|  136 |   712 |     96 |   3 |  50 | false |           96 |
|   73 |   479 |     84 |   3 |  44 | false |           84 |
|   71 |   747 |     78 |   3 |  41 |  true |           75 |
|  103 |   663 |     78 |   3 |  41 |  true |           57 |

### 考察

* 1マクロ後処理圧縮後にも、追加マクロ候補は明確に残っている。
* `macro2_best_saving` は全 seed で正であり、合計 5,434 と無視できない規模。
* 基本操作のみ候補でも合計 4,993 残っており、`M` / `P` を含まない範囲にも十分な繰り返しがある。
* 一方で、最良候補に `M` / `P` を含む seed が 58/150 あるため、出力列をさらに扱うにはマクロ仕様を意識した設計が必要。
* 特にこの問題では `P` は最後に登録されたマクロだけを再生するため、2個目マクロを途中で登録すると既存の `P` の意味が変わる。
* したがって、単純な2マクロ後処理圧縮をすぐ実装するのは危険。
* 次は、2個目マクロ適用方式の設計、または基本操作のみ候補に限定した安全な追加圧縮可能性を検討するのがよい。
* 今回の分析は score を変えないが実行時間は増えるため、提出直前には `macro2_*` 分析を無効化するか削除する選択肢もある。


## 2026-05-30 TODO: 1マクロ後処理圧縮を導入

### 変更内容

- 最終基本操作列に対して、1種類のマクロだけを使う後処理圧縮を追加。
- `macro_best_*` の最良候補を使い、1回目を `M + pattern + M`、2回目以降を `P` に置換。
- 圧縮後の出力列をマクロ仕様込みで再シミュレーションし、安全な場合のみ採用。
- 不安全な場合は圧縮前の操作列にフォールバック。
- 既存探索、`ls_*`, `sa_*`, `macro_best_*`, simulator.py は維持。

### 追加 result JSON

- `macro_applied`
- `macro_actual_saving`
- `macro_output_len_before`
- `macro_output_len_after`
- `macro_expanded_len_after`
- `macro_apply_occ`

### 比較対象 baseline

- pass=32 + SA 5000 温度下げ 4:6
- daily 合計スコア: 70,563
- 50ケース換算: 23,521.00
- 平均スコア: 470.42
- 最小 slack: 132
- completed: 150/150
- 提出スコア: 25,035
- 提出実行時間: 201 ms

### 確認結果

- `cargo build --release` => OK
- quick seed で stderr JSON を確認 => OK
- `python .\simulator.py` => OK
- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 132
- `macro_applied` 全 true => OK
- `macro_actual_saving == macro_best_saving` 全 seed => OK

### 結果

| 指標 | baseline | 1マクロ圧縮後 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 70,563 | 47,069 | -23,494 |
| 50ケース換算 | 23,521.00 | 15,689.67 | -7,831.33 |
| 平均スコア | 470.42 | 313.79 | -156.63 |
| 中央値 | 385.5 | 272.5 | -113.0 |
| 最大スコア | 1,659 | 1,065 | -594 |
| 最小 slack | 132 | 132 | 0 |

### マクロ圧縮ログ

| 指標 | 値 |
|---|---:|
| `macro_best_saving` 合計 | 23,494 |
| `macro_actual_saving` 合計 | 23,494 |
| `macro_applied` | 150/150 |
| `macro_output_len_before` 合計 | 70,563 |
| `macro_output_len_after` 合計 | 47,069 |

### saving が大きい seed

| seed | 圧縮前 | 圧縮後 | saving | len | occ |
|---:|---:|---:|---:|---:|---:|
| 82 | 1500 | 872 | 628 | 4 | 211 |
| 32 | 1657 | 1035 | 622 | 3 | 313 |
| 130 | 1623 | 1065 | 558 | 3 | 281 |
| 60 | 1228 | 681 | 547 | 4 | 184 |
| 63 | 1452 | 998 | 454 | 4 | 153 |
| 136 | 1160 | 712 | 448 | 4 | 151 |
| 75 | 1138 | 700 | 438 | 3 | 221 |
| 71 | 1181 | 747 | 434 | 3 | 219 |
| 138 | 1216 | 806 | 410 | 3 | 207 |
| 103 | 1063 | 663 | 400 | 3 | 202 |

### 実行時間

- 平均 time: 0.8644s
- 最大 time: 1.6111s
- 95パーセンタイル time: 1.1498s

### 考察

- 1マクロ後処理圧縮は非常に有効。
- 推定 `macro_best_saving` と実際の `macro_actual_saving` が全 seed で一致した。
- daily 合計で -23,494 改善し、50ケース換算でも -7,831.33 と大幅改善。
- 全 seed で `completed`, `A <= T`, `expanded <= T` を維持しており、安全性も問題ない。
- 重い seed に特に大きく効いている。
- 次は提出して効果確認する価値が高い。
- その後は、複数マクロ、マクロ適用後の再分析、またはマクロを意識した経路・順序設計を検討する。

### 提出結果

- 提出スコア: 16,406
- 実行時間: 180 ms
- 暫定順位: 334 位
- 相対スコア: 31,014,393,476

### 提出結果の考察

- 前回提出の `pass=32 + SA 5000 温度下げ 4:6` は、提出スコア 25,035、実行時間 201 ms。
- 今回提出では、提出スコアが 25,035 -> 16,406 となり、絶対スコアは 8,629 改善した。
- ローカル50ケース換算は 23,521.00 -> 15,689.67 で 7,831.33 改善しており、提出絶対スコアにも大幅改善として反映された。
- 1マクロ後処理圧縮はローカル・提出の両方で非常に有効と判断する。
- 実行時間は 180 ms で、前回提出 201 ms よりむしろ軽く、時間面も問題ない。
- 相対スコアと順位は他参加者の提出状況で変動するため参考値として扱う。
- 次は、1マクロ適用後の残り操作列に対する追加マクロ候補分析へ進むのが自然。

## 2026-05-30 TODO: 操作列のマクロ候補分析を追加

### 変更内容

- 最終操作列に対して、1マクロ化した場合の候補分析を追加。
- 対象部分列長は `MACRO_MIN_LEN = 2` から `MACRO_MAX_LEN = 30`。
- 非重複出現回数 `occ` を数え、`saving = (occ - 1) * (len - 1) - 2` を計算。
- 出力操作列、score、探索挙動、simulator.py は変更なし。
- result JSON に以下を追加。
  - `macro_best_len`
  - `macro_best_occ`
  - `macro_best_saving`
  - `macro_best_start`
  - `macro_candidate_count`
  - `macro_profitable_count`

### 比較対象 baseline

- pass=32 + SA 5000 温度下げ 4:6
- daily 合計スコア: 70,563
- 50ケース換算: 23,521.00
- 平均スコア: 470.42
- 最小 slack: 132
- completed: 150/150
- 提出スコア: 25,035
- 提出実行時間: 201 ms

### 確認結果

- `cargo build --release` => OK
- quick seed で stderr JSON を確認 => OK
- `python .\simulator.py` => OK
- `result.csv` に `macro_*` 列が追加されること => OK
- daily 150ケースで既存スコアと一致すること => OK
- daily 合計スコア: 70,563
- 50ケース換算: 23,521.00
- 平均スコア: 470.42
- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 132

### マクロ候補分析結果

| 指標 | 値 |
|---|---:|
| `macro_best_saving` 合計 | 23,494 |
| `macro_best_saving` 平均 | 156.63 |
| `macro_best_saving` 最小 | 14 |
| `macro_best_saving` 最大 | 628 |
| `macro_best_saving > 0` seed | 150/150 |
| `macro_best_len` 平均 | 3.11 |
| `macro_best_occ` 平均 | 77.19 |
| `macro_profitable_count` 合計 | 125,178 |

### `macro_best_len` 分布

| len | seed数 |
|---:|---:|
| 2 | 18 |
| 3 | 101 |
| 4 | 27 |
| 5 | 4 |

### `macro_best_saving` 分布

| saving | seed数 |
|---|---:|
| 1〜50 | 17 |
| 51〜100 | 39 |
| 101〜200 | 56 |
| 201〜400 | 29 |
| 401以上 | 9 |

### saving が大きい seed

| seed | score | len | occ | saving |
|---:|---:|---:|---:|---:|
| 82 | 1500 | 4 | 211 | 628 |
| 32 | 1657 | 3 | 313 | 622 |
| 130 | 1623 | 3 | 281 | 558 |
| 60 | 1228 | 4 | 184 | 547 |
| 63 | 1452 | 4 | 153 | 454 |
| 136 | 1160 | 4 | 151 | 448 |
| 75 | 1138 | 3 | 221 | 438 |
| 71 | 1181 | 3 | 219 | 434 |
| 138 | 1216 | 3 | 207 | 410 |
| 103 | 1063 | 3 | 202 | 400 |

### 考察

- マクロ候補分析は非常に有望。
- 全 seed で `macro_best_saving > 0` の候補が見つかった。
- 推定削減量合計は 23,494 と大きく、1マクロ後処理圧縮に進む価値が高い。
- 最良候補の長さは 3 を中心に短いものが多く、出現回数が多い。
- 特に重い seed で大きな saving が出ており、マクロはスコア改善の主軸になり得る。
- 次は、推定ではなく実際に `M...M` / `P` を使って1マクロ圧縮を行い、圧縮後の `A`, `expanded`, `completed`, `score` を再計算する。

## 2026-05-30 TODO: 焼きなまし近傍比率を 4:6 に変更

### 変更内容

- 焼きなましの近傍比率を `swap:insert = 4:6` に変更。
- 温度、反復回数、山登り pass 数、Solver seed は変更なし。
  - `LOCAL_SEARCH_MAX_PASSES = 32`
  - `SA_ITERATIONS = 5000`
  - `SA_START_TEMP = 10.0`
  - `SA_END_TEMP = 0.5`
- swap / insert 別の SA ログは維持。

### 比較対象 baseline

- swap:insert = 5:5
- daily 合計スコア: 70,569
- 50ケース換算: 23,523.00
- 平均スコア: 470.46
- 最小 slack: 132
- completed: 150/150

### 結果

| 指標 | 5:5 | 4:6 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 70,569 | 70,563 | -6 |
| 50ケース換算 | 23,523.00 | 23,521.00 | -2.00 |
| 平均スコア | 470.46 | 470.42 | -0.04 |
| 中央値 | 385.5 | 385.5 | 0 |
| 最大スコア | 1,659 | 1,657 | -2 |
| 最小 slack | 132 | 132 | 0 |

### seed別差分

- 改善 seed: 28
- 悪化 seed: 28
- 同値 seed: 94
- 最大改善: seed 126, 929 -> 907, -22
- 最大悪化: seed 132, 750 -> 767, +17

### swap / insert 別ログ

| 指標 | swap | insert |
|---|---:|---:|
| trial count | 303,518 | 446,482 |
| trial比率 | 40.5% | 59.5% |
| accept count | 55,235 | 97,658 |
| trialあたりaccept率 | 18.2% | 21.9% |
| best update count | 63 | 128 |
| trialあたりbest更新率 | 0.0208% | 0.0287% |

### 考察

- 4:6 は 5:5 から daily 合計で -6 の小幅改善。
- ほぼ同等だが、現時点では SA 系の最良設定。
- insert の trial あたり best 更新率は swap より高いが、insert 寄りにした効果は小さい。
- 近傍比率の細かい調整は頭打ち気味。
- 次は提出、または操作列のマクロ候補分析に進む。

### 提出結果

- 提出スコア: 25,035
- 実行時間: 201 ms
- 暫定順位: 411 位
- 相対スコア: 20,886,408,375

### 提出結果の考察

- 前回提出の `LOCAL_SEARCH_MAX_PASSES = 32` は、提出スコア 25,321、実行時間 130 ms。
- 今回提出では、提出スコアが 25,321 -> 25,035 となり、絶対スコアは 286 改善した。
- ローカル50ケース換算は 23,699.00 -> 23,521.00 で 178.00 改善しており、提出絶対スコアにも改善として反映された。
- `pass=32 + SA 5000 温度下げ 4:6` はローカル・提出の両方で有効と判断する。
- 実行時間は 201 ms で、まだ十分余裕がある。
- 相対スコアと順位は他参加者の提出状況で変動するため参考値として扱う。
- 近傍比率の細かい調整は改善幅が小さくなっているため、次は操作列のマクロ候補分析へ進むのが自然。

## 2026-05-30 TODO: 焼きなまし近傍比率を 5:5 に戻す

### 変更内容

- 焼きなましの近傍比率を `swap:insert = 5:5` に戻した。
- 温度、反復回数、山登り pass 数、Solver seed は変更なし。
  - `LOCAL_SEARCH_MAX_PASSES = 32`
  - `SA_ITERATIONS = 5000`
  - `SA_START_TEMP = 10.0`
  - `SA_END_TEMP = 0.5`
- swap / insert 別の SA ログは維持。

### 比較対象 baseline

- swap:insert = 7:3
- daily 合計スコア: 70,612
- 50ケース換算: 23,537.33
- 平均スコア: 470.75
- 最小 slack: 132
- completed: 150/150

### 結果

| 指標 | 7:3 | 5:5復帰 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 70,612 | 70,569 | -43 |
| 50ケース換算 | 23,537.33 | 23,523.00 | -14.33 |
| 平均スコア | 470.75 | 470.46 | -0.29 |
| 中央値 | 385.5 | 385.5 | 0 |
| 最大スコア | 1,659 | 1,659 | 0 |
| 最小 slack | 132 | 132 | 0 |

### 以前の温度下げ版との比較

- 以前の 5:5 温度下げ版 daily 合計: 70,568
- 今回の 5:5 復帰 daily 合計: 70,569
- 差分は +1 のため、実質的に同等。

### swap / insert 別ログ

| 指標 | swap | insert |
|---|---:|---:|
| trial count | 375,897 | 374,103 |
| trial比率 | 50.1% | 49.9% |
| accept count | 68,014 | 81,757 |
| trialあたりaccept率 | 18.1% | 21.9% |
| best update count | 72 | 106 |
| trialあたりbest更新率 | 0.0192% | 0.0283% |

### 考察

- 7:3 より 5:5 の方が良い。
- 以前の温度下げ版ともほぼ一致しており、5:5 復帰は妥当。
- insert は trial あたりの best 更新率が swap より高く、SAでは insert も重要。
- 次に近傍比率を試すなら、insert 寄りの `swap:insert = 4:6` が候補。
- ただし改善幅は小さくなっているため、提出またはマクロ候補分析へ進む判断もあり。

## 2026-05-30 TODO: 焼きなましの近傍選択比率を swap 寄りに調整

### 変更内容

- 焼きなましの近傍選択を定数化。
  - `SA_SWAP_PROB_NUM = 7`
  - `SA_SWAP_PROB_DEN = 10`
- 近傍比率を `swap:insert = 7:3` に変更。
- 温度、反復回数、山登り pass 数、Solver seed は変更なし。
  - `LOCAL_SEARCH_MAX_PASSES = 32`
  - `SA_ITERATIONS = 5000`
  - `SA_START_TEMP = 10.0`
  - `SA_END_TEMP = 0.5`
- result JSON に swap / insert 別の SA ログを追加。
  - `sa_swap_trial_count`
  - `sa_insert_trial_count`
  - `sa_swap_accept_count`
  - `sa_insert_accept_count`
  - `sa_swap_best_update_count`
  - `sa_insert_best_update_count`

### 比較対象 baseline

- pass=32 + SA 5000 温度下げ版
- daily 合計スコア: 70,568
- 50ケース換算: 23,522.67
- 平均スコア: 470.45
- 最小 slack: 132
- completed: 150/150

### 確認結果

- `cargo build --release` => OK
- quick seed で stderr JSON を確認 => OK
- `python .\simulator.py` => OK
- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 132

### 結果

| 指標 | baseline | swap 7:3 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 70,568 | 70,612 | +44 |
| 50ケース換算 | 23,522.67 | 23,537.33 | +14.67 |
| 平均スコア | 470.45 | 470.75 | +0.29 |
| 中央値 | 385.5 | 385.5 | 0 |
| 最大スコア | 1,659 | 1,659 | 0 |
| 最小 slack | 132 | 132 | 0 |

### 焼きなましログ

| 指標 | baseline | swap 7:3 |
|---|---:|---:|
| `sa_gain` 合計 | 529 | 485 |
| `sa_iter_count` 合計 | 750,000 | 750,000 |
| `sa_accept_count` 合計 | 149,103 | 145,850 |
| `sa_improve_count` 合計 | 87,423 | 85,384 |
| `sa_best_update_count` 合計 | 187 | 155 |
| best更新あり seed | 80 | 74 |
| `sa_gain = 0` seed | 70 | 76 |

### swap / insert 別ログ

| 指標 | swap | insert |
|---|---:|---:|
| trial count | 527,221 | 222,779 |
| trial比率 | 70.3% | 29.7% |
| accept count | 97,080 | 48,770 |
| trialあたりaccept率 | 18.4% | 21.9% |
| best update count | 97 | 58 |
| trialあたりbest更新率 | 0.0184% | 0.0260% |

### 考察

- swap寄りの `7:3` は、daily 合計で +44 悪化したため採用しない。
- ただし、近傍比率の定数化と swap / insert 別ログの追加は有用。
- insert は試行回数が少ないにもかかわらず、trialあたりのbest更新率が swap より高い。
- SAでは insert も重要であり、swapを増やしすぎると探索性能が落ちる可能性がある。
- 次は近傍比率を `5:5` に戻す、または insert 寄りの `4:6` を試す候補がある。

## 2026-05-30 TODO: 焼きなまし温度を下げる

### 変更内容

- `SA_ITERATIONS = 5000` は維持。
- 焼きなましの温度を下げた。
- 近傍、山登り、stdout、result JSON、simulator.py の仕様は変更なし。

### 比較対象 baseline

- pass=32 + SA 5000
- daily 合計スコア: 70,770
- 50ケース換算: 23,590.00
- 平均スコア: 471.80
- 最小 slack: 132
- completed: 150/150

### 結果

| 指標 | SA 5000 | 温度下げ版 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 70,770 | 70,568 | -202 |
| 50ケース換算 | 23,590.00 | 23,522.67 | -67.33 |
| 平均スコア | 471.80 | 470.45 | -1.35 |
| 中央値 | 385.5 | 385.5 | 0 |
| 最大スコア | 1,659 | 1,659 | 0 |
| 最小 slack | 132 | 132 | 0 |

### 焼きなましログ

| 指標 | SA 5000 | 温度下げ版 |
|---|---:|---:|
| `sa_gain` 合計 | 327 | 529 |
| `sa_iter_count` 合計 | 750,000 | 750,000 |
| `sa_accept_count` 合計 | 284,543 | 149,103 |
| `sa_improve_count` 合計 | 160,320 | 87,423 |
| `sa_best_update_count` 合計 | 109 | 187 |
| best更新あり seed | 57 | 80 |
| `sa_gain = 0` seed | 93 | 70 |

### 考察

- 温度を下げたことで受理数は減ったが、best更新回数は増えた。
- 前回は温度が高く、悪化遷移を受理しすぎていた可能性がある。
- daily 合計で -202 改善し、実行時間も悪化していないため、温度下げは有効。
- 次は温度・反復回数を固定し、近傍比率を swap 寄りにする実験が有望。

## 2026-05-30 TODO: SA_ITERATIONS を 2000 から 5000 に変更

### 変更内容

- `SA_ITERATIONS` を `2000` から `5000` に変更。
- 焼きなましの近傍、温度、stdout、result JSON、simulator.py の仕様は変更なし。

### 比較対象 baseline

- pass=32 + SA 2000
- daily 合計スコア: 70,892
- 50ケース換算: 23,630.67
- 平均スコア: 472.61
- 最小 slack: 132
- completed: 150/150

### 確認結果

- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 132

### 結果

| 指標 | SA 2000 | SA 5000 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 70,892 | 70,770 | -122 |
| 50ケース換算 | 23,630.67 | 23,590.00 | -40.67 |
| 平均スコア | 472.61 | 471.80 | -0.81 |
| 中央値 | 388.0 | 385.5 | -2.5 |
| 最大スコア | 1,659 | 1,659 | 0 |
| 最小 slack | 132 | 132 | 0 |

### 焼きなましログ

| 指標 | SA 2000 | SA 5000 |
|---|---:|---:|
| `sa_gain` 合計 | 205 | 327 |
| `sa_iter_count` 合計 | 300,000 | 750,000 |
| `sa_accept_count` 合計 | 114,313 | 284,543 |
| `sa_improve_count` 合計 | 64,259 | 160,320 |
| `sa_best_update_count` 合計 | 69 | 109 |
| best更新あり seed | 37 | 57 |
| `sa_gain = 0` seed | 113 | 93 |

### 実行時間

- 平均 time: 0.9070s
- 最大 time: 1.9088s
- 95パーセンタイル time: 1.2981s

### 考察

- `SA_ITERATIONS = 5000` は小幅に有効。
- daily 合計で -122 改善し、best更新あり seed は 37 から 57 に増えた。
- ただし反復回数を 2.5 倍にした割には改善幅は小さく、伸びは鈍化している。
- 重い seed への改善は限定的。
- 実行時間の最大が 1.9s 近くまで来ているため、単純に反復回数をさらに増やすより、温度や近傍比率を見直す方がよさそう。

## 2026-05-30 TODO: pass=32 山登り後に焼きなましを適用

### 変更内容

- `LOCAL_SEARCH_MAX_PASSES = 32` の山登り後のタスク順序を初期解として、固定反復回数の焼きなましを適用。
- 近傍は `swap(i, j)` / `insert(i, j)`。
- 固定 seed の乱数を使用。
- `SA_ITERATIONS = 2000`。
- `sa_initial_score`, `sa_final_score`, `sa_gain`, `sa_iter_count`, `sa_accept_count`, `sa_improve_count`, `sa_best_update_count` を result JSON に追加。
- stdout、既存 result JSON、simulator.py の仕様は維持。

### 比較対象 baseline

- `LOCAL_SEARCH_MAX_PASSES = 32`
- daily 合計スコア: 71,097
- 50ケース換算: 23,699.00
- 平均スコア: 473.98
- 最小 slack: 130
- completed: 150/150
- 提出スコア: 25,321
- 提出実行時間: 130 ms

### 確認結果

- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 132
- `ls_final_score` 合計: 71,097
- `sa_initial_score` 合計: 71,097
- `sa_final_score` 合計: 70,892

### 結果

| 指標 | pass=32 | pass=32 + SA | 差分 |
|---|---:|---:|---:|
| daily 合計 | 71,097 | 70,892 | -205 |
| 50ケース換算 | 23,699.00 | 23,630.67 | -68.33 |
| 平均スコア | 473.98 | 472.61 | -1.37 |
| 中央値 | 392.0 | 388.0 | -4.0 |
| 最大スコア | 1,659 | 1,659 | 0 |

### seed別差分

- 改善 seed: 37
- 悪化 seed: 0
- 同値 seed: 113
- 最大改善: seed 30, 291 -> 264, -27

### 焼きなましログ

| 指標 | 値 |
|---|---:|
| `sa_gain` 合計 | 205 |
| `sa_iter_count` 合計 | 300,000 |
| `sa_accept_count` 合計 | 114,313 |
| `sa_improve_count` 合計 | 64,259 |
| `sa_best_update_count` 合計 | 69 |
| 受理率 | 38.10% |
| best更新があった seed | 37 |

### 実行時間

- 平均 time: 0.8201s
- 最大 time: 1.5982s
- 95パーセンタイル time: 1.0948s

### 考察

- 焼きなましは pass=32 山登り後からさらに daily 合計 -205 改善した。
- 悪化 seed はなく、best_order を保持する設計は機能している。
- ただし改善幅は小さく、`sa_accept_count` に対して `sa_best_update_count` は少ない。
- 受理率は約 38% で、やや高めの可能性がある。
- 次は温度を同時に変えず、まず `SA_ITERATIONS` を 2000 から 5000 に増やして追加改善と実行時間を見るのがよい。

## 2026-05-30 TODO: タスク順序に焼きなましを導入

### 変更内容

- 山登り後のタスク順序を初期解として、固定反復回数の焼きなましを追加。
- 近傍は `swap(i, j)` / `insert(i, j)`。
- 固定 seed の乱数を使用。
- `SA_ITERATIONS = 2000`。
- `sa_initial_score`, `sa_final_score`, `sa_gain`, `sa_iter_count`, `sa_accept_count`, `sa_improve_count`, `sa_best_update_count` を result JSON に追加。
- stdout、既存 result JSON、simulator.py の仕様は維持。

### 比較対象 baseline

- 現在ベスト: `LOCAL_SEARCH_MAX_PASSES = 32`
- daily 合計スコア: 71,097
- 50ケース換算: 23,699.00
- 平均スコア: 473.98
- 最小 slack: 130
- completed: 150/150
- 提出スコア: 25,321
- 提出実行時間: 130 ms

### 確認結果

- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 132

### 結果

| 指標 | pass=32 baseline | 今回 SA | 差分 |
|---|---:|---:|---:|
| daily 合計 | 71,097 | 72,420 | +1,323 |
| 50ケース換算 | 23,699.00 | 24,140.00 | +441.00 |
| 平均スコア | 473.98 | 482.80 | +8.82 |
| 中央値 | 392.0 | 397.0 | +5.0 |
| 最大スコア | 1,659 | 1,680 | +21 |

### 焼きなましログ

| 指標 | 値 |
|---|---:|
| `sa_initial_score` 合計 | 76,241 |
| `sa_final_score` 合計 | 72,420 |
| `sa_gain` 合計 | 3,821 |
| `sa_iter_count` 合計 | 300,000 |
| `sa_accept_count` 合計 | 113,705 |
| `sa_improve_count` 合計 | 64,200 |
| `sa_best_update_count` 合計 | 698 |

### 局所探索ログ

| 指標 | 値 |
|---|---:|
| `ls_initial_score` 合計 | 78,181 |
| `ls_final_score` 合計 | 76,241 |
| `ls_gain` 合計 | 1,940 |
| `ls_passes_used = 2` | 144 seed |

### 考察

- 焼きなまし自体は `76,241 -> 72,420` と大きく改善しており、有望。
- ただし、今回の局所探索ログは `LOCAL_SEARCH_MAX_PASSES = 2` 相当であり、現在ベストの pass=32 山登り後から SA が始まっていない可能性が高い。
- そのため、現在ベストの pass=32 山登り `71,097` には届いていない。
- 次は `LOCAL_SEARCH_MAX_PASSES = 32` が維持されていること、および `sa_initial_score` が pass=32 山登り後のスコアになっていることを確認した上で、SA を再評価する。

## 2026-05-30 TODO: LOCAL_SEARCH_MAX_PASSES を 16 から 32 に変更

### 変更内容

- `LOCAL_SEARCH_MAX_PASSES` を `16` から `32` に変更。
- 局所探索アルゴリズム、stdout、result JSON、simulator.py の仕様は変更なし。

### 比較対象 baseline

- `LOCAL_SEARCH_MAX_PASSES = 16`
- daily 合計スコア: 71,613
- 50ケース換算: 23,871.00
- 平均スコア: 477.42
- 最小 slack: 130
- completed: 150/150

### 確認結果

- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 130

### 結果

| 指標 | pass=16 | pass=32 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 71,613 | 71,097 | -516 |
| 50ケース換算 | 23,871.00 | 23,699.00 | -172.00 |
| 平均スコア | 477.42 | 473.98 | -3.44 |
| 中央値 | 392.0 | 392.0 | 0 |
| 最大スコア | 1,694 | 1,659 | -35 |
| 最小 slack | 130 | 130 | 0 |

### seed別差分

- 改善 seed: 20
- 悪化 seed: 0
- 同値 seed: 130
- 最大改善: seed 71, 1255 -> 1181, -74

### 局所探索ログ

| 指標 | pass=16 | pass=32 |
|---|---:|---:|
| `ls_gain` 合計 | 6,568 | 7,084 |
| `ls_improve_count` 合計 | 1,201 | 1,338 |
| `ls_swap_count` 合計 | 987 | 1,066 |
| `ls_insert_count` 合計 | 214 | 272 |

### pass 使用状況

- `ls_passes_used = 32`: 3 seed
- `ls_improve_count = 32`: 1 seed

### 実行時間

- 平均 time: 0.7942s
- 最大 time: 1.5787s
- 95パーセンタイル time: 1.0876s

### 考察

- `LOCAL_SEARCH_MAX_PASSES = 32` は有効。
- pass=16 から daily 合計で -516 改善し、20/150 seed で改善、悪化 seed は 0。
- ただし改善幅はかなり鈍化しており、pass=32 で上限到達した seed は 3 個のみ。
- 固定 pass 増加による改善はおおむね取り切ったと見られる。
- 次は、pass をさらに増やすより、操作列のマクロ候補分析に進むのが自然。

### 提出結果

- 提出スコア: 25,321
- 実行時間: 130 ms
- 暫定順位: 358 位
- 相対スコア: 20,863,934,437

### 提出結果の考察

- 前回提出のタスク順序 swap / insert 山登りは、提出スコア 27,369、実行時間 8 ms。
- 今回提出では、提出スコアが 27,369 -> 25,321 となり、絶対スコアは 2,048 改善した。
- ローカル50ケース換算は 25,413.67 -> 23,699.00 で 1,714.67 改善しており、提出絶対スコアにも大きな改善として反映された。
- `LOCAL_SEARCH_MAX_PASSES = 32` はローカル・提出の両方で有効と判断する。
- 実行時間は 130 ms で、まだ十分余裕がある。
- 相対スコアと順位は他参加者の提出状況で変動するため参考値として扱う。
- pass=32 では上限到達 seed が少なくなっているため、固定 pass 増加はいったん区切りとし、次は操作列のマクロ候補分析へ進む。

## 2026-05-30 TODO: LOCAL_SEARCH_MAX_PASSES を 8 から 16 に変更

### 変更内容

- `LOCAL_SEARCH_MAX_PASSES` を `8` から `16` に変更。
- 局所探索アルゴリズム、stdout、result JSON、simulator.py の仕様は変更なし。

### 比較対象 baseline

- `LOCAL_SEARCH_MAX_PASSES = 8`
- daily 合計スコア: 73,160
- 50ケース換算: 24,386.67
- 平均スコア: 487.73
- 最小 slack: 130
- completed: 150/150

### 確認結果

- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 130

### 結果

| 指標 | pass=8 | pass=16 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 73,160 | 71,613 | -1,547 |
| 50ケース換算 | 24,386.67 | 23,871.00 | -515.67 |
| 平均スコア | 487.73 | 477.42 | -10.31 |
| 中央値 | 398.0 | 392.0 | -6.0 |
| 最大スコア | 1,722 | 1,694 | -28 |
| 最小 slack | 130 | 130 | 0 |

### seed別差分

- 改善 seed: 66
- 悪化 seed: 0
- 同値 seed: 84
- 最大改善: seed 71, 1356 -> 1255, -101

### 局所探索ログ

| 指標 | pass=8 | pass=16 |
|---|---:|---:|
| `ls_gain` 合計 | 5,021 | 6,568 |
| `ls_improve_count` 合計 | 885 | 1,201 |
| `ls_swap_count` 合計 | 765 | 987 |
| `ls_insert_count` 合計 | 120 | 214 |

### pass 使用状況

- `ls_passes_used = 16`: 29 seed
- `ls_improve_count = 16`: 25 seed

### 実行時間

- 平均 time: 0.7922s
- 最大 time: 1.3610s
- 95パーセンタイル time: 1.0776s

### 考察

- `LOCAL_SEARCH_MAX_PASSES = 16` は有効。
- pass=8 から daily 合計でさらに -1,547 改善し、66/150 seed で改善、悪化 seed は 0。
- pass=16 でも 29 seed が上限に到達しており、まだ追加改善余地がある。
- ただし上限到達 seed は pass=8 の 86 seed から大きく減っており、改善幅は今後鈍化しそう。
- 実行時間はまだ安全そうなので、次は `LOCAL_SEARCH_MAX_PASSES = 32` を試す価値がある。

## 2026-05-30 TODO: LOCAL_SEARCH_MAX_PASSES を 4 から 8 に変更

### 変更内容

- `LOCAL_SEARCH_MAX_PASSES` を `4` から `8` に変更。
- 局所探索アルゴリズム、stdout、result JSON、simulator.py の仕様は変更なし。

### 比較対象 baseline

- `LOCAL_SEARCH_MAX_PASSES = 4`
- daily 合計スコア: 74,913
- 50ケース換算: 24,971.00
- 平均スコア: 499.42
- 最小 slack: 130
- completed: 150/150

### 確認結果

- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 130

### 結果

| 指標 | pass=4 | pass=8 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 74,913 | 73,160 | -1,753 |
| 50ケース換算 | 24,971.00 | 24,386.67 | -584.33 |
| 平均スコア | 499.42 | 487.73 | -11.69 |
| 中央値 | 409.5 | 398.0 | -11.5 |
| 最大スコア | 1,777 | 1,722 | -55 |
| 最小 slack | 130 | 130 | 0 |

### seed別差分

- 改善 seed: 104
- 悪化 seed: 0
- 同値 seed: 46
- 最大改善: seed 130, 1777 -> 1717, -60

### 局所探索ログ

| 指標 | pass=4 | pass=8 |
|---|---:|---:|
| `ls_gain` 合計 | 3,268 | 5,021 |
| `ls_improve_count` 合計 | 523 | 885 |
| `ls_swap_count` 合計 | 486 | 765 |
| `ls_insert_count` 合計 | 37 | 120 |

### pass 使用状況

| `ls_passes_used` | seed数 |
|---:|---:|
| 1 | 6 |
| 2 | 7 |
| 3 | 6 |
| 4 | 20 |
| 5 | 7 |
| 6 | 9 |
| 7 | 9 |
| 8 | 86 |

### 実行時間

- 平均 time: 0.8272s
- 最大 time: 1.6332s
- 95パーセンタイル time: 1.1538s

### 考察

- `LOCAL_SEARCH_MAX_PASSES = 8` は明確に有効。
- daily 合計でさらに -1,753 改善し、104/150 seed で改善、悪化 seed は 0。
- pass=8 でも 86/150 seed が上限に到達しており、まだ改善余地がある可能性が高い。
- swap が主力だが、pass を増やしたことで insert 採用回数も 37 -> 120 に増えた。
- 実行時間は現時点では安全そう。
- 次は `LOCAL_SEARCH_MAX_PASSES = 16` を試す価値がある。

## 2026-05-30 TODO: LOCAL_SEARCH_MAX_PASSES を 2 から 4 に変更

### 変更内容

- `LOCAL_SEARCH_MAX_PASSES` を `2` から `4` に変更。
- 局所探索アルゴリズム、stdout、result JSON、simulator.py の仕様は変更なし。

### 比較対象 baseline

- `LOCAL_SEARCH_MAX_PASSES = 2`
- daily 合計スコア: 76,241
- 50ケース換算: 25,413.67
- 平均スコア: 508.27
- 最小 slack: 130
- completed: 150/150
- 提出スコア: 27,369
- 実行時間: 8 ms

### 確認結果

- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 130

### 結果

| 指標 | pass=2 | pass=4 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 76,241 | 74,913 | -1,328 |
| 50ケース換算 | 25,413.67 | 24,971.00 | -442.67 |
| 平均スコア | 508.27 | 499.42 | -8.85 |
| 中央値 | 426.0 | 409.5 | -16.5 |
| 最大スコア | 1,795 | 1,777 | -18 |
| 最小 slack | 130 | 130 | 0 |

### seed別差分

- 改善 seed: 131
- 悪化 seed: 0
- 同値 seed: 19
- 最大改善: seed 63, 1597 -> 1549, -48
- 同じく最大改善: seed 74, 429 -> 381, -48

### 局所探索ログ

| 指標 | pass=2 | pass=4 |
|---|---:|---:|
| `ls_gain` 合計 | 1,940 | 3,268 |
| `ls_improve_count` 合計 | 281 | 523 |
| `ls_swap_count` 合計 | 270 | 486 |
| `ls_insert_count` 合計 | 11 | 37 |

### pass 使用状況

| `ls_passes_used` | seed数 |
|---:|---:|
| 1 | 6 |
| 2 | 7 |
| 3 | 6 |
| 4 | 131 |

### 考察

- `LOCAL_SEARCH_MAX_PASSES = 4` は明確に有効。
- daily 合計で -1,328 改善し、131/150 seed で改善、悪化 seed は 0。
- pass=4 でも 131/150 seed が上限に到達しており、まだ改善余地がある可能性が高い。
- swap が主な改善源だが、insert も pass 増加により採用回数が増えている。
- 次は `LOCAL_SEARCH_MAX_PASSES = 8` を試す価値がある。

## 2026-05-30 TODO: 局所探索の効果ログを result JSON に追加

### 変更内容

- result JSON に局所探索ログ項目を追加。
  - `ls_initial_score`
  - `ls_final_score`
  - `ls_gain`
  - `ls_improve_count`
  - `ls_swap_count`
  - `ls_insert_count`
  - `ls_passes_used`
- 局所探索の挙動、stdout、simulator.py は変更なし。
- 既存 result JSON 項目 `score`, `V`, `M`, `A`, `T`, `expanded`, `slack`, `completed` は維持。

### 比較対象 baseline

- タスク順序 swap / insert 山登り
- daily 合計スコア: 76,241
- 50ケース換算: 25,413.67
- 平均スコア: 508.27
- 最小 slack: 130
- completed: 150/150
- 提出スコア: 27,369
- 実行時間: 8 ms

### 確認結果

- `cargo build --release` => OK
- quick seed で stderr JSON を確認 => OK
- `python .\simulator.py` => OK
- `result.csv` に局所探索ログ列が追加されること => OK
- daily 150ケースで既存スコアと一致すること => OK
- daily 合計スコア: 76,241
- 50ケース換算: 25,413.67
- 平均スコア: 508.27
- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 130

### 局所探索ログの整合性

| 指標 | 値 |
|---|---:|
| `ls_initial_score` 合計 | 78,181 |
| `ls_final_score` 合計 | 76,241 |
| `ls_gain` 合計 | 1,940 |
| `ls_improve_count` 合計 | 281 |
| `ls_swap_count` 合計 | 270 |
| `ls_insert_count` 合計 | 11 |

- `score == ls_final_score` は全 seed で成立。
- `ls_gain == ls_initial_score - ls_final_score` は全 seed で成立。
- `ls_improve_count == ls_swap_count + ls_insert_count` は全 seed で成立。

### pass 使用状況

| `ls_passes_used` | seed数 |
|---:|---:|
| 1 | 6 |
| 2 | 144 |

### 改善回数分布

| `ls_improve_count` | seed数 |
|---:|---:|
| 0 | 6 |
| 1 | 7 |
| 2 | 137 |

### 近傍別の改善採用回数

| 近傍 | 合計採用回数 | 備考 |
|---|---:|---|
| swap | 270 | 改善の大半を占める |
| insert | 11 | 現状では少ない。ただし swap 優先探索の影響もある |

### 考察

- 計測追加によってスコアは変わっておらず、純粋なログ追加として成功。
- `ls_gain` 合計 1,940 は、局所探索前後の daily 合計差分 `78,181 -> 76,241` と一致している。
- `LOCAL_SEARCH_MAX_PASSES = 2` に対して、144/150 seed が pass 2 まで使っている。
- 137/150 seed で改善回数が 2 回に達しており、pass 上限で止まっている可能性が高い。
- 改善の大半は swap によるもの。insert は採用回数が少ないが、swap 優先探索の影響もあるため、弱いとは断定しない。
- 次は `LOCAL_SEARCH_MAX_PASSES` を 2 から 4 程度に増やし、追加改善と実行時間を確認するのが有望。

## 2026-05-30 TODO: タスク順序 swap / insert 山登り

### 変更内容

- 向き変更込み pickup + delivery 貪欲のタスク順序を初期解とした。
- タスク順序に対して `swap(i, j)` / `insert(i, j)` の決定的 first improvement 山登りを追加。
- 焼きなまし・乱数は未使用。
- 探索量は `LOCAL_SEARCH_MAX_PASSES = 2` で制限。
- stdout、result JSON、simulator.py の仕様は維持。

### 比較対象 baseline

- 向き変更込み pickup + delivery 貪欲
- daily 合計スコア: 78,181
- 50ケース換算: 26,060.33
- 平均スコア: 521.21
- 最小 slack: 130
- completed: 150/150
- 提出スコア: 27,971
- 実行時間: 3 ms

### 確認結果

- `cargo build --release` => OK
- quick seed で panic なし => OK
- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M`, `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 130

### 結果

| 指標 | baseline | 今回 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 78,181 | 76,241 | -1,940 |
| 50ケース換算 | 26,060.33 | 25,413.67 | -646.67 |
| 平均スコア | 521.21 | 508.27 | -12.93 |
| 中央値 | 444.5 | 426.0 | -18.5 |
| 最大スコア | 1,799 | 1,795 | -4 |
| 最小 slack | 130 | 130 | 0 |

### seed別差分

- 改善 seed: 144
- 悪化 seed: 0
- 同値 seed: 6
- 最大改善: seed 14, 1292 -> 1230, -62
- 同値 seed: 3, 10, 31, 85, 148, 149

### 実行時間

| 指標 | baseline | 今回 |
|---|---:|---:|
| 平均 time | 0.7690s | 0.8890s |
| 最大 time | 1.5133s | 2.0486s |
| 95パーセンタイル time | 1.0720s | 1.2491s |

### 考察

- タスク順序の swap / insert 山登りは明確に有効。
- daily 合計で -1,940 改善し、144/150 seed で改善、悪化 seed は 0。
- 向き変更込み評価の改善幅 -188 より大きく、貪欲評価の微修正より順序探索の方が効果が大きいことが確認できた。
- `LOCAL_SEARCH_MAX_PASSES = 2` でも改善しているため、探索量・近傍・評価方法にはまだ改善余地がある。
- 一方で、実行時間は増えており、最大 time が 2.0486s まで上がった。今後探索を増やす場合は時間に注意する。
- 次は、提出してスコア確認するか、swap/insert の採用回数や pass 別改善量を result JSON などで可視化して、探索強化の方向を判断する。

### 提出結果

- 提出スコア: 27,369
- 実行時間: 8 ms
- 暫定順位: 376 位
- 相対スコア: 19,621,582,681

### 提出結果の考察

- 前回提出の向き変更込み pickup + delivery 貪欲は、提出スコア 27,971、実行時間 3 ms。
- 今回提出では、提出スコアが 27,971 -> 27,369 となり、絶対スコアは 602 改善した。
- ローカル50ケース換算は 26,060.33 -> 25,413.67 で 646.67 改善しており、提出絶対スコアの改善幅と近い。
- このため、タスク順序 swap / insert 山登りはローカル・提出の両方で有効と判断する。
- 実行時間は 8 ms で、提出環境では十分軽い。
- 相対スコアと順位は他参加者の提出状況で変動するため参考値として扱う。
- 次は、局所探索の改善回数・swap/insert の寄与・pass 使用状況を result JSON に追加し、探索強化の方向を判断する。

## 2026-05-30 TODO: 向き変更込みの移動コスト評価

### 変更内容

- pickup + delivery 貪欲の候補評価を、距離ベースから `F/R/L` 操作数見積もりベースに変更。
- 既存の BFS 復元経路を使い、現在向きから目的地までの回転数 + 前進数を計算。
- pickup 到着時の向きを delivery 評価にも引き継ぐ。
- 実際の移動生成 `append_move()` は変更せず、result JSON と simulator.py も維持。

### 比較対象 baseline

- pickup + delivery 距離貪欲
- daily 合計スコア: 78,369
- 50ケース換算: 26,123.00
- 平均スコア: 522.46
- 最小 slack: 130
- completed: 150/150
- 提出スコア: 28,027
- 実行時間: 4 ms
- 暫定順位: 341 位
- 相対スコア: 19,070,803,621

### 確認結果

- `cargo build --release` => OK
- quick seed で panic なし => OK
- daily 150ケースで `completed` 全 true => OK
- daily 150ケースで `V == M` 全 true => OK
- daily 150ケースで `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 130

### 結果

| 指標 | baseline | 今回 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 78,369 | 78,181 | -188 |
| 50ケース換算 | 26,123.00 | 26,060.33 | -62.67 |
| 平均スコア | 522.46 | 521.21 | -1.25 |
| 中央値 | 444.5 | 444.5 | 0 |
| 最大スコア | 1,804 | 1,799 | -5 |
| 最小 slack | 130 | 130 | 0 |

### seed別差分

- 改善 seed: 63
- 悪化 seed: 39
- 同値 seed: 48
- 最大改善: seed 76, 547 -> 485, -62
- 最大悪化: seed 130, 1725 -> 1799, +74
- seed 0 は 614 -> 619 で +5 悪化

### 考察

- daily 合計では改善しているため、向き変更込み評価には一定の効果がある。
- ただし改善幅は小さく、39 seed で悪化しているため、距離貪欲を完全に置き換えるほど安定ではない。
- seed 0 のような壁なしの単純ケースでも悪化しており、局所的な向き込み評価が後続タスク順序を悪化させる場合がある。
- 評価は既存 BFS 復元経路に基づく回転数見積もりであり、真の `(位置, 向き)` 最短路ではない点にも注意が必要。
- 次は、距離貪欲と向き込み貪欲の両候補を生成し、実際の `A` が短い方を採用する方針が有望。

### 提出結果

- 提出スコア: 27,971
- 実行時間: 3 ms
- 暫定順位: 372 位
- 相対スコア: 19,028,156,865

### 提出結果の考察

- 前回提出の pickup + delivery 距離貪欲は、提出スコア 28,027、実行時間 4 ms、暫定順位 341 位、相対スコア 19,070,803,621。
- 今回提出では、提出スコアが 28,027 -> 27,971 となり、絶対スコアは 56 改善した。
- ローカル daily でも `78,369 -> 78,181` と小幅改善しており、提出絶対スコアにも小幅改善として反映された。
- 相対スコアと順位は、他参加者の提出状況により変動するため参考値として扱う。
- 改善幅は小さく、ローカルでは悪化 seed も多いため、向き変更込み評価を単独でさらに伸ばすより、距離貪欲と向き込み貪欲の両候補を作って良い方を採用する方針が有望。

## 2026-05-30 TODO: pickup + delivery コスト貪欲

### 変更内容

- 種類順固定の配送順を、未処理タスクの pickup + delivery 距離コスト最小を選ぶ貪欲順に変更。
- コストは `dist[current_pos][ball_k] + dist[ball_k][basket_k]`。
- 同点は種類番号 `k` が小さいものを選ぶ決定的 tie-break。
- stdout、result JSON、simulator.py は既存仕様を維持。

### 比較対象 baseline

- daily 合計スコア: 100,370
- 50ケース換算: 33,456.67
- 平均スコア: 669.13
- 最小 slack: 130

### 確認結果

- `cargo build --release` => OK
- quick seed で panic なし => OK
- daily 150 ケースで `completed` 全 true => OK
- daily 150 ケースで `V == M` 全 true => OK
- daily 150 ケースで `A <= T`, `expanded <= T` 全 true => OK
- 最小 slack: 130
- `score 50eq` が引き続き表示されること => OK

### 結果

| 指標 | baseline | 今回 | 差分 |
|---|---:|---:|---:|
| daily 合計 | 100,370 | 78,369 | -22,001 |
| 50ケース換算 | 33,456.67 | 26,123.00 | -7,333.67 |
| 平均スコア | 669.13 | 522.46 | -146.67 |
| 中央値 | 550.5 | 444.5 | -106.0 |
| 最大スコア | 2,314 | 1,804 | -510 |

### seed別差分

- 改善 seed: 148
- 悪化 seed: 1
- 同値 seed: 1
- 最大改善: seed 60, 1997 -> 1367, -630
- 悪化 seed: seed 9, 160 -> 162, +2
- 同値 seed: seed 149, 152 -> 152

### 考察

- pickup + delivery コスト貪欲は、種類順配送より明確に良い。
- 改善 seed が 148/150 で、悪化も +2 の1件のみなので、方針として有望。
- 全 seed で `completed`、`A <= T`、`expanded <= T` を満たしており、安全性も維持できている。
- 今後は、距離ベース貪欲に向き変更コストを入れる、または swap/insert 局所探索で順序をさらに改善する方向が有望。

### 提出結果

- 提出スコア: 28,027
- 実行時間: 4 ms
- 暫定順位: 341 位
- 相対スコア: 19,070,803,621

### 提出結果の考察

- 前回提出の種類順配送 baseline は、提出スコア 35,443、実行時間 3 ms、暫定順位 360 位、相対スコア 15,464,051,338。
- 今回提出では、提出スコアが 35,443 -> 28,027 となり、7,416 改善した。
- ローカル50ケース換算は 33,456.67 -> 26,123.00 で 7,333.67 改善しており、提出スコアの改善幅と近い。
- このため、daily 150ケースの50ケース換算は、現時点では提出スコア比較の目安として有効に機能している。
- 実行時間は 4 ms で、時間面の問題はない。
- 暫定順位は 360 位 -> 341 位、相対スコアは 15,464,051,338 -> 19,070,803,621 に改善した。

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
