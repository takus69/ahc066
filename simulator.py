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
DAILY_TRIAL = 1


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

    processes = 1 # multiprocessing.cpu_count()
    with multiprocessing.Pool(processes=processes) as pool:
        jobs = [pool.apply_async(main, (i,)) for i in range(trial)]
        result = [job.get() for job in jobs]
    print()

    df = pd.DataFrame(result).sort_values("i")
    df.to_csv(RESULT_CSV, index=False)

    score_mean = np.mean(df["score"])
    score_sum = np.sum(df["score"])
    time_mean = np.mean(df["time"])
    time_max = np.max(df["time"])

    print(f"score: {format(int(score_sum), ',')}, score mean: {format(int(score_mean), ',')}")
    print(f"time mean: {time_mean:.4f}s, time max: {time_max:.4f}s")
    print(f"wrote: {RESULT_CSV}")
    _print_dynamic_summary(df)
    print(f"end elapsed time: {time.time() - start:.2f}s")

    return score_mean



def _print_dynamic_summary(df: pd.DataFrame) -> None:
    required = {
        "dynamic_macro_enabled",
        "dynamic_fixed_only_score",
        "dynamic_only_score",
        "dynamic_union_score",
    }
    if not required.issubset(df.columns):
        return
    enabled = df["dynamic_macro_enabled"].astype(bool)
    if not enabled.any():
        return

    sub = df.loc[enabled].copy()
    fixed = sub["dynamic_fixed_only_score"].astype(int)
    dynamic = sub["dynamic_only_score"].astype(int)
    union = sub["dynamic_union_score"].astype(int)

    def counts(lhs: pd.Series, rhs: pd.Series) -> tuple[int, int, int]:
        return (
            int((lhs < rhs).sum()),
            int((lhs == rhs).sum()),
            int((lhs > rhs).sum()),
        )

    print("dynamic macro exhaustive summary")
    print(
        f"fixed-only: {int(fixed.sum()):,}, "
        f"dynamic-only: {int(dynamic.sum()):,}, "
        f"union: {int(union.sum()):,}"
    )
    d_imp, d_eq, d_bad = counts(dynamic, fixed)
    u_imp, u_eq, u_bad = counts(union, fixed)
    print(f"dynamic vs fixed: improve={d_imp}, equal={d_eq}, worse={d_bad}")
    print(f"union vs fixed: improve={u_imp}, equal={u_eq}, worse={u_bad}")

    if "dynamic_union_invariant_ok" in sub.columns:
        violations = int((~sub["dynamic_union_invariant_ok"].astype(bool)).sum())
        print(f"union invariant violations: {violations}")
    if "dynamic_union_best_source" in sub.columns:
        source_counts = sub["dynamic_union_best_source"].value_counts()
        print(
            "union best source: "
            + ", ".join(f"{key}={int(value)}" for key, value in source_counts.items())
        )
    if "dynamic_macro_top6_suffix_ge3_count" in sub.columns:
        suffix_count = int(sub["dynamic_macro_top6_suffix_ge3_count"].sum())
        suffix_seed_count = int((sub["dynamic_macro_top6_suffix_ge3_count"] > 0).sum())
        print(
            f"top6 suffix>=3: total={suffix_count}, seeds={suffix_seed_count}"
        )
    if "dynamic_only_best_outside_fixed45" in sub.columns:
        outside_count = int(sub["dynamic_only_best_outside_fixed45"].astype(bool).sum())
        print(f"dynamic best outside fixed45 seeds: {outside_count}")

    for label, mask in (
        ("train", sub["i"] < 100),
        ("validation", sub["i"] >= 100),
    ):
        part = sub.loc[mask]
        if part.empty:
            continue
        p_fixed = part["dynamic_fixed_only_score"].astype(int)
        p_dynamic = part["dynamic_only_score"].astype(int)
        p_union = part["dynamic_union_score"].astype(int)
        imp, eq, bad = counts(p_dynamic, p_fixed)
        u_imp, u_eq, u_bad = counts(p_union, p_fixed)
        print(
            f"{label}: fixed={int(p_fixed.sum()):,}, "
            f"dynamic={int(p_dynamic.sum()):,}, union={int(p_union.sum()):,}, "
            f"dynamic_gain={int((p_fixed - p_dynamic).sum()):,}, "
            f"union_gain={int((p_fixed - p_union).sum()):,}"
        )
        print(
            f"{label} dynamic vs fixed: improve={imp}, equal={eq}, worse={bad}; "
            f"union vs fixed: improve={u_imp}, equal={u_eq}, worse={u_bad}"
        )

def run_daily():
    return run_simulate(DAILY_TRIAL)


if __name__ == "__main__":
    run_daily()
