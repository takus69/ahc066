import numpy as np
import pandas as pd
import time
import multiprocessing
import subprocess
import json
import datetime
from pathlib import Path


BIN_PATH = r".\target\release\ahc066.exe"
INPUT_DIR = Path("in")
OUTPUT_DIR = Path("out")
RESULT_CSV = Path("result.csv")

QUICK_TRIAL = 1
DAILY_TRIAL = 150
SCORE_EQUIVALENT_CASES = 50


def parse_result(output_str: str) -> dict:
    """
    stderrからresult JSONを読む。
    基本形式は {"score":123456} とする。

    デバッグ出力が混ざってもよいように、末尾側からJSON行を探す。
    """
    for line in reversed(output_str.splitlines()):
        s = line.strip()
        if s.startswith("{") and s.endswith("}"):
            result = json.loads(s)
            if "score" not in result:
                raise ValueError(f"result JSON must contain score: {result}")
            return result
    raise ValueError(f"result JSON not found in stderr:\n{output_str}")


def run(i: int) -> dict:
    input_path = INPUT_DIR / f"{i:04}.txt"
    output_path = OUTPUT_DIR / f"{i:04}.txt"

    if not input_path.exists():
        raise FileNotFoundError(f"input file not found: {input_path}")

    OUTPUT_DIR.mkdir(exist_ok=True)

    cmd = f"powershell cat {input_path} | {BIN_PATH} > {output_path}"
    output_str = subprocess.run(
        cmd,
        shell=True,
        capture_output=True,
        text=True,
    ).stderr

    return parse_result(output_str)


def main(i: int) -> dict:
    start = time.time()
    r = run(i)
    t = round(time.time() - start, 4)

    data = {
        "i": i,
        "score": r["score"],
        "time": t,
    }

    # score以外の補助情報がresult JSONにあれば、列として追加する
    for k, v in r.items():
        if k not in data:
            data[k] = v

    print("\r", "end", i, end="")
    return data


def run_simulate(trial: int = DAILY_TRIAL):
    start = time.time()
    print("start:", datetime.datetime.fromtimestamp(start))
    print(f"trial: {trial}")

    processes = multiprocessing.cpu_count()
    with multiprocessing.Pool(processes=processes) as pool:
        jobs = [pool.apply_async(main, (i,)) for i in range(trial)]
        result = [job.get() for job in jobs]
    print()

    df = pd.DataFrame(result).sort_values("i")
    df.to_csv(RESULT_CSV, index=False)

    score_mean = np.mean(df["score"])
    score_sum = np.sum(df["score"])
    score_equivalent = score_sum * SCORE_EQUIVALENT_CASES / trial
    time_mean = np.mean(df["time"])
    time_max = np.max(df["time"])

    print(f"score: {format(int(score_sum), ',')}, score mean: {format(int(score_mean), ',')}")
    print(f"score {SCORE_EQUIVALENT_CASES}eq: {format(int(score_equivalent), ',')}")
    print(f"time mean: {time_mean:.4f}s, time max: {time_max:.4f}s")
    print(f"wrote: {RESULT_CSV}")
    print(f"end elapsed time: {time.time() - start:.2f}s")

    return score_mean


def run_daily():
    return run_simulate(DAILY_TRIAL)


if __name__ == "__main__":
    run_daily()
