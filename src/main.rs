import argparse
import datetime
import json
import multiprocessing
import os
import subprocess
import time
import traceback
from collections import Counter
from pathlib import Path

import numpy as np
import pandas as pd

BIN_PATH = Path(r".\target\release\ahc066.exe")
INPUT_DIR = Path("in")
OUTPUT_DIR = Path("out")
RESULT_CSV = Path("result.csv")

QUICK_TRIAL = 1
DAILY_TRIAL = 150
FIXED_MACRO_ANALYSIS_TRIAL = 10_000
ANALYSIS_ENV = "AHC066_FIXED_MACRO_ANALYSIS"
ANALYSIS_PREFIX = "FIXED_MACRO_ANALYSIS\t"

RAW_ANALYSIS_CSV = Path("fixed_macro_seed_detail.csv")
CANDIDATE_SUMMARY_CSV = Path("fixed_macro_candidate_summary.csv")
PAIRWISE_SUMMARY_CSV = Path("fixed_macro_pairwise_summary.csv")
REMOVAL_SUMMARY_CSV = Path("fixed_macro_removal_summary.csv")

PROGRESS_INTERVAL_SECONDS = 1.0
STDERR_TAIL_LINES = 20
RESULT_IGNORE_KEYS = {"analysis_output_enabled", "fixed_macro_candidate_analysis"}
RESULT_IGNORE_PREFIXES = ("time_",)
REQUIRED_RESULT_KEYS = {"score", "input_N", "input_M", "input_T"}
EXPECTED_FIXED_MACROS = [
    "FF", "FFF", "FFFF", "FFFFFF", "FFFFFFFF", "FFFR", "FFFFR", "FFFFRF",
    "FFFFFFR", "FFFFFFFFR", "FFFL", "FFFFL", "FFFFLF", "FFFFFR", "FFFFFFFR",
    "FFFFFFFFFR", "FFFFFRF", "FFFFFFRF", "FFFFFFFRF", "FFFFFFFFRF", "FFFFFL",
    "FFFFFFFL", "FFFFFFFFL", "FFFFFLF", "FFFFFFLF", "FFFFFFFLF", "FFFFFFFFLF",
    "FFRF", "FFLF", "FFFRF", "FFFLF", "FFR", "FFL", "FFFFFFFFFFR",
    "FFFFFFFFFFL", "FFFFFFFFFRF", "FFFFFFFFFLF", "FFFFFFFFFFRF", "FFFFFFFFFFLF",
    "FFFFRFF", "FFFFLFF", "FFFFFFRFF", "FFFFFFLFF", "FFFFFFFFRFF", "FFFFFFFFLFF",
]


def parse_result(output_str: str) -> dict:
    json_lines = []
    for line in output_str.splitlines():
        s = line.strip()
        if s.startswith("{") and s.endswith("}"):
            json_lines.append(s)
    if len(json_lines) != 1:
        raise ValueError(f"expected exactly one prefix-free result JSON, found {len(json_lines)}")
    result = json.loads(json_lines[0])
    missing = sorted(REQUIRED_RESULT_KEYS - set(result))
    if missing:
        raise ValueError(f"result JSON missing required keys {missing}: {result}")
    return result


def parse_fixed_macro_analysis(output_str: str) -> list[dict]:
    records = []
    for line in output_str.splitlines():
        if line.startswith(ANALYSIS_PREFIX):
            records.append(json.loads(line[len(ANALYSIS_PREFIX):]))
    return records


def stderr_tail(stderr: str, lines: int = STDERR_TAIL_LINES) -> str:
    return "\n".join(stderr.splitlines()[-lines:])


def format_duration(seconds: float) -> str:
    seconds = max(0, int(seconds))
    hours, rem = divmod(seconds, 3600)
    minutes, secs = divmod(rem, 60)
    return f"{hours:02}:{minutes:02}:{secs:02}"


def print_progress(completed: int, total: int, start: float, last_seed: int,
                   error_count: int, force: bool = False) -> None:
    elapsed = max(time.time() - start, 1e-9)
    rate = completed / elapsed
    eta = (total - completed) / rate if rate > 0 else 0.0
    percent = completed * 100.0 / total if total else 100.0
    print(
        f"[{completed:5}/{total:<5} {percent:6.2f}%] "
        f"elapsed={format_duration(elapsed)} rate={rate:.2f} case/s "
        f"ETA={format_duration(eta)} last={last_seed} errors={error_count}",
        flush=True,
    )


def run_solver_capture(i: int, analysis: bool) -> dict:
    input_path = INPUT_DIR / f"{i:04}.txt"
    if not input_path.exists():
        raise FileNotFoundError(f"input file not found: {input_path}")
    if not BIN_PATH.exists():
        raise FileNotFoundError(f"solver binary not found: {BIN_PATH.resolve()}")
    env = os.environ.copy()
    if analysis:
        env[ANALYSIS_ENV] = "1"
    else:
        env.pop(ANALYSIS_ENV, None)
    mode = "analysis" if analysis else "normal"
    start = time.time()
    with input_path.open("r", encoding="utf-8") as stdin:
        completed = subprocess.run(
            [str(BIN_PATH)], stdin=stdin, stdout=subprocess.PIPE,
            stderr=subprocess.PIPE, text=True, env=env,
        )
    if completed.returncode != 0:
        raise RuntimeError(
            f"seed={i} mode={mode} return_code={completed.returncode}\n"
            f"stderr tail:\n{stderr_tail(completed.stderr)}"
        )
    return {
        "stdout": completed.stdout,
        "stderr": completed.stderr,
        "result": parse_result(completed.stderr),
        "time": round(time.time() - start, 4),
        "returncode": completed.returncode,
    }


def normal_case_worker(i: int) -> dict:
    try:
        captured = run_solver_capture(i, analysis=False)
        OUTPUT_DIR.mkdir(exist_ok=True)
        (OUTPUT_DIR / f"{i:04}.txt").write_text(captured["stdout"], encoding="utf-8")
        row = {"i": i, "score": captured["result"]["score"], "time": captured["time"]}
        for key, value in captured["result"].items():
            row.setdefault(key, value)
        return {"ok": True, "seed": i, "row": row}
    except Exception as exc:
        return {"ok": False, "seed": i, "mode": "normal", "error": repr(exc),
                "traceback": traceback.format_exc()}


def validate_analysis_rows(seed: int, rows: list[dict], result: dict) -> None:
    if len(rows) != 45:
        raise ValueError(f"seed={seed}: analysis rows {len(rows)} != 45")
    rows_by_index = sorted(rows, key=lambda row: row["macro_index"])
    indices = [row["macro_index"] for row in rows_by_index]
    if indices != list(range(45)):
        raise ValueError(f"seed={seed}: macro_index must be unique 0..44: {indices}")
    macros = [row["macro"] for row in rows_by_index]
    if macros != EXPECTED_FIXED_MACROS:
        raise ValueError(f"seed={seed}: macro definition order mismatch")
    for row in rows_by_index:
        for key in ("input_N", "input_M", "input_T"):
            if row[key] != result[key]:
                raise ValueError(f"seed={seed}: detail/result {key} mismatch")
    safe_rows = sorted((row for row in rows if row["safe"]), key=lambda row: row["rank"])
    ranks = [row["rank"] for row in safe_rows]
    if ranks != list(range(1, len(safe_rows) + 1)):
        raise ValueError(f"seed={seed}: safe ranks are not continuous: {ranks}")
    if sum(bool(row["is_best"]) for row in rows) != 1:
        raise ValueError(f"seed={seed}: is_best count must be 1")
    if sum(bool(row["is_top6"]) for row in rows) != 6:
        raise ValueError(f"seed={seed}: is_top6 count must be 6")
    best = next(row for row in rows if row["is_best"])
    top6 = [row["macro"] for row in sorted(rows, key=lambda row: row["rank"]) if row["is_top6"]]
    result_top6 = [x for x in str(result.get("macro_btop6_macros", "")).split("|") if x]
    if result_top6 and top6 != result_top6:
        raise ValueError(f"seed={seed}: detail/result B top6 mismatch: {top6} != {result_top6}")
    field_map = {
        "score": "candidate_fixed_macro_score", "completed": "candidate_fixed_macro_completed",
        "A": "candidate_fixed_macro_A", "expanded": "candidate_fixed_macro_expanded",
        "slack": "candidate_fixed_macro_slack",
    }
    for detail_key, result_key in field_map.items():
        if result_key in result and best[detail_key] != result[result_key]:
            raise ValueError(
                f"seed={seed}: best detail {detail_key}={best[detail_key]} "
                f"!= result {result_key}={result[result_key]}"
            )


def analysis_case_worker(i: int) -> dict:
    try:
        captured = run_solver_capture(i, analysis=True)
        rows = parse_fixed_macro_analysis(captured["stderr"])
        validate_analysis_rows(i, rows, captured["result"])
        OUTPUT_DIR.mkdir(exist_ok=True)
        (OUTPUT_DIR / f"{i:04}.txt").write_text(captured["stdout"], encoding="utf-8")
        split = "train" if i < 8000 else "validation"
        for row in rows:
            row["seed"] = i
            row["split"] = split
        result_row = {"i": i, "score": captured["result"]["score"], "time": captured["time"]}
        for key, value in captured["result"].items():
            result_row.setdefault(key, value)
        return {"ok": True, "seed": i, "analysis_rows": rows, "result_row": result_row}
    except Exception as exc:
        return {"ok": False, "seed": i, "mode": "analysis", "error": repr(exc),
                "traceback": traceback.format_exc()}


def comparable_result(result: dict) -> dict:
    """Remove only explicitly allowed analysis/timing differences.

    Every current or future result key is compared automatically unless it is
    listed in RESULT_IGNORE_KEYS or matches RESULT_IGNORE_PREFIXES.
    """
    return {
        key: value
        for key, value in result.items()
        if key not in RESULT_IGNORE_KEYS
        and not key.startswith(RESULT_IGNORE_PREFIXES)
    }


def compare_results(normal: dict, analysis: dict) -> dict | None:
    normal_cmp = comparable_result(normal)
    analysis_cmp = comparable_result(analysis)

    normal_keys = set(normal_cmp)
    analysis_keys = set(analysis_cmp)
    if normal_keys != analysis_keys:
        return {
            "column": "__key_set__",
            "normal": sorted(normal_keys - analysis_keys),
            "analysis": sorted(analysis_keys - normal_keys),
        }

    for key in sorted(normal_keys):
        if normal_cmp[key] != analysis_cmp[key]:
            return {
                "column": key,
                "normal": normal_cmp[key],
                "analysis": analysis_cmp[key],
            }
    return None


def verify_case_worker(i: int) -> dict:
    try:
        normal = run_solver_capture(i, analysis=False)
        analysis = run_solver_capture(i, analysis=True)
        base = {
            "seed": i,
            "solver_version": normal["result"].get("solver_version"),
            "normal_stderr_tail": stderr_tail(normal["stderr"]),
            "analysis_stderr_tail": stderr_tail(analysis["stderr"]),
        }
        if normal["stdout"] != analysis["stdout"]:
            return {"ok": False, "kind": "stdout", "column": "stdout",
                    "normal": normal["stdout"], "analysis": analysis["stdout"], **base}
        mismatch = compare_results(normal["result"], analysis["result"])
        if mismatch:
            return {"ok": False, "kind": "result", **mismatch, **base}
        rows = parse_fixed_macro_analysis(analysis["stderr"])
        validate_analysis_rows(i, rows, analysis["result"])
        return {"ok": True, "kind": "ok", "seed": i,
                "solver_version": normal["result"].get("solver_version")}
    except Exception as exc:
        return {"ok": False, "kind": "exception", "seed": i, "column": "exception",
                "normal": None, "analysis": repr(exc), "solver_version": None,
                "normal_stderr_tail": "", "analysis_stderr_tail": "",
                "traceback": traceback.format_exc()}


def collect_unordered(worker, trial: int, label: str, stop_on_error: bool = True) -> list[dict]:
    start = time.time()
    results = []
    errors = 0
    last_print = 0.0
    print("start:", datetime.datetime.fromtimestamp(start), flush=True)
    print(f"{label} trial: {trial}", flush=True)
    with multiprocessing.Pool(processes=multiprocessing.cpu_count()) as pool:
        for completed, item in enumerate(pool.imap_unordered(worker, range(trial)), start=1):
            results.append(item)
            if not item.get("ok", False):
                errors += 1
            now = time.time()
            if completed == trial or now - last_print >= PROGRESS_INTERVAL_SECONDS:
                print_progress(completed, trial, start, item.get("seed", -1), errors,
                               force=completed == trial)
                last_print = now
            if stop_on_error and not item.get("ok", False):
                pool.terminate()
                pool.join()
                raise RuntimeError(
                    f"seed={item.get('seed')} mode={item.get('mode', label)} "
                    f"error={item.get('error', item.get('analysis'))}\n"
                    f"{item.get('traceback', '')}"
                )
    return results


def run_simulate(trial: int = DAILY_TRIAL):
    results = collect_unordered(normal_case_worker, trial, "simulate")
    df = pd.DataFrame([item["row"] for item in results]).sort_values("i")
    df.to_csv(RESULT_CSV, index=False)
    print(f"score: {int(df['score'].sum()):,}, score mean: {int(df['score'].mean()):,}")
    print(f"time mean: {df['time'].mean():.4f}s, time max: {df['time'].max():.4f}s")
    print(f"wrote: {RESULT_CSV}")


def run_verify_analysis_equivalence(trial: int = DAILY_TRIAL):
    results = collect_unordered(verify_case_worker, trial, "verify analysis equivalence", stop_on_error=False)
    mismatch = next((item for item in results if item["kind"] != "ok"), None)
    if mismatch:
        raise AssertionError(
            "analysis equivalence mismatch:\n"
            f"seed={mismatch.get('seed')} kind={mismatch.get('kind')} "
            f"column={mismatch.get('column')}\n"
            f"normal={mismatch.get('normal')}\nanalysis={mismatch.get('analysis')}\n"
            f"solver_version={mismatch.get('solver_version')}\n"
            f"normal stderr tail:\n{mismatch.get('normal_stderr_tail')}\n"
            f"analysis stderr tail:\n{mismatch.get('analysis_stderr_tail')}"
        )
    print(f"analysis equivalence: {trial}/{trial} matched", flush=True)


def _prepare_seed_groups(raw: pd.DataFrame):
    groups = {}
    for seed, group in raw.groupby("seed", sort=True):
        safe = group[group["safe"]].sort_values(["score", "macro_index"])
        groups[int(seed)] = safe
    return groups


def build_removal_metrics(raw: pd.DataFrame) -> tuple[pd.DataFrame, dict]:
    macro_meta = raw[["macro_index", "macro"]].drop_duplicates().sort_values("macro_index")
    accum = {
        int(row.macro_index): {
            "best_changed_seed_count": 0,
            "best_loss_sum": 0,
            "best_loss_max": 0,
            "top6_changed_seed_count": 0,
            "top6_loss_sum": 0,
            "top6_loss_max": 0,
            "best_substitute": Counter(),
            "top6_substitute": Counter(),
            "unique_best_count": 0,
            "train_top6_removal_count": 0,
            "validation_top6_removal_count": 0,
            "train_removal_best_loss_sum": 0,
            "validation_removal_best_loss_sum": 0,
            "train_removal_top6_loss_sum": 0,
            "validation_removal_top6_loss_sum": 0,
        }
        for row in macro_meta.itertuples(index=False)
    }
    groups = _prepare_seed_groups(raw)
    for seed, safe in groups.items():
        if safe.empty:
            continue
        rows = list(safe.itertuples(index=False))
        best_score = rows[0].score
        top6 = rows[:6]
        seventh = rows[6] if len(rows) >= 7 else None
        split = "train" if seed < 8000 else "validation"
        for pos, row in enumerate(rows):
            a = accum[int(row.macro_index)]
            if pos == 0 and len(rows) >= 2:
                substitute = rows[1]
                loss = max(0, int(substitute.score) - int(best_score))
                if loss > 0:
                    a["best_changed_seed_count"] += 1
                    a["unique_best_count"] += 1
                    a["best_loss_sum"] += loss
                    a["best_loss_max"] = max(a["best_loss_max"], loss)
                    a["best_substitute"][substitute.macro] += 1
                    a[f"{split}_removal_best_loss_sum"] += loss
            if pos < 6 and seventh is not None:
                top6_loss = max(0, int(seventh.score) - int(row.score))
                a["top6_changed_seed_count"] += 1
                a["top6_loss_sum"] += top6_loss
                a["top6_loss_max"] = max(a["top6_loss_max"], top6_loss)
                a["top6_substitute"][seventh.macro] += 1
                a[f"{split}_top6_removal_count"] += 1
                a[f"{split}_removal_top6_loss_sum"] += top6_loss
    records = []
    for row in macro_meta.itertuples(index=False):
        a = accum[int(row.macro_index)]
        records.append({
            "macro_index": int(row.macro_index),
            "macro": row.macro,
            "best_changed_seed_count": a["best_changed_seed_count"],
            "best_loss_sum": a["best_loss_sum"],
            "best_loss_average": a["best_loss_sum"] / a["best_changed_seed_count"] if a["best_changed_seed_count"] else 0.0,
            "best_loss_max": a["best_loss_max"],
            "top6_changed_seed_count": a["top6_changed_seed_count"],
            "top6_loss_sum": a["top6_loss_sum"],
            "top6_loss_max": a["top6_loss_max"],
            "most_common_best_substitute": a["best_substitute"].most_common(1)[0][0] if a["best_substitute"] else "",
            "most_common_best_substitute_count": a["best_substitute"].most_common(1)[0][1] if a["best_substitute"] else 0,
            "most_common_top6_substitute": a["top6_substitute"].most_common(1)[0][0] if a["top6_substitute"] else "",
            "most_common_top6_substitute_count": a["top6_substitute"].most_common(1)[0][1] if a["top6_substitute"] else 0,
            "train_top6_removal_count": a["train_top6_removal_count"],
            "validation_top6_removal_count": a["validation_top6_removal_count"],
            "train_removal_best_loss_sum": a["train_removal_best_loss_sum"],
            "validation_removal_best_loss_sum": a["validation_removal_best_loss_sum"],
            "train_removal_top6_loss_sum": a["train_removal_top6_loss_sum"],
            "validation_removal_top6_loss_sum": a["validation_removal_top6_loss_sum"],
        })
    return pd.DataFrame(records), accum


def build_candidate_summary(raw: pd.DataFrame, removal: pd.DataFrame) -> pd.DataFrame:
    records = []
    for (macro_index, macro), group in raw.groupby(["macro_index", "macro"], sort=True):
        ranked = group[group["rank"] > 0]["rank"]
        train = group[group["split"] == "train"]
        valid = group[group["split"] == "validation"]
        best_rows = group[group["rank"] == 1]
        top6_rows = group[(group["rank"] > 0) & (group["rank"] <= 6)]
        m_small = group[group["input_M"] <= 10]
        m_medium = group[(group["input_M"] >= 11) & (group["input_M"] <= 20)]
        m_large = group[group["input_M"] >= 21]
        records.append({
            "macro_index": int(macro_index),
            "macro": macro,
            "safe_count": int(group["safe"].sum()),
            "best_count": int((group["rank"] == 1).sum()),
            "top2_count": int(((group["rank"] > 0) & (group["rank"] <= 2)).sum()),
            "top3_count": int(((group["rank"] > 0) & (group["rank"] <= 3)).sum()),
            "top6_count": int(((group["rank"] > 0) & (group["rank"] <= 6)).sum()),
            "mean_rank": float(ranked.mean()) if len(ranked) else np.nan,
            "median_rank": float(ranked.median()) if len(ranked) else np.nan,
            "worst_rank": int(ranked.max()) if len(ranked) else 0,
            "train_top6_count": int(((train["rank"] > 0) & (train["rank"] <= 6)).sum()),
            "validation_top6_count": int(((valid["rank"] > 0) & (valid["rank"] <= 6)).sum()),
            "train_best_count": int((train["rank"] == 1).sum()),
            "validation_best_count": int((valid["rank"] == 1).sum()),
            "best_mean_N": float(best_rows["input_N"].mean()) if len(best_rows) else np.nan,
            "best_mean_M": float(best_rows["input_M"].mean()) if len(best_rows) else np.nan,
            "best_mean_T": float(best_rows["input_T"].mean()) if len(best_rows) else np.nan,
            "top6_mean_N": float(top6_rows["input_N"].mean()) if len(top6_rows) else np.nan,
            "top6_mean_M": float(top6_rows["input_M"].mean()) if len(top6_rows) else np.nan,
            "top6_mean_T": float(top6_rows["input_T"].mean()) if len(top6_rows) else np.nan,
            "m_small_best_count": int((m_small["rank"] == 1).sum()),
            "m_small_top6_count": int(((m_small["rank"] > 0) & (m_small["rank"] <= 6)).sum()),
            "m_medium_best_count": int((m_medium["rank"] == 1).sum()),
            "m_medium_top6_count": int(((m_medium["rank"] > 0) & (m_medium["rank"] <= 6)).sum()),
            "m_large_best_count": int((m_large["rank"] == 1).sum()),
            "m_large_top6_count": int(((m_large["rank"] > 0) & (m_large["rank"] <= 6)).sum()),
        })
    summary = pd.DataFrame(records)
    summary = summary.merge(removal, on=["macro_index", "macro"], how="left")
    return summary.sort_values("macro_index")


def build_pairwise_summary(raw: pd.DataFrame) -> pd.DataFrame:
    score = raw.pivot(index="seed", columns="macro_index", values="score")
    safe = raw.pivot(index="seed", columns="macro_index", values="safe").astype(bool)
    rank = raw.pivot(index="seed", columns="macro_index", values="rank")
    top6 = (rank > 0) & (rank <= 6)
    names = raw[["macro_index", "macro"]].drop_duplicates().set_index("macro_index")["macro"].to_dict()
    ids = sorted(names)
    records = []
    for p, i in enumerate(ids):
        for j in ids[p + 1:]:
            si, sj = safe[i], safe[j]
            both_safe = si & sj
            both_unsafe = ~si & ~sj
            i_better = (si & ~sj) | (both_safe & (score[i] < score[j]))
            j_better = (sj & ~si) | (both_safe & (score[j] < score[i]))
            equal = both_unsafe | (both_safe & (score[i] == score[j]))
            diff = (score[i] - score[j])[both_safe]
            i_never_worse = ~((sj & ~si) | (both_safe & (score[i] > score[j])))
            j_never_worse = ~((si & ~sj) | (both_safe & (score[j] > score[i])))
            i_strict = i_better.any()
            j_strict = j_better.any()
            records.append({
                "macro_i_index": i,
                "macro_i": names[i],
                "macro_j_index": j,
                "macro_j": names[j],
                "i_better_count": int(i_better.sum()),
                "j_better_count": int(j_better.sum()),
                "equal_count": int(equal.sum()),
                "score_equal_both_safe_count": int((both_safe & (score[i] == score[j])).sum()),
                "both_top6_count": int((top6[i] & top6[j]).sum()),
                "same_rank_count": int(((rank[i] == rank[j]) & (rank[i] > 0)).sum()),
                "mean_score_diff_i_minus_j": float(diff.mean()) if len(diff) else np.nan,
                "max_abs_score_diff": int(diff.abs().max()) if len(diff) else 0,
                "i_dominates_j": bool(i_never_worse.all() and i_strict),
                "j_dominates_i": bool(j_never_worse.all() and j_strict),
            })
    return pd.DataFrame(records)





def validate_full_analysis(raw: pd.DataFrame, result_df: pd.DataFrame, trial: int) -> None:
    expected_rows = trial * 45
    if len(raw) != expected_rows:
        raise ValueError(f"analysis row count mismatch: {len(raw)} != {expected_rows}")
    if raw["seed"].nunique() != trial:
        raise ValueError(f"analysis unique seed mismatch: {raw['seed'].nunique()} != {trial}")
    expected_seeds = list(range(trial))
    actual_seeds = sorted(raw["seed"].unique().tolist())
    if actual_seeds != expected_seeds:
        raise ValueError(f"analysis seed range mismatch: expected 0..{trial - 1}")
    per_seed_count = raw.groupby("seed").size()
    if not (per_seed_count == 45).all():
        raise ValueError(f"analysis candidate count mismatch: {per_seed_count[per_seed_count != 45].head().to_dict()}")
    per_seed_best = raw.groupby("seed")["is_best"].sum()
    per_seed_top6 = raw.groupby("seed")["is_top6"].sum()
    if not (per_seed_best == 1).all() or int(raw["is_best"].sum()) != trial:
        raise ValueError("analysis best count mismatch")
    if not (per_seed_top6 == 6).all() or int(raw["is_top6"].sum()) != trial * 6:
        raise ValueError("analysis top6 count mismatch")
    train_expected = min(trial, 8000) * 6
    validation_expected = max(0, trial - 8000) * 6
    if int(raw.loc[raw["split"] == "train", "is_top6"].sum()) != train_expected:
        raise ValueError("analysis train top6 count mismatch")
    if int(raw.loc[raw["split"] == "validation", "is_top6"].sum()) != validation_expected:
        raise ValueError("analysis validation top6 count mismatch")
    for key in ("input_N", "input_M", "input_T"):
        detail_values = raw.groupby("seed")[key].first().sort_index()
        result_values = result_df.set_index("i")[key].sort_index()
        if not detail_values.equals(result_values):
            raise ValueError(f"result/detail {key} mismatch")


def run_fixed_macro_analysis(trial: int = FIXED_MACRO_ANALYSIS_TRIAL):
    cases = collect_unordered(analysis_case_worker, trial, "fixed macro analysis")
    raw = pd.DataFrame([row for case in cases for row in case["analysis_rows"]])
    result_df = pd.DataFrame([case["result_row"] for case in cases]).sort_values("i")
    raw = raw.sort_values(["seed", "macro_index"])
    validate_full_analysis(raw, result_df, trial)
    result_df.to_csv(RESULT_CSV, index=False)
    raw.to_csv(RAW_ANALYSIS_CSV, index=False)
    removal, _ = build_removal_metrics(raw)
    candidate = build_candidate_summary(raw, removal)
    pairwise = build_pairwise_summary(raw)
    candidate.to_csv(CANDIDATE_SUMMARY_CSV, index=False)
    pairwise.to_csv(PAIRWISE_SUMMARY_CSV, index=False)
    removal.to_csv(REMOVAL_SUMMARY_CSV, index=False)
    print(f"wrote: {RESULT_CSV}")
    print(f"wrote outputs: {OUTPUT_DIR} ({trial} files)")
    print(f"wrote: {RAW_ANALYSIS_CSV}")
    print(f"wrote: {CANDIDATE_SUMMARY_CSV}")
    print(f"wrote: {PAIRWISE_SUMMARY_CSV}")
    print(f"wrote: {REMOVAL_SUMMARY_CSV}")


def parse_args():
    parser = argparse.ArgumentParser()
    parser.add_argument("--analyze-fixed-macros", action="store_true")
    parser.add_argument("--verify-analysis-equivalence", action="store_true")
    parser.add_argument("--trial", type=int, default=None)
    return parser.parse_args()


if __name__ == "__main__":
    args = parse_args()
    if args.verify_analysis_equivalence:
        run_verify_analysis_equivalence(args.trial or DAILY_TRIAL)
    elif args.analyze_fixed_macros:
        run_fixed_macro_analysis(args.trial or FIXED_MACRO_ANALYSIS_TRIAL)
    else:
        run_simulate(args.trial or DAILY_TRIAL)
