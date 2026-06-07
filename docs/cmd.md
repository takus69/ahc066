# command

- 1テストケース実行

```
cargo build --release
cat .\in\0000.txt | .\target\release\ahc066.exe > .\out\0000.txt
```

- 一括実行

```
cargo build --release
python .\simulator.py
```

```
python simulator.py --analyze-fixed-macros --trial 10000
python simulator.py --verify-analysis-equivalence --trial 150
```
