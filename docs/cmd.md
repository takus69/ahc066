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