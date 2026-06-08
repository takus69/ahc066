use proconio::input;
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::Instant;

const SOLVER_SEED: u64 = 0;
const SOLVER_VERSION: &str = "v17_rot3_balanced45_v1";
const MACRO_CANDIDATE_SET_VERSION: &str = "n_band_rot3_balanced45_v1";
const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;
const ENABLE_LOCAL_SEARCH: bool = true;
const LOCAL_SEARCH_MAX_PASSES: usize = 32;
const ENABLE_SIMULATED_ANNEALING: bool = true;
const SA_ITERATIONS: usize = 8000;
const SA_START_TEMP: f64 = 10.0;
const SA_END_TEMP: f64 = 0.5;
const SA_SWAP_PROB_NUM: usize = 4;
const SA_SWAP_PROB_DEN: usize = 10;
const FIXED_ORDER_SEARCH_ITER: usize = 20;
const ENABLE_FIXED_ORDER_SEARCH: bool = true;
const ENABLE_CONDITIONAL_FIXED_ORDER_SEARCH: bool = true;
const FIXED_ORDER_SEARCH_MIN_FIXED_SCORE: usize = 180;
const FIXED_ORDER_SEARCH_MIN_FIXED_GAIN: isize = 40;
const FIXED_ORDER_SEARCH_GATE_VERSION: &str = "fixed_score_ge_180_or_fixed_gain_ge_40";
const MACRO_MIN_LEN: usize = 2;
const MACRO_MAX_LEN: usize = 30;
const ENABLE_EXTRA_ANALYSIS: bool = false;
const ENABLE_MULTI_MACRO_ANALYSIS: bool = false;
const MULTI_MACRO_MAX_PHASES: usize = 4;
const MULTI_MACRO_TOP_CANDIDATES: usize = 400;
const MULTI_MACRO_SPLIT_EDGE_LIMIT: usize = 8;
const MULTI_MACRO_BLOCK_OCC_LIMIT: usize = 6;
const MULTI_MACRO_MAX_BLOCKS_PER_PATTERN: usize = 32;
const MACRO2_SWITCH_MAX_EVALS: usize = 80;
const R_ONLY_PATTERN_FFR: &[char] = &['F', 'F', 'R'];
const R_ONLY_PATTERN_FFFR: &[char] = &['F', 'F', 'F', 'R'];
const R_ONLY_PATTERN_FFFFR: &[char] = &['F', 'F', 'F', 'F', 'R'];
const R_ONLY_PATTERN_FFFFRF: &[char] = &['F', 'F', 'F', 'F', 'R', 'F'];
const ENABLE_ROUTE_BIAS_ANALYSIS: bool = true;
const ENABLE_DETAILED_ROUTE_BIAS_ANALYSIS: bool = false;
const ENABLE_MACRO_GREEDY_ORDER: bool = true;
const ENABLE_FIXED_MACRO_PATH_CACHE: bool = true;
const ENABLE_MACRO_GREEDY_SEARCH: bool = true;
const ENABLE_MACRO_RESELECT: bool = false;
const ENABLE_FIXED_MACRO_ORDER_DP: bool = true;
const FIXED_MACRO_ORDER_DP_VERSION: &str = "full_recompute_4dir_canonical_v1";
const ENABLE_FIXED_MACRO_TRANSITION_MATRIX: bool = true;
const FIXED_MACRO_TRANSITION_MATRIX_VERSION: &str = "lazy_flat_4x4_canonical_v1";
const ENABLE_DELTA_SAMPLING_VERIFY: bool = false;
const ENABLE_DETAILED_ANALYSIS_LOG: bool = false;
const ENABLE_STAGE_TIMING_LOG: bool = true;
const ENABLE_FIXED_MACRO_SWAP_DELTA: bool = true;
const FIXED_MACRO_SWAP_DELTA_VERSION: &str = "prefix_recompute_suffix_v1";
const FIXED_MACRO_SWAP_DELTA_VERIFY_INTERVAL: usize = 16;
const ENABLE_FIXED_MACRO_INSERT_DELTA: bool = true;
const FIXED_MACRO_INSERT_DELTA_VERSION: &str = "prefix_recompute_suffix_v1";
const FIXED_MACRO_INSERT_DELTA_VERIFY_INTERVAL: usize = 16;
const ENABLE_FIXED_MACRO_SEGMENT_RELOCATE: bool = true;
const FIXED_MACRO_SEGMENT_RELOCATE_VERSION: &str = "len2_4_prefix_recompute_suffix_v1";
const FIXED_MACRO_SEGMENT_RELOCATE_MIN_LEN: usize = 2;
const FIXED_MACRO_SEGMENT_RELOCATE_MAX_LEN: usize = 4;
const FIXED_MACRO_SEGMENT_RELOCATE_VERIFY_INTERVAL: usize = 16;
const FIXED_ORDER_NEIGHBOR_WEIGHT_SWAP: usize = 4;
const FIXED_ORDER_NEIGHBOR_WEIGHT_INSERT: usize = 4;
const FIXED_ORDER_NEIGHBOR_WEIGHT_SEGMENT_RELOCATE: usize = 2;
const FIXED_ORDER_NEIGHBOR_WEIGHT_TOTAL: usize = FIXED_ORDER_NEIGHBOR_WEIGHT_SWAP
    + FIXED_ORDER_NEIGHBOR_WEIGHT_INSERT
    + FIXED_ORDER_NEIGHBOR_WEIGHT_SEGMENT_RELOCATE;
const MACRO_RESELECT_SOURCE: &str = "macro_greedy_search_best";
const ENABLE_MACRO_UNION: bool = false;
const MACRO_UNION_VERSION: &str = "disabled_btop6_replacement_v1";
const MACRO_UNION_TOP_K: usize = 5;
const ENABLE_MACRO_BTOP6: bool = true;
const STRUCTURED_MACRO_ANALYSIS_PREFIX: &str = "STRUCTURED_MACRO_ANALYSIS\t";
const TRUE_TRANSITION_ANALYSIS_PREFIX: &str = "TRUE_TRANSITION_ANALYSIS\t";
const DYNAMIC_MACRO_SEARCH_SEED: u64 = 0xD1A6_066;
const DYNAMIC_MACRO_SEARCH_VERSION: &str = "dynamic_macro_exhaustive_v1_len2_16_rot0_1";
const DYNAMIC_MACRO_MIN_LEN: usize = 2;
const DYNAMIC_MACRO_MAX_LEN: usize = 16;
const DYNAMIC_MACRO_EXPECTED_CANDIDATE_COUNT: usize = 285;

const TRUE_DP_BEST_INSERTION_MAX_PASSES: usize = 32;
const TASK_LOCAL_PROXY_VERSION: &str = "task_local_proxy_v1_len2_16_rot0_2_top30";
const TASK_LOCAL_PROXY_MIN_LEN: usize = 2;
const TASK_LOCAL_PROXY_MAX_LEN: usize = 16;
const TASK_LOCAL_PROXY_TOP_K: usize = 30;
const ROT2_FIXED_EXPANSION_VERSION: &str = "rot2_fixed20_v1_from_task_local_20seed";

const ROT2_RESELECT_VERSION: &str = "rot2_reselect45_v1_from_v20_5";

const ROT2_RESELECT_SMALL_FREQUENCY: &[&str] = &[
    "FFFFFFFFLFFFL", "FFRFFFFFLF", "FFFFFFFRFFFFFR", "FFFFFFLFFFL",
    "FFRFFFFFFFLF", "FRFFFF", "FFRFFF", "FFRFFFFF",
    "FFFFFFFFLFFFFL", "FFFFFFFLFFFFL", "FFFFRFF", "FFFFLFFFL",
    "FFFFR", "FFFLFFFFFFFFFFRF", "RFFFF", "RFFFLFFF",
    "FFFRF", "FFFFFRF", "FFLFFF", "FFFFFFFL",
    "FFFFFFFLFF", "FFFFFFFR", "FRFFFFF", "FFFLF",
    "FFFFLFFFFFF", "FFRF", "FFFLFFF", "FLFFFFF",
    "FFLFF", "FFFFRF", "FFFFFFFFFLFFFFL", "LFFFFFFFFLFF",
    "FRFFF", "FFFR", "FFFRFFF", "FFFRFFFFFLF",
    "FFRFFFF", "FFFRFF", "FFFFFLFF", "FFFRFFFF",
    "FFFFFLF", "FFLFFFF", "FFFFRFFF", "FLFFFF",
    "FFFFFFRF",
];

const ROT2_RESELECT_SMALL_GAIN: &[&str] = &[
    "FFFFFFFFLFFFL", "FFRFFFFFFFLF", "FFRFFFFFLF", "FFFFFFFRFFFFFR",
    "FFFFFFLFFFL", "FFFLFFFFFFFFFFRF", "FFFFFFFLFFFFL", "RFFFLFFF",
    "FFFFFFFFLFFFFL", "FFFFLFFFL", "FRFFFF", "FFRFFF",
    "FFRFFFFF", "FFFFRFF", "FFFFR", "FFFFFRF",
    "RFFFF", "FFFRF", "FFFFFFFLFF", "FFLFFF",
    "FFFFFFFL", "FFFFFFFR", "FFFLF", "FRFFFFF",
    "FLFFFFF", "FFFLFFF", "FFFFLFFFFFF", "FFRF",
    "FFLFF", "FFFFRF", "LFFFFFFFFLFF", "FFFFFFFFFLFFFFL",
    "FRFFF", "FFFR", "FFFRFFF", "FFFFFLFF",
    "FFRFFFF", "FFFRFF", "FFFRFFFF", "FFFRFFFFFLF",
    "FFFFRFFF", "FFLFFFF", "FFFFFFRF", "FLFFFF",
    "FFFFFLF",
];

const ROT2_RESELECT_SMALL_BALANCED: &[&str] = &[
    "FFFFFFFFLFFFL", "FFRFFFFFLF", "FFRFFFFFFFLF", "FFFFFFFRFFFFFR",
    "FFFFFFLFFFL", "FRFFFF", "FFFFFFFLFFFFL", "FFFFFFFFLFFFFL",
    "FFRFFF", "FFFLFFFFFFFFFFRF", "FFRFFFFF", "FFFFLFFFL",
    "RFFFLFFF", "FFFFRFF", "FFFFR", "RFFFF",
    "FFFFFRF", "FFFRF", "FFLFFF", "FFFFFFFLFF",
    "FFFFFFFL", "FFFFFFFR", "FFFLF", "FRFFFFF",
    "FFFFLFFFFFF", "FLFFFFF", "FFFLFFF", "FFRF",
    "FFLFF", "FFFFRF", "LFFFFFFFFLFF", "FFFFFFFFFLFFFFL",
    "FRFFF", "FFFR", "FFFRFFF", "FFRFFFF",
    "FFFFFLFF", "FFFRFF", "FFFRFFFFFLF", "FFFRFFFF",
    "FFFFRFFF", "FFLFFFF", "FFFFFLF", "FFFFFFRF",
    "FLFFFF",
];

const ROT2_RESELECT_MEDIUM_FREQUENCY: &[&str] = &[
    "FFFRFFFFFLF", "FFFFFFFFLFFFL", "FFFFFFFFFRFFR", "FFFFRFF",
    "FFRFFFFFFFLF", "FFRFFFFFLF", "FFFFFFFFLFFFFL", "FFFFFFFFFLFFFFL",
    "FFFFFFLFFFL", "RFFFLFFF", "FFFFFFLFFFFFRF", "FFFRFFFFFLFFFF",
    "FFFLFFFFFFFFFRFF", "FFLFFFFF", "FRFFFF", "RFFFFF",
    "FFFFFFFLF", "FFFFFFFRFF", "FFFFFFFLFFFFL", "FFFFFFFRFFFFFR",
    "FRFFFFF", "FFFFRFFF", "FFFFFRFFF", "FFLFFFF",
    "FFFFFL", "FFFLFFFFF", "FFFFFFFFFFFRFFR", "FFFFFFL",
    "FFFLFFFFFF", "FFLFFFFFF", "FRFFF", "FFFFFFLFFF",
    "FFFFFFFFFLFFFLF", "FLFFFFFFFF", "FFFFLFFFFF", "FFFFFFFFFFFFRFFF",
    "FFFFFFFFFL", "LFFFFFFFFLFF", "FFFFFFFFFRFF", "FFFLFFFF",
    "FFFFFRFF", "FFFFFFFRFFF", "FFFFRFFFF", "FFFLFFFFFFFFFFRF",
    "FFFFFFFFLFF",
];

const ROT2_RESELECT_MEDIUM_GAIN: &[&str] = &[
    "FFFRFFFFFLFFFF", "FFFLFFFFFFFFFRFF", "FFFFFFFFLFFFL", "FFRFFFFFFFLF",
    "FFFRFFFFFLF", "FFRFFFFFLF", "FFFFFFLFFFFFRF", "FFFFFFFFFLFFFFL",
    "FFFFFFFFLFFFFL", "FFFFFFFFFRFFR", "FFFFFFFRFFFFFR", "FFFFFFFFFFFRFFR",
    "LFFFFFFFFLFF", "RFFFLFFF", "FFFFFFFFFLFFFLF", "FFFFFFLFFFL",
    "FFFFFFFLFFFFL", "FFLFFFFFF", "FFFFRFF", "FRFFFF",
    "FFLFFFFF", "RFFFFF", "FFFFFFFLF", "FFFFFFFRFF",
    "FFFFRFFF", "FRFFFFF", "FFFFFRFFF", "FFLFFFF",
    "FFFFFL", "FFFLFFFFF", "FFFLFFFFFF", "FFFFFFL",
    "FFFFFFLFFF", "FRFFF", "FFFFLFFFFF", "FLFFFFFFFF",
    "FFFFFFFFFFFFRFFF", "FFFFFFFFFL", "FFFFFFFFFRFF", "FFFLFFFF",
    "FFFFFRFF", "FFFFFFFRFFF", "FFFFRFFFF", "FFFLFFFFFFFFFFRF",
    "FFFFFFFFLFF",
];

const ROT2_RESELECT_MEDIUM_BALANCED: &[&str] = &[
    "FFFFFFFFLFFFL", "FFFRFFFFFLF", "FFRFFFFFFFLF", "FFRFFFFFLF",
    "FFFFFFFFFRFFR", "FFFRFFFFFLFFFF", "FFFLFFFFFFFFFRFF", "FFFFFFFFFLFFFFL",
    "FFFFFFFFLFFFFL", "FFFFFFLFFFFFRF", "FFFFRFF", "RFFFLFFF",
    "FFFFFFLFFFL", "FFFFFFFRFFFFFR", "FRFFFF", "FFLFFFFF",
    "FFFFFFFLFFFFL", "RFFFFF", "FFFFFFFFFFFRFFR", "FFFFFFFLF",
    "FFFFFFFRFF", "FFFFRFFF", "FRFFFFF", "FFFFFFFFFLFFFLF",
    "FFLFFFFFF", "FFFFFRFFF", "LFFFFFFFFLFF", "FFLFFFF",
    "FFFFFL", "FFFLFFFFF", "FFFLFFFFFF", "FFFFFFL",
    "FFFFFFLFFF", "FRFFF", "FFFFLFFFFF", "FLFFFFFFFF",
    "FFFFFFFFFFFFRFFF", "FFFFFFFFFL", "FFFFFFFFFRFF", "FFFLFFFF",
    "FFFFFRFF", "FFFFFFFRFFF", "FFFFRFFFF", "FFFLFFFFFFFFFFRF",
    "FFFFFFFFLFF",
];

const ROT2_RESELECT_LARGE_FREQUENCY: &[&str] = &[
    "FFFRFFFFFLF", "FFFFFFLFFFFFRF", "FFFLFFFFFFFFFFRF", "FFRFFFFFLF",
    "FFFLFFFFFFFFFRFF", "FFFRFFFFFLFFFF", "FFFFFFFFFLFFFFL", "FFRFFFFFFF",
    "FFRFFFFFFFLF", "FFFFFFFFFFFRFFR", "FFFFFFFFFRFFR", "FFFFFFFFLFFFL",
    "FFFFFRFFF", "FFFFRFFF", "FFRFFFFF", "FFFRFFFFFFFF",
    "FFFFFRFF", "FFFFFFLFFFFFFF", "FFFFFFFFFFL", "FFLFFFFFFFF",
    "FFFFFFFRFF", "FFFFFFRFF", "FFFFFFFFLFFFFL", "FFFFFFRFFF",
    "FFFFFFFFRFFFF", "FFFFFFFFRF", "FFFFFFFRFFF", "FFFFFFFFFFFFLFFF",
    "FFFFFFFRFFFFFR", "FFFFFFFLFFFFL", "LFFFFFFFFLFF", "FFFFFFFFFLFFFLF",
    "FFFFFFLFFFL", "FFFFFFFFFFRFFFF", "FFFFFLFFFFFFFFFF", "FFFFFRFFFFFFF",
    "RFFFLFFF", "FFFFFFFLFFFFFF", "FFFLFFFFFFF", "FFLFFFF",
    "FFFFFFFFRFFF", "FFFFFRFFFFFF", "FFFFFFRFFFF", "FFFFFFFFFRFFFFF",
    "FFFFLFFFFFFFFFF",
];

const ROT2_RESELECT_LARGE_GAIN: &[&str] = &[
    "FFFRFFFFFLF", "FFFFFFLFFFFFRF", "FFFLFFFFFFFFFFRF", "FFFRFFFFFLFFFF",
    "FFRFFFFFLF", "FFFFFFFFFLFFFFL", "FFFLFFFFFFFFFRFF", "FFFFFFFFFFFRFFR",
    "FFRFFFFFFFLF", "FFFFFFFFFRFFR", "FFFFFFFFLFFFL", "FFRFFFFFFF",
    "FFFFRFFF", "FFFFFRFFF", "FFRFFFFF", "FFFRFFFFFFFF",
    "FFFFFRFF", "FFFFFFLFFFFFFF", "FFLFFFFFFFF", "FFFFFFFFFFL",
    "FFFFFFFRFF", "FFFFFFRFF", "FFFFFFFFLFFFFL", "FFFFFFFRFFF",
    "FFFFFFFFRF", "FFFFFFFFRFFFF", "FFFFFFRFFF", "FFFFFFFFFFRFFFF",
    "FFFFFFFFFFFFLFFF", "FFFFFLFFFFFFFFFF", "LFFFFFFFFLFF", "FFFFFFFFFLFFFLF",
    "FFFFFFFRFFFFFR", "FFFFFFLFFFL", "FFFFFFFLFFFFL", "FFFFFFFFFFFRFFFF",
    "FFFFFFFFFFFFLFF", "FFFFFFFFFFFFRFFF", "FFFFFFFFFRFFFFF", "FFFFFFFLFFFFFF",
    "FFFFFFFFFLFFFF", "FFFFFRFFFFFFF", "FFFFLFFFFFFFFFF", "FFFFFFFFLFFF",
    "FFFLFFFFFFF",
];

const ROT2_RESELECT_LARGE_BALANCED: &[&str] = &[
    "FFFRFFFFFLF", "FFFFFFLFFFFFRF", "FFFLFFFFFFFFFFRF", "FFRFFFFFLF",
    "FFFRFFFFFLFFFF", "FFFLFFFFFFFFFRFF", "FFFFFFFFFLFFFFL", "FFFFFFFFFFFRFFR",
    "FFRFFFFFFFLF", "FFRFFFFFFF", "FFFFFFFFFRFFR", "FFFFFFFFLFFFL",
    "FFFFRFFF", "FFFFFRFFF", "FFRFFFFF", "FFFRFFFFFFFF",
    "FFFFFRFF", "FFFFFFLFFFFFFF", "FFLFFFFFFFF", "FFFFFFFFFFL",
    "FFFFFFFRFF", "FFFFFFRFF", "FFFFFFFFLFFFFL", "FFFFFFFRFFF",
    "FFFFFFFFRF", "FFFFFFFFRFFFF", "FFFFFFRFFF", "FFFFFFFFFFFFLFFF",
    "FFFFFFFFFFRFFFF", "LFFFFFFFFLFF", "FFFFFFFRFFFFFR", "FFFFFFFFFLFFFLF",
    "FFFFFLFFFFFFFFFF", "FFFFFFFLFFFFL", "FFFFFFLFFFL", "FFFFFFFLFFFFFF",
    "FFFFFRFFFFFFF", "FFFFFFFFFFFRFFFF", "FFFFFFFFFRFFFFF", "FFFLFFFFFFF",
    "FFFFFFFFFFFFRFFF", "FFLFFFF", "FFFFFFFFFFFFLFF", "FFFFLFFFFFFFFFF",
    "RFFFLFFF",
];

const ROT2_FIXED_CANDIDATES: &[&str] = &[
    "FFFFFFFFLFFFFL",
    "FFFFFFFFLFFFL",
    "FFFRFFFFFLFFFF",
    "FFFFFFLFFFFFRF",
    "FFFRFFFFFLF",
    "FFRFFFFFLF",
    "FFFLFFFFFFFFFFRF",
    "FFFLFFFFFFFFFRFF",
    "FFFFFFFFFFFRFFR",
    "LFFFFFFFFLFF",
    "FFFFFFFFFLFFFLF",
    "FFRFFFFFFFLF",
    "FFFFFFFFFRFFR",
    "FFFFFFFRRF",
    "FFFFFFFRFFFFFR",
    "FFFFFFLFFFL",
    "FFFFFFFFFLFFFFL",
    "FFFFFFFLFFFFL",
    "FFFFLFFFL",
    "RFFFLFFF",
];
const BAND_MACRO_VERSION: &str = "n_band_dynamic_rank_v1";
const BAND_SMALL_MAX_N: usize = 12;
const BAND_MEDIUM_MAX_N: usize = 16;
const BAND_COMPACT_COUNT: usize = 24;
const BAND_MEDIUM_COUNT: usize = 36;
const BAND_FULL_COUNT: usize = 45;
const BAND_SMALL_MACROS: &[&str] = &[
    "FFFFFFFLF", "FFFFFFFLFF", "FFRFFFFF", "FFRFFF", "FRFFFF", "FFFFFRF",
    "FFFFLFFFFFFF", "FFFFRFFF", "FFFFLFFF", "FLFFFFF", "FFFLFFF", "FFFLFFFF",
    "RFFFF", "FFLFFF", "FFFFFFFRFFF", "FFLFFFF", "FFFFFFFLFFF", "FFFFFFLFFFF",
    "FFLFF", "FFFFFFRF", "FFFFR", "FFFFRFF", "FFFFFFRFF", "FFFFFFFL",
    "FFFRF", "FFFFFFFR", "FFFLF", "FFFFLFFFFFF", "FFFFFLFF", "FFRF",
    "FRFFFFF", "LFFFFF", "FFFFFFFRFF", "FFFFRF", "FLFFFF", "FFFR",
    "FFFFFFLF", "FRFFF", "FFRFFFF", "FFFRFF", "FFFRFFFF", "FFFFFLF",
    "FFFFFFFFLFF", "FFFRFFF", "FFFFLFFFFF",
];
const BAND_MEDIUM_MACROS: &[&str] = &[
    "FFFFRFFF", "FFFFFFFRF", "FFFFFFFLF", "FFFFRFF", "FFFFFFFFFFFFRFFF",
    "FFFFFFFRFFFFF", "FFFLFFFFFFF", "FFFLFFFFFF", "FFFFFFFRFFFF", "FRFFFF",
    "FFFLFFFF", "FFLFFFFF", "FFFFLFFFFF", "FFFLFFFFF", "FFFFFRFFF",
    "FFFFFFFFLFF", "FFFFFFLFF", "FFFFFFFRFF", "FFFFFRFFFFFFFFF", "FLFFFFFFFF",
    "FFFFRFFFF", "FFFFFFFFFRFFFFF", "FFFFFFLFFFFF", "FFFFFFFFFLFFFF", "FRFFFFFFF",
    "FFFFFFFFLFFFF", "FFFFLFFFFFFF", "FFFFFFFRFFF", "FFFFFFFFRFFFF", "FFFFFFLFFF",
    "FFLFFFFFF", "FFLFFFF", "FRFFFFF", "FRFFF", "FFFFFFL", "RFFFFF",
    "FFFFFRFF", "FFFFLFFFFFF", "FFFFFFFFFLFF", "FFFFFFRFFFFF", "FFFFLFF",
    "FFFFFL", "FFFFFFFFLF", "FFFFFFFFFL", "FFFFFFFFFRFF",
];
const BAND_LARGE_MACROS: &[&str] = &[
    "FFFFFFFFFFRFFFF", "FFFFFFFFFFFRFFFF", "FFFFFFFFFFFFLFFF", "FFFFFFRFFFFFFF",
    "FFFFFFFFFFFFLFF", "FFFFFFLFFFFF", "FFFFFFFFFFFFRFFF", "FFFFFFFFFRFFFFF",
    "FFFFFFFLFFFFFF", "FFFFFFFFFLFFFF", "FFFFFFLFFFFFFF", "FFFFFFFFFLFFF",
    "FFFFFRFFFFFFF", "FFFFRFFF", "FFFRFFFFFFFF", "FFRFFFFFFF",
    "FFFFFFFFFFFLFFF", "FFFFFRFF", "FFFFFLFFFFFFFFFF", "FFLFFFFFFFF",
    "FFFFFFFRFFF", "FFFFFFFFFFLFFF", "FFFFLFFFFFFFFFF", "FFRFFFFF",
    "FFFFFFFFLFFF", "FFFFFFRFFFFFFFFF", "FFFFFFFFRF", "FFFFFFFFFRFF",
    "FFFFFRFFF", "FFFFFFFFFFL", "FFFLFFFFFFF", "FFFFFFFFFLFFFFF",
    "FFLFFFF", "FFFFFFRFF", "FFFFFFFFFRFFFF", "FFFFFFFFFFRFFF",
    "FFFFFFFFRFFFF", "FFFFFRFFFFFF", "FFFFFFFFFRFFF", "FFFFFFFFRFFF",
    "FFFFFFFRFF", "FFFFFFRFFF", "FFFFFFRFFFF", "FFFFFRFFFFFFFF",
    "FFFFFFFFFFFRFFF",
];
const BAND_FIXED_INSURANCE_MACROS: &[&str] = &[
    "FFFFFFRFF", "FFFFFLF", "FFFFFFFFLFF", "FFFFFFLFF", "FFFFFFFFFR",
    "FFFFFFFFFRF", "FFFFFFFLF", "FFFFFL", "FFFFLF", "FFFFR",
];

const TRUE_ORDER_DP_ANALYSIS_PREFIX: &str = "TRUE_ORDER_DP_ANALYSIS\t";
const ENABLE_TRUE_ORDER_DP_CANDIDATE: bool = true;
const TRUE_DP_TOP6_ANALYSIS_ENV: &str = "AHC066_TRUE_DP_TOP6_ANALYSIS";

fn true_dp_top6_analysis_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var(TRUE_DP_TOP6_ANALYSIS_ENV)
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}
const ROT3_MACRO_ANALYSIS_ENV: &str = "AHC066_ROT3_MACRO_ANALYSIS";
const ROT3_MACRO_ANALYSIS_VERSION: &str = "rot3_len6_16_ftotal3_15_b_eval_v1";
const ROT3_MACRO_MIN_LEN: usize = 6;
const ROT3_MACRO_MAX_LEN: usize = 16;
const ROT3_MACRO_MIN_F_TOTAL: usize = 3;
const ROT3_MACRO_MAX_F_TOTAL: usize = 15;
const ROT3_MACRO_PREFIX_F_MAX: usize = 12;
const ROT3_MACRO_MIDDLE_F_MAX: usize = 8;
const ROT3_MACRO_SUFFIX_F_MAX: usize = 12;
const ROT3_MACRO_TOP_OUTPUT_COUNT: usize = 6;
const ROT3_SA_TOP_LOG_COUNT: usize = 10;

const ROT3_MACRO_SA_ANALYSIS_ENV: &str = "AHC066_ROT3_MACRO_SA_ANALYSIS";
const ROT3_MACRO_SA_ANALYSIS_VERSION: &str = "rot3_sa_len6_16_ftotal3_15_b_eval_v1";
const ROT3_SA_RESTARTS: usize = 16;
const ROT3_SA_ITER_PER_RESTART: usize = 100;
const ROT3_SA_EVAL_LIMIT: usize = 1500;
const ROT3_SA_ARCHIVE_LIMIT: usize = 200;
const ROT3_SA_START_TEMP: f64 = 10.0;
const ROT3_SA_END_TEMP: f64 = 0.5;
const ROT3_SA_SEED: u64 = 0xA6C0_66F3;
const ROT3_SA_PROMISING_MACROS: &[&str] = &[
    "FFFFRFFFFFFFRR",
    "RFFFFFFFLFFFFL",
    "FRFFFFFFFLFFFL",
    "FFRFFFFFFFLFFL",
    "FFFRFFFFFFFLFL",
    "FFFFRFFFFFFFLL",
];

const ROT3_FIXED_C_ANALYSIS_ENV: &str = "AHC066_ROT3_FIXED_C_ANALYSIS";
const ROT3_FIXED_C_ANALYSIS_VERSION: &str = "rot3_fixed30_c_eval_v1";
const ROT3_FIXED_C_B_TOP_K: usize = 6;
const ROT3_FIXED_CANDIDATE_NAMES: &[&str] = &[
    "FFFFRFFFFFFFFLFL",
    "FFFRFFFFFFFLFL",
    "FFFFRFFFFFFFLFL",
    "FFFFLFFFFFFFRFR",
    "FFFFLFFFFFFFFRFR",
    "FFFFFLFFFFFFRFR",
    "FFFFFFLFFFFFRFR",
    "FFFFFRFFFFFLFL",
    "FFFFFRFFFFFFFLFL",
    "FFFFFFRFFFFFLFFL",
    "FFFFFFRFFFFFLFL",
    "FFFFRFFFFFFLFL",
    "FFFFFFLFFFFFFRFR",
    "FFFFFFFRFFFFFLFL",
    "FFFFFFFRFFFFLFL",
    "FFFFRFFFFFFFRR",
    "RFFFFFFFLFFFFL",
    "FRFFFFFFFLFFFL",
    "FFRFFFFFFFLFFL",
    "FFFFRFFFFFFFLL",
    "FFFFRFFFFFFFLFFL",
    "FFFFFRFFFFFFLFL",
    "FFFFFFRFFFFFFLFL",
    "FFFFLFFFFFFRFR",
    "FFFFFLFFFFFRFR",
    "FFFFFFLFFFFRFR",
    "FFFFFFFLFFFFFRFR",
    "FFFFFFFLFFFFRFR",
    "FFFRFFFFFFFFLFL",
    "FFRFFFFFFFFLFL",
];

fn rot3_fixed_c_analysis_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var(ROT3_FIXED_C_ANALYSIS_ENV)
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}

fn rot3_fixed_candidate_entries() -> &'static [(&'static str, &'static [char], bool)] {
    static ENTRIES: OnceLock<Vec<(&'static str, &'static [char], bool)>> = OnceLock::new();
    ENTRIES
        .get_or_init(|| {
            let mut seen = HashSet::new();
            let mut entries = Vec::new();
            for &name in ROT3_FIXED_CANDIDATE_NAMES {
                if !seen.insert(name) {
                    continue;
                }
                let ops: Vec<char> = name.chars().collect();
                let leaked_ops: &'static [char] = Box::leak(ops.into_boxed_slice());
                entries.push((name, leaked_ops, true));
            }
            entries
        })
        .as_slice()
}

const ROT3_COMPRESS45_ANALYSIS_ENV: &str = "AHC066_ROT3_COMPRESS45_ANALYSIS";
const ROT3_COMPRESS45_ANALYSIS_VERSION: &str = "rot3_fixed30_compress45_eval_v1";

const ROT3_SPEED_ANALYSIS_ENV: &str = "AHC066_ROT3_SPEED_ANALYSIS";
const ROT3_SPEED_ANALYSIS_VERSION: &str = "rot3_speed_variants_iter20000_cond20000_15000_top5_v1";
const ROT3_SPEED_ITER_20000: usize = 20000;
const ROT3_SPEED_ITER_15000: usize = 15000;
const ROT3_SPEED_COND_ITER: usize = 20000;
const ROT3_SPEED_TOP5: usize = 5;
const ROT3_SPEED_DEFAULT_TOPK: usize = MACRO_UNION_TOP_K;


const ROT3_COMPRESS45_SMALL_FREQUENCY: &[&str] = &[
    "FFFFRFF", "FFFRFFFFFFFLFL", "FFFRFFFFFFFFLFL", "FFFFFFLFFFFRFR", "FFFFFLFFFFFRFR",
    "FFFFFFLFFFFFRFR", "FFRFFFFFFFFLFL", "FFFFLFFFFFFFRFR", "FFFFRFFFFFFFLFL", "FFFFRFFFFFFFFLFL",
    "FFFFFRFFFFFLFL", "FFFFR", "FFFFRF", "FFFFLFFFFFFFFRFR", "FFFFLFFFFFFRFR",
    "FFFFFLFFFFFFRFR", "FFFFRFFFFFFFRR", "FFFFRFFFFFFLFL", "RFFFF", "FFFFFFLFFFL",
    "FFFFFFLFFFFFFRFR", "FFFFFFFRFFFFFLFL", "FFFRF", "FRFFF", "FFFR",
    "FFFRFFF", "FFRFFFF", "FFFFFLFF", "FFFRFF", "FFFFRFFFFFFFLL",
    "FFRFFF", "FFFFFFRFFFFFLFFL", "FFRFFFFFFFLFFL", "FFFFFFFFLFFFL", "FRFFFF",
    "FFFFFRF", "FFLFFF", "FFFFFFFLFFFFFRFR", "FFFRFFFF", "FFFFRFFF",
    "FFLFFFF", "FFFFFLF", "FFFFFRFFFFFFLFL", "FFRFFFFF", "RFFFLFFF",
];

const ROT3_COMPRESS45_MEDIUM_FREQUENCY: &[&str] = &[
    "FFFFFFFRFFFFFLFL", "FFFFFFLFFFFRFR", "FFFRFFFFFFFLFL", "FFFFRFFFFFFFLFL", "FFFFLFFFFFFFRFR",
    "FFFFLFFFFFFRFR", "FFFFRFFFFFFLFL", "FFFFLFFFFFFFFRFR", "FFFFFFRFFFFFLFL", "FFFFFFFRFFFFLFL",
    "FFFFFRFFFFFLFL", "FFFFFFLFFFFFRFR", "FFFFFFRFFFFFLFFL", "FFRFFFFFFFLFFL", "FFFFRFF",
    "FFFFRFFFFFFFFLFL", "FFFFFLFFFFFRFR", "FFFFFFFLFFFFFRFR", "FFFFRFFF", "FFFFFRFF",
    "FFFFFLFFFFFFRFR", "FFFFFFFLFFFFRFR", "FFFFFFLFFFFFFRFR", "FFRFFFFFFFFLFL", "FRFFFF",
    "FFFFFRFFFFFFFLFL", "FRFFFFF", "FFFFFRFFF", "FFFFFFRFFFFFFLFL", "FFFRFFFFFFFFLFL",
    "FFFFFRFFFFFFLFL", "RFFFFF", "FFFFRFFFFFFFLFFL", "FFLFFFF", "FFFLFFFF",
    "FFFFRFFFFFFFRR", "FFLFFFFF", "FRFFFFFFFLFFFL", "FFFFFL", "FFFFFFL",
    "FRFFF", "FFFFRFFFFFFFLL", "FFFFFFFRFF", "FFFFFFFLF", "FFFFFFFFFLFFFFL",
];

const ROT3_COMPRESS45_LARGE_FREQUENCY: &[&str] = &[
    "FFFFFFLFFFFFFRFR", "FFFFFFLFFFFFRFR", "FFFFRFFFFFFFFLFL", "FFFFLFFFFFFFFRFR", "FFFFFFFLFFFFFRFR",
    "FFFFFFRFFFFFLFFL", "FFFFRFFFFFFFLFL", "FFFFLFFFFFFFRFR", "FFFFFLFFFFFFRFR", "FFFFFRFFFFFFFLFL",
    "FFFFFFFRFFFFLFL", "FFFFFFFRFFFFFLFL", "FFFFLFFFFFFRFR", "FFFFFRFFFFFLFL", "FFFFFFRFFFFFFLFL",
    "FFFFFFFLFFFFRFR", "FFFRFFFFFFFLFL", "FFFFRFFFFFFLFL", "FFFFRFFFFFFFLFFL", "FFFFFLFFFFFRFR",
    "FFFFFFLFFFFRFR", "FFFFFFRFFFFFLFL", "FFFFFRFFF", "FFFRFFFFFFFFLFL", "FFRFFFFFLF",
    "FFRFFFFFFFLFFL", "FFRFFFFFFF", "FFFFRFFF", "FFRFFFFF", "FFFFFRFF",
    "FFFFFFRFF", "FFRFFFFFFFFLFL", "FFFFFFFFFRFFR", "FFFRFFFFFFFF", "FFLFFFFFFFF",
    "FFFFFFFFFFL", "FFFFFFFRFFF", "FFFFFFFFRF", "FFFFFFFFRFFFF", "FFFFFFRFFF",
    "FFFFFFFFFLFFFLF", "FFFFFFLFFFL", "FFLFFFF", "RFFFLFFF", "FRFFFFFFFLFFFL",
];

const ROT3_COMPRESS45_SMALL_GAIN: &[&str] = &[
    "FFFFFLFFFFFFRFR", "FFFRFFFFFFFFLFL", "FFFFFFLFFFFFRFR", "FFRFFFFFFFFLFL", "FFFFFFLFFFFRFR",
    "FFFFFFFRFFFFFLFL", "FFFFLFFFFFFFRFR", "FFFFFFRFFFFFLFFL", "FFFFRFFFFFFFLFL", "FFFFRFFFFFFFFLFL",
    "FFFFFRFFFFFFLFL", "FFFFRFFFFFFFRR", "FFFFFRFFFFFLFL", "FFRFFFFFFFLFFL", "FFFFRFFFFFFLFL",
    "FFRFFF", "FFFFR", "RFFFF", "FFFRF", "FFFFFFFFLFFFL",
    "FRFFFF", "FFFFFRF", "FFLFFF", "FFFFFFFLFFFFFRFR", "FFRFFFFF",
    "RFFFLFFF", "FFFFFFFL", "FFFLF", "FRFFFFF", "FFRF",
    "FFFFFFFLFF", "FFFFLFFFFFF", "FFLFF", "FFFFRFF", "FFFRFFFFFFFLFL",
    "FFFFFLFFFFFRFR", "FFFFRF", "FFFFLFFFFFFFFRFR", "FFFFLFFFFFFRFR", "FFFFFFLFFFL",
    "FFFFFFLFFFFFFRFR", "FRFFF", "FFFR", "FFFRFFF", "FFRFFFF",
];

const ROT3_COMPRESS45_MEDIUM_GAIN: &[&str] = &[
    "FFFFLFFFFFFFFRFR", "FFFFLFFFFFFRFR", "FFFFRFFFFFFLFL", "FFFFRFFFFFFFFLFL", "FFFFFFFRFFFFFLFL",
    "FFFFFRFFFFFFFLFL", "FFFFFFLFFFFFRFR", "FFFFRFFFFFFFLFL", "FFFFFFLFFFFRFR", "FFFFFFRFFFFFLFFL",
    "FFFFFFRFFFFFLFL", "FFFFFRFFFFFFLFL", "FFFFRFFFFFFFLFFL", "FFFRFFFFFFFLFL", "FFFFFFFRFFFFLFL",
    "FFFFFFFLFFFFRFR", "FFFFLFFFFFFFRFR", "FFFFFRFFFFFLFL", "FFFFRFFFFFFFRR", "FFFFFFFLFFFFFRFR",
    "FFFFFFLFFFFFFRFR", "FFFFFLFFFFFRFR", "FFRFFFFFFFFLFL", "FRFFFFFFFLFFFL", "FFFFRFF",
    "RFFFFF", "FFLFFFFF", "FFFFFFFRFF", "FFFFRFFF", "FRFFFF",
    "FFLFFFF", "FFFFFL", "FFFFFFL", "FRFFF", "FFFFFFFLF",
    "FFFFFFFFFLFFFLF", "FFFLFFFFF", "FFFFFFLFFF", "LFFFFFFFFLFF", "FFRFFFFFFFLFFL",
    "FFFFFRFF", "FFFFFLFFFFFFRFR", "FRFFFFF", "FFFFFRFFF", "FFFFFFRFFFFFFLFL",
];

const ROT3_COMPRESS45_LARGE_GAIN: &[&str] = &[
    "FFFFFFLFFFFFFRFR", "FFFFLFFFFFFFFRFR", "FFFFRFFFFFFFLFL", "FFFFRFFFFFFFFLFL", "FFFFLFFFFFFRFR",
    "FFFFRFFFFFFFLFFL", "FFFFLFFFFFFFRFR", "FFFFFFFRFFFFFLFL", "FFFFFRFFFFFLFL", "FFFFFFFLFFFFFRFR",
    "FFFFFFRFFFFFFLFL", "FFFFFLFFFFFRFR", "FFFFFFLFFFFFRFR", "FFFFFFFLFFFFRFR", "FFFFFFLFFFFRFR",
    "FFRFFFFFFF", "FFFFRFFF", "FFRFFFFF", "FFFFFFRFFFFFLFFL", "FFFFFLFFFFFFRFR",
    "FFFFFRFFFFFFFLFL", "FFFFFFFRFFFFLFL", "FFFRFFFFFFFLFL", "FFFFRFFFFFFLFL", "FFFFFFRFFFFFLFL",
    "FFFFFRFFF", "FFFRFFFFFFFFLFL", "FFRFFFFFLF", "FFRFFFFFFFLFFL", "FFFFFRFF",
    "FFFFFFRFF", "FFRFFFFFFFFLFL", "FFFFFFFFFRFFR", "FFFRFFFFFFFF", "FFLFFFFFFFF",
    "FFFFFFFFFFL", "FFFFFFFRFFF", "FFFFFFFFRF", "FFFFFFFFRFFFF", "FFFFFFRFFF",
    "FFFFFFFFFLFFFLF", "FFFFFFLFFFL", "FFLFFFF", "RFFFLFFF", "FRFFFFFFFLFFFL",
];

const ROT3_COMPRESS45_SMALL_BALANCED: &[&str] = &[
    "FFFFFFLFFFFFRFR", "FFFFFLFFFFFFRFR", "FFFFRFF", "FFFRFFFFFFFFLFL", "FFRFFFFFFFFLFL",
    "FFFFFFLFFFFRFR", "FFFRFFFFFFFLFL", "FFFFFFFRFFFFFLFL", "FFFFLFFFFFFFRFR", "FFRFFF",
    "FFFFFLFFFFFRFR", "FFFFFFRFFFFFLFFL", "FFFFRFFFFFFFLFL", "FFFFRFFFFFFFFLFL", "FFFFFRFFFFFLFL",
    "FFFFFRFFFFFFLFL", "FFFFRFFFFFFFRR", "FFRFFFFFFFLFFL", "FFFFR", "FFFFRFFFFFFLFL",
    "RFFFF", "FFFRF", "FFFFRF", "FFFFFFFFLFFFL", "FRFFFF",
    "FFFFFRF", "FFFFLFFFFFFFFRFR", "FFLFFF", "FFFFFFFLFFFFFRFR", "FFRFFFFF",
    "FFFFLFFFFFFRFR", "RFFFLFFF", "FFFFFFFL", "FFFLF", "FFFFFFLFFFL",
    "FRFFFFF", "FFRF", "FFFFFFFLFF", "FFFFFFLFFFFFFRFR", "FFFFLFFFFFF",
    "FFLFF", "FRFFF", "FFFR", "FFFRFFF", "FFRFFFF",
];

const ROT3_COMPRESS45_MEDIUM_BALANCED: &[&str] = &[
    "FFFFLFFFFFFRFR", "FFFFLFFFFFFFFRFR", "FFFFFFFRFFFFFLFL", "FFFFRFFFFFFLFL", "FFFFFFLFFFFFRFR",
    "FFFFFFLFFFFRFR", "FFFRFFFFFFFLFL", "FFFFRFFFFFFFFLFL", "FFFFFFRFFFFFLFL", "FFFFRFF",
    "FFFFRFFFFFFFLFL", "FFFFFRFFFFFFFLFL", "FFFFFFRFFFFFLFFL", "FFFFFRFFFFFFLFL", "FFFFLFFFFFFFRFR",
    "FFFFRFFFFFFFLFFL", "FFFFFFFRFFFFLFL", "FFFFRFFFFFFFRR", "FFFFFRFFFFFLFL", "FFFFFFFLFFFFRFR",
    "FFFFFLFFFFFRFR", "RFFFFF", "FFRFFFFFFFLFFL", "FFFFFFFLFFFFFRFR", "FFFFFFLFFFFFFRFR",
    "FFLFFFFF", "FFFFRFFF", "FFRFFFFFFFFLFL", "FRFFFFFFFLFFFL", "FFFFFFFRFF",
    "FFFFFRFF", "FRFFFF", "FFLFFFF", "FFFFFL", "FFFFFLFFFFFFRFR",
    "FFFFFFL", "FRFFF", "FFFFFFFLF", "FRFFFFF", "FFFFFFFFFLFFFLF",
    "FFFLFFFFF", "FFFFFFLFFF", "FFFFFRFFF", "LFFFFFFFFLFF", "FFFFFFRFFFFFFLFL",
];

const ROT3_COMPRESS45_LARGE_BALANCED: &[&str] = &[
    "FFFFFFLFFFFFFRFR", "FFFFRFFFFFFFLFL", "FFFFFFLFFFFFRFR", "FFFFLFFFFFFFFRFR", "FFFFRFFFFFFFFLFL",
    "FFFFLFFFFFFRFR", "FFFFFFFLFFFFFRFR", "FFFFRFFFFFFFLFFL", "FFFFFFFRFFFFFLFL", "FFFFFRFFFFFLFL",
    "FFFFFFRFFFFFLFFL", "FFFFLFFFFFFFRFR", "FFFFFFRFFFFFFLFL", "FFFFFLFFFFFRFR", "FFFFFLFFFFFFRFR",
    "FFFFFFFLFFFFRFR", "FFFFFFLFFFFRFR", "FFRFFFFFFF", "FFFFFRFFFFFFFLFL", "FFFFRFFF",
    "FFRFFFFF", "FFFFFFFRFFFFLFL", "FFFRFFFFFFFLFL", "FFFFRFFFFFFLFL", "FFFFFFRFFFFFLFL",
    "FFFFFRFFF", "FFFRFFFFFFFFLFL", "FFRFFFFFLF", "FFRFFFFFFFLFFL", "FFFFFRFF",
    "FFFFFFRFF", "FFRFFFFFFFFLFL", "FFFFFFFFFRFFR", "FFFRFFFFFFFF", "FFLFFFFFFFF",
    "FFFFFFFFFFL", "FFFFFFFRFFF", "FFFFFFFFRF", "FFFFFFFFRFFFF", "FFFFFFRFFF",
    "FFFFFFFFFLFFFLF", "FFFFFFLFFFL", "FFLFFFF", "RFFFLFFF", "FRFFFFFFFLFFFL",
];

fn rot3_compress45_analysis_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var(ROT3_COMPRESS45_ANALYSIS_ENV)
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}

fn rot3_speed_analysis_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var(ROT3_SPEED_ANALYSIS_ENV)
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}

fn rot3_compress45_names_for_n(n: usize, series: &str) -> &'static [&'static str] {
    match (NBand::from_n(n), series) {
        (NBand::Small, "frequency") => ROT3_COMPRESS45_SMALL_FREQUENCY,
        (NBand::Medium, "frequency") => ROT3_COMPRESS45_MEDIUM_FREQUENCY,
        (NBand::Large, "frequency") => ROT3_COMPRESS45_LARGE_FREQUENCY,
        (NBand::Small, "gain") => ROT3_COMPRESS45_SMALL_GAIN,
        (NBand::Medium, "gain") => ROT3_COMPRESS45_MEDIUM_GAIN,
        (NBand::Large, "gain") => ROT3_COMPRESS45_LARGE_GAIN,
        (NBand::Small, "balanced") => ROT3_COMPRESS45_SMALL_BALANCED,
        (NBand::Medium, "balanced") => ROT3_COMPRESS45_MEDIUM_BALANCED,
        (NBand::Large, "balanced") => ROT3_COMPRESS45_LARGE_BALANCED,
        _ => ROT3_COMPRESS45_MEDIUM_BALANCED,
    }
}

fn build_rot3_compress45_entries(
    names: &'static [&'static str],
) -> Vec<(&'static str, &'static [char], bool)> {
    let rot3_names: HashSet<&'static str> = rot3_fixed_candidate_entries()
        .iter()
        .map(|(name, _, _)| *name)
        .collect();
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for &name in names {
        if !seen.insert(name) {
            continue;
        }
        let ops: &'static [char] =
            Box::leak(name.chars().collect::<Vec<_>>().into_boxed_slice());
        entries.push((name, ops, rot3_names.contains(name)));
    }
    entries
}


fn find_macro_ops_by_name(n: usize, target_name: &str) -> Option<&'static [char]> {
    fixed_macro_candidates_for_n(n)
        .iter()
        .find(|&&(name, _, _)| name == target_name)
        .map(|&(_, ops, _)| ops)
        .or_else(|| {
            rot3_fixed_candidate_entries()
                .iter()
                .find(|&&(name, _, _)| name == target_name)
                .map(|&(_, ops, _)| ops)
        })
}

fn rot3_macro_analysis_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var(ROT3_MACRO_ANALYSIS_ENV)
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}

fn rot3_macro_sa_analysis_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var(ROT3_MACRO_SA_ANALYSIS_ENV)
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}

const STRUCTURED_MACRO_K_MIN: usize = 2;
const STRUCTURED_MACRO_K_MAX: usize = 12;
const MACRO_BTOP6_VERSION: &str = "b_top6_only_v1";
const MACRO_GREEDY_SEARCH_ITER: usize = 30000;
const MACRO_GREEDY_SEARCH_VERSION: &str = "hc30000_swap4_insert4_segment_relocate2_len2_4_v1";
const FIXED_MACRO_PATH_CACHE_VERSION: &str = "lazy_start_state_v1";
const MACRO_GREEDY_CANDIDATE_SET_VERSION: &str = "top6_v1";
const MACRO_GREEDY_CANDIDATE_NAMES: &[&str] = &[
    "FFFFFFFFLFF",
    "FFFFFFRFF",
    "FFFFFFFFRFF",
    "FFFFFFLFF",
    "FFFFFFRF",
    "FFFFFFLF",
];
const FIXED_MACRO_CANDIDATES: &[(&str, &[char], bool)] = &[
    // Initial candidates
    ("FF", &['F', 'F'], false),
    ("FFF", &['F', 'F', 'F'], false),
    ("FFFF", &['F', 'F', 'F', 'F'], false),
    ("FFFFFF", &['F', 'F', 'F', 'F', 'F', 'F'], false),
    ("FFFFFFFFFRFF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'R', 'F', 'F'], false),
    ("FFFR", &['F', 'F', 'F', 'R'], false),
    ("FFFFR", &['F', 'F', 'F', 'F', 'R'], false),
    ("FFFFRF", &['F', 'F', 'F', 'F', 'R', 'F'], false),
    ("FFFFFFR", &['F', 'F', 'F', 'F', 'F', 'F', 'R'], false),
    ("FFFFFFFFR", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'R'], false),
    ("FFFL", &['F', 'F', 'F', 'L'], false),
    ("FFFFL", &['F', 'F', 'F', 'F', 'L'], false),
    ("FFFFLF", &['F', 'F', 'F', 'F', 'L', 'F'], false),

    // Previous derived candidates around strong long-straight + turn primitives
    ("FFFFFR", &['F', 'F', 'F', 'F', 'F', 'R'], false),
    ("FFFFFFFR", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'R'], false),
    ("FFFFFFFFFR", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'R'], false),
    ("FFFFFRF", &['F', 'F', 'F', 'F', 'F', 'R', 'F'], false),
    ("FFFFFFRF", &['F', 'F', 'F', 'F', 'F', 'F', 'R', 'F'], false),
    ("FFFFFFFRF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'R', 'F'], false),
    ("FFFFFFFFRF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'R', 'F'], false),
    ("FFFFFL", &['F', 'F', 'F', 'F', 'F', 'L'], false),
    ("FFFFFFFL", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'L'], false),
    ("FFFFFFFFL", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'L'], false),
    ("FFFFFLF", &['F', 'F', 'F', 'F', 'F', 'L', 'F'], false),
    ("FFFFFFLF", &['F', 'F', 'F', 'F', 'F', 'F', 'L', 'F'], false),
    ("FFFFFFFLF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'L', 'F'], false),
    ("FFFFFFFFLF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'L', 'F'], false),

    // Newly added short turn + one-step candidates, F^kRF / F^kLF
    ("FFRF", &['F', 'F', 'R', 'F'], true),
    ("FFLF", &['F', 'F', 'L', 'F'], true),
    ("FFFRF", &['F', 'F', 'F', 'R', 'F'], true),
    ("FFFLF", &['F', 'F', 'F', 'L', 'F'], true),

    // Newly added long turn candidates, F^kR / F^kL
    ("FFFFFFFRFF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'R', 'F', 'F'], true),
    ("FFFFFFFLFF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'L', 'F', 'F'], true),
    ("FFFFFFFFFFR", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'R'], true),
    ("FFFFFFFFFFL", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'L'], true),

    // Newly added long turn + one-step candidates, F^kRF / F^kLF
    ("FFFFFFFFFRF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'R', 'F'], true),
    ("FFFFFFFFFLF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'L', 'F'], true),
    ("FFFFFFFFFFRF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'R', 'F'], true),
    ("FFFFFFFFFFLF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'L', 'F'], true),

    // Newly added turn + two-step candidates, F^kRFF / F^kLFF
    ("FFFFRFF", &['F', 'F', 'F', 'F', 'R', 'F', 'F'], true),
    ("FFFFLFF", &['F', 'F', 'F', 'F', 'L', 'F', 'F'], true),
    ("FFFFFFRFF", &['F', 'F', 'F', 'F', 'F', 'F', 'R', 'F', 'F'], true),
    ("FFFFFFLFF", &['F', 'F', 'F', 'F', 'F', 'F', 'L', 'F', 'F'], true),
    ("FFFFFFFFRFF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'R', 'F', 'F'], true),
    ("FFFFFFFFLFF", &['F', 'F', 'F', 'F', 'F', 'F', 'F', 'F', 'L', 'F', 'F'], true),
];

fn read_input() -> Input {
    input! {
        n: usize,
        m: usize,
        t: usize,
        v: [String; n],
        h: [String; n - 1],
        bcd: [(usize, usize, usize, usize); m],
    }

    let tasks = bcd
        .into_iter()
        .map(|(b, c, d, e)| Task {
            ball: b * n + c,
            basket: d * n + e,
        })
        .collect();

    Input { n, m, t, v, h, tasks }
}

#[derive(Clone, Debug)]
struct Input {
    n: usize,
    m: usize,
    t: usize,
    v: Vec<String>,
    h: Vec<String>,
    tasks: Vec<Task>,
}

#[derive(Clone, Copy, Debug)]
struct Task {
    ball: usize,
    basket: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct LocalSearchStats {
    initial_score: usize,
    final_score: usize,
    improve_count: usize,
    swap_count: usize,
    insert_count: usize,
    passes_used: usize,
}

impl LocalSearchStats {
    fn gain(&self) -> usize {
        self.initial_score.saturating_sub(self.final_score)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct SimulatedAnnealingStats {
    initial_score: usize,
    final_score: usize,
    iter_count: usize,
    accept_count: usize,
    improve_count: usize,
    best_update_count: usize,
    swap_trial_count: usize,
    insert_trial_count: usize,
    swap_accept_count: usize,
    insert_accept_count: usize,
    swap_best_update_count: usize,
    insert_best_update_count: usize,
}

impl SimulatedAnnealingStats {
    fn gain(&self) -> usize {
        self.initial_score.saturating_sub(self.final_score)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct MacroAnalysis {
    best_len: usize,
    best_occ: usize,
    best_saving: usize,
    best_start: isize,
    candidate_count: usize,
    profitable_count: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct Macro2Analysis {
    best: MacroAnalysis,
    contains_macro_op: bool,
    basic_best: MacroAnalysis,
}

#[derive(Clone, Copy, Debug, Default)]
struct Macro2SafeAnalysis {
    best: MacroAnalysis,
    region_count: usize,
    region_len: usize,
    basic_only: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Macro2SwitchAnalysis {
    best_net_saving: isize,
    best_cut: isize,
    second_saving: usize,
    lost_p_saving: usize,
    best_len: usize,
    best_occ: usize,
    candidate_count: usize,
    profitable_count: usize,
    eval_count: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct ROnlyAnalysis {
    l_count: usize,
    base_len: usize,
    len_increase: usize,
    macro_best_len: usize,
    macro_best_occ: usize,
    macro_best_saving: usize,
    output_len_before_macro: usize,
    output_len_after_macro: usize,
    actual_saving: usize,
    gain_vs_current: isize,
    expanded: usize,
    slack: isize,
    completed: bool,
    pattern_ffr_occ: usize,
    pattern_fffr_occ: usize,
    pattern_ffffr_occ: usize,
    pattern_ffffrf_occ: usize,
}


#[derive(Clone, Copy, Debug, Default)]
struct RouteBiasAnalysis {
    enabled: bool,
    base_len: usize,
    macro_best_len: usize,
    macro_best_occ: usize,
    macro_best_saving: usize,
    output_len_before_macro: usize,
    output_len_after_macro: usize,
    actual_saving: usize,
    gain_vs_current: isize,
    completed: bool,
    expanded: usize,
    slack: isize,
    pattern_ffr_occ: usize,
    pattern_fffr_occ: usize,
    pattern_ffffr_occ: usize,
    pattern_ffffrf_occ: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct MultiMacroAnalysis {
    candidate_count: usize,
    profitable_count: usize,
    best_saving: [usize; MULTI_MACRO_MAX_PHASES + 1],
    best_phase_count: [usize; MULTI_MACRO_MAX_PHASES + 1],
    best_uses_split_interval: bool,
    best_max_phase_len: usize,
    top_candidate_saving: usize,
}

#[derive(Clone, Debug)]
struct MacroPhaseCandidate {
    start_pos: usize,
    end_pos: usize,
    pattern_len: usize,
    saving: usize,
    uses_split_interval: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct MultiMacroDpState {
    saving: usize,
    phase_count: usize,
    uses_split_interval: bool,
    max_phase_len: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct MacroApplicationStats {
    applied: bool,
    actual_saving: usize,
    output_len_before: usize,
    output_len_after: usize,
    expanded_len_after: usize,
    apply_occ: usize,
}

#[derive(Clone, Copy, Debug)]
struct SimulationResult {
    completed_count: usize,
    expanded: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct CandidateEvaluation {
    score: usize,
    a: usize,
    expanded: usize,
    completed: bool,
    slack: isize,
    safe: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct RouteBiasSelectionStats {
    selected: bool,
    selected_gain: isize,
    current_score: usize,
    route_bias_score: usize,
    current_completed: bool,
    route_bias_completed: bool,
    current_a: usize,
    route_bias_a: usize,
    current_expanded: usize,
    route_bias_expanded: usize,
    current_slack: isize,
    route_bias_slack: isize,
}

#[derive(Clone, Debug)]
struct FixedMacroAnalysis {
    best_name: String,
    best_score: usize,
    best_a: usize,
    best_expanded: usize,
    best_completed: bool,
    best_slack: isize,
    gain_vs_current: isize,
    candidate_count: usize,
    best_use_count: usize,
    best_def_len: usize,
    best_is_new_candidate: bool,
    ranked_names: Vec<&'static str>,
}

#[derive(Clone, Debug)]
struct FixedMacroCandidateAnalysisRecord {
    macro_index: usize,
    macro_name: &'static str,
    safe: bool,
    score: usize,
    completed: bool,
    a: usize,
    expanded: usize,
    slack: isize,
    rank: usize,
}

#[derive(Clone, Debug)]
struct StructuredMacroCandidate {
    candidate_index: usize,
    macro_name: String,
    macro_ops: Vec<char>,
    family: &'static str,
    k: usize,
    total_length: usize,
    max_f_run: usize,
    rotation_count: usize,
    rotation_type: &'static str,
    trailing_f_count: usize,
    overlaps_existing_45: bool,
}

#[derive(Clone, Debug)]
struct StructuredMacroAnalysisRecord {
    candidate: StructuredMacroCandidate,
    safe: bool,
    score: usize,
    completed: bool,
    v: usize,
    a: usize,
    expanded: usize,
    slack: isize,
    structured_rank: usize,
    union_rank: usize,
    existing_45_rank: usize,
    updates_existing_best: bool,
    enters_existing_top6: bool,
    existing_45_best_score: usize,
    existing_45_sixth_score: usize,
    score_delta_vs_existing_45_sixth: isize,
    displaced_existing_macro: String,
}

impl Default for FixedMacroAnalysis {
    fn default() -> Self {
        Self {
            best_name: String::new(),
            best_score: 0,
            best_a: 0,
            best_expanded: 0,
            best_completed: false,
            best_slack: 0,
            gain_vs_current: 0,
            candidate_count: 0,
            best_use_count: 0,
            best_def_len: 0,
            best_is_new_candidate: false,
            ranked_names: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
struct FixedMacroSelectionStats {
    selected: bool,
    selected_gain: isize,
    selected_name: String,
    baseline_score: usize,
    fixed_macro_score: usize,
    baseline_completed: bool,
    fixed_macro_completed: bool,
    baseline_a: usize,
    fixed_macro_a: usize,
    baseline_expanded: usize,
    fixed_macro_expanded: usize,
    baseline_slack: isize,
    fixed_macro_slack: isize,
    fixed_macro_new_candidate_selected: bool,
    fixed_macro_selected_def_len: usize,
    fixed_macro_selected_use_count: usize,
}

#[derive(Clone, Debug, Default)]
struct FixedOrderSearchStats {
    enabled: bool,
    selected: bool,
    score: usize,
    gain: isize,
    eval_macro: String,
    iter: usize,
    improve_count: usize,
    completed: bool,
    a: usize,
    expanded: usize,
    slack: isize,
    skipped: bool,
    skip_reason: String,
    condition_fixed_score: usize,
    condition_fixed_gain: isize,
    run_count_flag: usize,
    condition_passed: bool,
    gate_version: String,
    swap_try_count: usize,
    insert_try_count: usize,
    swap_improve_count: usize,
    insert_improve_count: usize,
    swap_accept_count: usize,
    insert_accept_count: usize,
    swap_gain: usize,
    insert_gain: usize,
    swap_max_gain: usize,
    insert_max_gain: usize,
    last_improve_neighbor: String,
}

#[derive(Clone, Debug, Default)]
struct MacroGreedyStats {
    enabled: bool,
    candidate_count: usize,
    candidate_set_version: String,
    selected: bool,
    best_macro: String,
    score: usize,
    gain: isize,
    completed: bool,
    a: usize,
    expanded: usize,
    slack: isize,
    order_diff_count: usize,
    order_same_position_count: usize,
    best_macro_use_count: usize,
    best_macro_def_len: usize,
}

#[derive(Clone, Debug)]
struct MacroGreedySeed {
    name: &'static str,
    macro_ops: &'static [char],
    order: Vec<usize>,
    candidate: Vec<char>,
    eval: CandidateEvaluation,
}

#[derive(Clone, Debug)]
struct MacroGreedySearchResult {
    candidate: Vec<char>,
    order: Vec<usize>,
    macro_name: &'static str,
}

#[derive(Clone, Debug, Default)]
struct MacroReselectStats {
    enabled: bool,
    source: String,
    initial_macro: String,
    best_macro: String,
    macro_changed: bool,
    score: usize,
    gain: isize,
    selected: bool,
    candidate_count: usize,
    completed: bool,
    a: usize,
    expanded: usize,
    slack: isize,
}

#[derive(Clone, Debug, Default)]
struct MacroBTop6Stats {
    enabled: bool,
    version: String,
    candidate_count: usize,
    macros: String,
    best_macro: String,
    best_b_rank: isize,
    best_score: usize,
    selected: bool,
    score: usize,
    completed: bool,
    a: usize,
    expanded: usize,
    slack: isize,
    reselect_initial_macro: String,
    reselect_best_macro: String,
    reselect_gain: isize,
    reselect_selected: bool,
}

#[derive(Clone, Debug, Default)]
struct MacroUnionStats {
    enabled: bool,
    version: String,
    candidate_count: usize,
    b_top6_count: usize,
    fixed6_count: usize,
    overlap_count: usize,
    b_only_count: usize,
    fixed_only_count: usize,
    b_top6_macros: String,
    search_macros: String,
    best_macro: String,
    best_origin: String,
    best_b_rank: isize,
    best_score: usize,
    selected: bool,
    best_b_only: bool,
    best_fixed_only: bool,
    best_both: bool,
    selected_b_only: bool,
    selected_fixed_only: bool,
    selected_both: bool,
    score: usize,
    completed: bool,
    a: usize,
    expanded: usize,
    slack: isize,
    gain_vs_fixed6: isize,
    reselect_best_macro: String,
    reselect_score: usize,
}

#[derive(Clone, Debug, Default)]
struct MacroGreedySearchStats {
    enabled: bool,
    version: String,
    iter: usize,
    selected: bool,
    best_macro: String,
    score: usize,
    gain: isize,
    improve_count: usize,
    completed: bool,
    a: usize,
    expanded: usize,
    slack: isize,
    swap_try_count: usize,
    insert_try_count: usize,
    swap_improve_count: usize,
    insert_improve_count: usize,
    swap_gain: usize,
    insert_gain: usize,
    swap_max_gain: usize,
    insert_max_gain: usize,
    improved_macro_count: usize,
    best_initial_score: usize,
    best_final_score: usize,
    best_order_diff_count: usize,
    best_macro_use_count: usize,
}


#[derive(Clone, Debug)]
struct FixedMacroDijkstraResult {
    dist: Vec<(usize, usize)>,
    // usize::MAX means no predecessor. Otherwise encoded as previous_state * 4 + op_code.
    // op_code: F=0, R=1, L=2, P=3.
    prev: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
struct FixedMacroCacheStats {
    dijkstra_run_count: usize,
    hit_count: usize,
    miss_count: usize,
    path_query_count: usize,
    reconstructed_path_count: usize,
    fallback_count: usize,
    peak_entries: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FixedMacroOrderDpEvaluation {
    output_cost: usize,
    expanded_cost: usize,
    final_dir: usize,
    reachable: bool,
    safe: bool,
}

#[derive(Clone, Debug, Default)]
struct FixedMacroOrderDpStats {
    eval_count: usize,
    match_count: usize,
    mismatch_count: usize,
    fallback_count: usize,
    transition_query_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FixedMacroTransitionCost {
    output_cost: usize,
    expanded_cost: usize,
    reachable: bool,
}

#[derive(Clone, Debug)]
struct FixedMacroTransitionMatrix {
    macro_output_cost: usize,
    macro_expanded_cost: usize,
    initial: Vec<FixedMacroTransitionCost>,
    between: Vec<FixedMacroTransitionCost>,
}

impl FixedMacroTransitionMatrix {
    fn initial_index(task: usize, end_dir: usize) -> usize {
        task * 4 + end_dir
    }

    fn between_index(
        task_count: usize,
        from_task: usize,
        to_task: usize,
        start_dir: usize,
        end_dir: usize,
    ) -> usize {
        ((((from_task * task_count) + to_task) * 4 + start_dir) * 4) + end_dir
    }
}

#[derive(Clone, Debug)]
struct FixedMacroTransitionMatrixForAnalysis {
    matrix: FixedMacroTransitionMatrix,
    initial_pickup_dir: Vec<usize>,
    between_pickup_dir: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
struct TrueTransitionAnalysisStats {
    macro_count: usize,
    task_count: usize,
    matrix_count: usize,
    cell_count: usize,
    both_reachable_count: usize,
    current_only_reachable_count: usize,
    true_only_reachable_count: usize,
    both_unreachable_count: usize,
    true_better_count: usize,
    equal_count: usize,
    true_worse_count: usize,
    output_improvement_sum: usize,
    output_improvement_max: usize,
    expanded_improvement_sum: usize,
    expanded_improvement_max: usize,
    improved_task_count: usize,
    improved_matrix_count: usize,
    pickup_dir_different_count: usize,
    pickup_dir_change_improved_count: usize,
    true_pickup_dir_count: [usize; 4],
    current_build_us: u128,
    true_build_us: u128,
}

#[derive(Clone, Debug)]
struct TrueOrderDpAnalysisOrder {
    macro_name: String,
    order_kind: &'static str,
    order: Vec<usize>,
}

#[derive(Clone, Copy, Debug)]
struct TrueOrderDpState {
    output_cost: usize,
    expanded_cost: usize,
    reachable: bool,
}

impl Default for TrueOrderDpState {
    fn default() -> Self {
        Self {
            output_cost: usize::MAX,
            expanded_cost: usize::MAX,
            reachable: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct TrueOrderDpEvaluation {
    output_cost: usize,
    expanded_cost: usize,
    final_dir: usize,
    reachable: bool,
    reachable_state_sum: usize,
    processed_task_count: usize,
    multiple_parent_task_count: usize,
    chosen_dirs: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
struct TrueOrderDpAnalysisStats {
    macro_count: usize,
    order_count: usize,
    base_order_count: usize,
    search_order_count: usize,
    task_count: usize,
    candidate_count: usize,
    true_better_count: usize,
    equal_count: usize,
    true_worse_count: usize,
    output_improvement_sum: usize,
    output_improvement_max: usize,
    expanded_improvement_sum: usize,
    expanded_improvement_max: usize,
    improved_macro_names: std::collections::HashSet<String>,
    improved_order_count: usize,
    final_dir_different_count: usize,
    intermediate_dir_different_task_count: usize,
    reachable_state_sum: usize,
    reachable_state_task_count: usize,
    multiple_parent_task_count: usize,
    current_transition_build_us: u128,
    true_transition_build_us: u128,
    current_dp_us: u128,
    true_dp_us: u128,
}


#[derive(Clone, Debug, Default)]
struct TrueOrderDpCandidateStats {
    enabled: bool,
    built: bool,
    safe: bool,
    completed: bool,
    selected: bool,
    score: usize,
    baseline_score: usize,
    gain: isize,
    predicted_output: usize,
    actual_output: usize,
    predicted_expanded: usize,
    actual_expanded: usize,
    mismatch: bool,
    fallback: bool,
    parent_restore_failed: bool,
    unreachable: bool,
    build_time_us: u64,
    transition_time_us: u64,
    dp_time_us: u64,
    reconstruct_time_us: u64,
    validate_time_us: u64,
}

#[derive(Clone, Debug, Default)]
struct TrueDpTop6AnalysisStats {
    enabled: bool,
    candidate_count: usize,
    applied_count: usize,
    built_count: usize,
    safe_count: usize,
    fallback_count: usize,
    unreachable_count: usize,
    parent_failure_count: usize,
    mismatch_count: usize,
    output_mismatch_count: usize,
    expanded_mismatch_count: usize,
    completed_failure_count: usize,
    safe_failure_count: usize,
    baseline_score: usize,
    top6_score: usize,
    gain: isize,
    selected: bool,
    reversal: bool,
    baseline_b_rank: isize,
    selected_b_rank: isize,
    macro_changed: bool,
    transition_time_us: u64,
    dp_time_us: u64,
    reconstruct_time_us: u64,
    validate_time_us: u64,
    total_time_us: u64,
    dijkstra_additional_runs: usize,
    cache_hit_count: usize,
    cache_miss_count: usize,
    transition_build_count: usize,
    transition_reuse_count: usize,
    normal_enabled: bool,
    normal_built: bool,
    normal_safe: bool,
    normal_selected: bool,
    normal_gain: isize,
}

#[derive(Clone, Debug, Default)]
struct FixedMacroTransitionMatrixStats {
    build_count: usize,
    reuse_count: usize,
    entry_count: usize,
    lookup_count: usize,
    build_path_query_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FixedOrderNeighborKind {
    Swap,
    Insert,
    SegmentRelocate,
}

#[derive(Clone, Debug, Default)]
struct FixedMacroSwapDeltaStats {
    eval_count: usize,
    recomputed_task_count: usize,
    full_task_count: usize,
    match_count: usize,
    mismatch_count: usize,
    fallback_count: usize,
    accept_count: usize,
}

#[derive(Clone, Debug, Default)]
struct FixedMacroInsertDeltaStats {
    eval_count: usize,
    recomputed_task_count: usize,
    full_task_count: usize,
    match_count: usize,
    mismatch_count: usize,
    fallback_count: usize,
    accept_count: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct StageTimingStats {
    total_us: u64,
    precompute_us: u64,
    a_order_search_us: u64,
    a_normal_candidate_us: u64,
    a_route_bias_us: u64,
    b_fixed_macro_45_us: u64,
    b_fixed_order_search_us: u64,
    c_macro_greedy_build_us: u64,
    c_transition_matrix_us: u64,
    c_macro_greedy_search_us: u64,
    c_macro_reselect_us: u64,
    c_macro_union_build_us: u64,
    c_macro_union_search_us: u64,
    c_macro_union_total_us: u64,
    c_btop6_build_us: u64,
    c_btop6_search_us: u64,
    c_btop6_reselect_us: u64,
    c_btop6_total_us: u64,
    fixed_macro_dijkstra_us: u64,
    fixed_macro_path_reconstruct_us: u64,
    transition_matrix_build_us: u64,
    final_select_us: u64,
}

#[derive(Clone, Debug, Default)]
struct FixedMacroSegmentRelocateStats {
    try_count: usize,
    improve_count: usize,
    accept_count: usize,
    gain: usize,
    max_gain: usize,
    eval_count: usize,
    recomputed_task_count: usize,
    full_task_count: usize,
    match_count: usize,
    mismatch_count: usize,
    fallback_count: usize,
    len_try_count: [usize; 5],
    len_improve_count: [usize; 5],
    len_gain: [usize; 5],
}


#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct DynamicMacroShape {
    prefix_f: usize,
    rotation: Option<char>,
    suffix_f: usize,
}

impl DynamicMacroShape {
    fn len(&self) -> usize {
        self.prefix_f + self.suffix_f + usize::from(self.rotation.is_some())
    }

    fn to_ops(&self) -> Vec<char> {
        let mut ops = Vec::with_capacity(self.len());
        ops.extend(std::iter::repeat('F').take(self.prefix_f));
        if let Some(rotation) = self.rotation {
            ops.push(rotation);
        }
        ops.extend(std::iter::repeat('F').take(self.suffix_f));
        ops
    }

    fn to_name(&self) -> String {
        self.to_ops().into_iter().collect()
    }

    fn valid(&self) -> bool {
        self.len() >= DYNAMIC_MACRO_MIN_LEN
            && self.len() <= DYNAMIC_MACRO_MAX_LEN
            && match self.rotation {
                None => self.prefix_f >= DYNAMIC_MACRO_MIN_LEN && self.suffix_f == 0,
                Some('R') | Some('L') => self.prefix_f + self.suffix_f + 1 >= DYNAMIC_MACRO_MIN_LEN,
                _ => false,
            }
    }

    fn from_ops(ops: &[char]) -> Option<Self> {
        if ops.len() < DYNAMIC_MACRO_MIN_LEN || ops.len() > DYNAMIC_MACRO_MAX_LEN {
            return None;
        }
        let rotations: Vec<(usize, char)> = ops
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, op)| *op == 'R' || *op == 'L')
            .collect();
        if ops.iter().any(|&op| op != 'F' && op != 'R' && op != 'L') || rotations.len() > 1 {
            return None;
        }
        if rotations.is_empty() {
            return Some(Self { prefix_f: ops.len(), rotation: None, suffix_f: 0 });
        }
        let (position, rotation) = rotations[0];
        if ops[..position].iter().any(|&op| op != 'F')
            || ops[position + 1..].iter().any(|&op| op != 'F')
        {
            return None;
        }
        Some(Self {
            prefix_f: position,
            rotation: Some(rotation),
            suffix_f: ops.len() - position - 1,
        })
    }
}

#[derive(Clone, Debug)]
struct DynamicMacroEvaluatedEntry {
    shape: DynamicMacroShape,
    eval: CandidateEvaluation,
}

#[derive(Clone, Debug, Default)]
struct DynamicMacroSearchStats {
    enabled: bool,
    version: String,
    min_len: usize,
    max_len: usize,
    candidate_count: usize,
    safe_count: usize,
    unsafe_count: usize,
    enum_time_us: u64,
    evaluation_time_us: u64,
    b_dijkstra_time_us: u64,
    b_transition_time_us: u64,
    top6_count: usize,
    top6_macros: String,
    top6_scores: String,
    top6_lengths: String,
    top6_rotations: String,
    top6_prefix_f: String,
    top6_suffix_f: String,
    fixed45_overlap_count: usize,
    fixed_btop6_overlap_count: usize,
    top6_suffix_ge3_count: usize,
    top6_suffix_max: usize,
    top6_prefix_mean_x1000: usize,
    top6_suffix_mean_x1000: usize,
    fixed_only_score: usize,
    fixed_only_best_macro: String,
    dynamic_only_score: usize,
    dynamic_only_gain_vs_fixed: isize,
    dynamic_only_best_macro: String,
    dynamic_only_best_b_rank: isize,
    dynamic_only_best_outside_fixed45: bool,
    dynamic_only_true_dp_selected: bool,
    union_score: usize,
    union_gain_vs_fixed: isize,
    union_gain_vs_dynamic: isize,
    union_best_macro: String,
    union_best_source: String,
    union_candidate_count: usize,
    union_invariant_ok: bool,
    dynamic_only_c_build_time_us: u64,
    dynamic_only_c_search_time_us: u64,
    dynamic_only_c_true_dp_time_us: u64,
    union_merge_time_us: u64,
    experiment_total_time_us: u64,
    completed: bool,
    v_eq_m: bool,
    a_le_t: bool,
    expanded_le_t: bool,
    min_slack: isize,
    mismatch: bool,
    fallback: bool,
}

#[derive(Clone, Debug)]
struct DynamicCSeriesResult {
    score: usize,
    best_macro: String,
    candidate_count: usize,
    true_dp_selected: bool,
    elapsed_us: u64,
    build_time_us: u64,
    search_time_us: u64,
    true_dp_time_us: u64,
    safe: bool,
    completed: bool,
    a: usize,
    expanded: usize,
    slack: isize,
}


#[derive(Clone, Copy, Debug)]
enum NBand {
    Small,
    Medium,
    Large,
}

impl NBand {
    fn from_n(n: usize) -> Self {
        if n <= BAND_SMALL_MAX_N { Self::Small }
        else if n <= BAND_MEDIUM_MAX_N { Self::Medium }
        else { Self::Large }
    }
    fn name(self) -> &'static str {
        match self { Self::Small => "small", Self::Medium => "medium", Self::Large => "large" }
    }
    fn macros(self) -> &'static [&'static str] {
        match self { Self::Small => BAND_SMALL_MACROS, Self::Medium => BAND_MEDIUM_MACROS, Self::Large => BAND_LARGE_MACROS }
    }
}

fn build_fixed_macro_entries(
    names: &'static [&'static str],
) -> Vec<(&'static str, &'static [char], bool)> {
    names
        .iter()
        .map(|&name| {
            let ops: &'static [char] =
                Box::leak(name.chars().collect::<Vec<_>>().into_boxed_slice());
            (name, ops, true)
        })
        .collect()
}

fn fixed_macro_candidates_for_n(
    n: usize,
) -> &'static [(&'static str, &'static [char], bool)] {
    static SMALL: OnceLock<Vec<(&'static str, &'static [char], bool)>> = OnceLock::new();
    static MEDIUM: OnceLock<Vec<(&'static str, &'static [char], bool)>> = OnceLock::new();
    static LARGE: OnceLock<Vec<(&'static str, &'static [char], bool)>> = OnceLock::new();

    match NBand::from_n(n) {
        NBand::Small => SMALL
            .get_or_init(|| build_rot3_compress45_entries(ROT3_COMPRESS45_SMALL_BALANCED))
            .as_slice(),
        NBand::Medium => MEDIUM
            .get_or_init(|| build_rot3_compress45_entries(ROT3_COMPRESS45_MEDIUM_BALANCED))
            .as_slice(),
        NBand::Large => LARGE
            .get_or_init(|| build_rot3_compress45_entries(ROT3_COMPRESS45_LARGE_BALANCED))
            .as_slice(),
    }
}

#[derive(Clone, Debug, Default)]
struct BandMacroSeriesResult {
    name: String,
    candidate_count: usize,
    top6_macros: String,
    fixed45_overlap_count: usize,
    suffix_ge3_count: usize,
    score: usize,
    best_macro: String,
    best_b_rank: isize,
    best_outside_fixed45: bool,
    b_eval_time_us: u64,
    b_dijkstra_time_us: u64,
    b_transition_time_us: u64,
    c_build_time_us: u64,
    c_search_time_us: u64,
    true_dp_time_us: u64,
    completed: bool,
    v_eq_m: bool,
    a_le_t: bool,
    expanded_le_t: bool,
    min_slack: isize,
    mismatch: bool,
    fallback: bool,
}


#[derive(Clone, Debug)]
struct TaskLocalMacroCandidate {
    name: String,
    ops: Vec<char>,
    rotation_count: usize,
    prefix_f: usize,
    middle_f: usize,
    suffix_f: usize,
    rotation_sequence: String,
}

#[derive(Clone, Debug, Default)]
struct TaskLocalProxyEntry {
    candidate_index: usize,
    name: String,
    rotation_count: usize,
    local_output_sum: u128,
    local_expanded_sum: u128,
    connection_output_sum: u128,
    connection_expanded_sum: u128,
    reachable_direction_pairs: usize,
}

#[derive(Clone, Debug, Default)]
struct TaskLocalSeriesResult {
    name: String,
    topk_count: usize,
    topk_macros: String,
    topk_rotation2_count: usize,
    b_candidate_count: usize,
    b_top6_macros: String,
    b_top6_rotation2_count: usize,
    b_score: usize,
    c_score: usize,
    best_macro: String,
    best_b_rank: isize,
    best_rotation_count: usize,
    best_outside_current45: bool,
    true_dp_selected: bool,
    c_build_time_us: u64,
    c_search_time_us: u64,
    true_dp_time_us: u64,
    safe: bool,
    completed: bool,
    a: usize,
    expanded: usize,
    slack: isize,
    fallback: bool,
}

#[derive(Clone, Debug, Default)]
struct TaskLocalProxyStats {
    enabled: bool,
    version: String,
    candidate_count: usize,
    rotation0_count: usize,
    rotation1_count: usize,
    rotation2_count: usize,
    eval_time_us: u64,
    local_time_us: u64,
    connection_time_us: u64,
    dijkstra_time_us: u64,
    transition_time_us: u64,
    lambda0: TaskLocalSeriesResult,
    lambda_inv_m: TaskLocalSeriesResult,
    lambda_inv_sqrt_m: TaskLocalSeriesResult,
    lambda1: TaskLocalSeriesResult,
    union: TaskLocalSeriesResult,
    union_stage1_count: usize,
    union_best_proxy_source: String,
    baseline_score: usize,
    best_score: usize,
    gain: isize,
    best_series: String,
    best_macro: String,
    best_rotation_count: usize,
    best_outside_current45: bool,
    union_with_baseline_score: usize,
    union_with_baseline_gain: isize,
    union_invariant_ok: bool,
    best_local_gain_sum: isize,
    best_improved_task_count: usize,
    best_improved_direction_pair_count: usize,
    best_reachable_direction_pair_count: usize,
    best_connection_cost: usize,
    best_macro_length: usize,
    best_prefix_f: usize,
    best_middle_f: usize,
    best_suffix_f: usize,
    best_rotation_sequence: String,
    built: bool,
    safe: bool,
    mismatch: bool,
    fallback: bool,
    completed: bool,
    v_eq_m: bool,
    a_le_t: bool,
    expanded_le_t: bool,
    min_slack: isize,
    total_time_us: u64,
}


#[derive(Clone, Debug)]
struct Rot3MacroCandidate {
    candidate_index: usize,
    name: String,
    ops: Vec<char>,
    rotation_pattern: String,
    total_len: usize,
    f_total: usize,
    prefix_f: usize,
    middle_f1: usize,
    middle_f2: usize,
    suffix_f: usize,
}

#[derive(Clone, Debug)]
struct Rot3MacroState {
    runs: [usize; 4],
    rotations: [char; 3],
}

#[derive(Clone, Debug)]
struct Rot3SaArchiveEntry {
    record: Rot3MacroEvalRecord,
    best_gain_vs_balanced45_best: isize,
    best_rank_against_existing: isize,
    best_beats_existing_best: bool,
    best_enters_top5: bool,
    best_enters_top6: bool,
}

#[derive(Clone, Debug)]
struct Rot3MacroEvalRecord {
    candidate: Rot3MacroCandidate,
    safe: bool,
    score: usize,
    completed: bool,
    a: usize,
    expanded: usize,
    slack: isize,
}

#[derive(Clone, Debug)]
struct Rot3ExistingEvalRecord {
    macro_index: usize,
    name: &'static str,
    safe: bool,
    score: usize,
}

#[derive(Clone, Debug, Default)]
struct Rot3MacroAnalysisStats {
    enabled: bool,
    candidate_count_raw: usize,
    candidate_count_unique: usize,
    candidate_count_after_filter: usize,
    duplicate_count: usize,
    existing_overlap_count: usize,
    best_macro: String,
    best_score: usize,
    best_rank_against_existing: isize,
    top1_macro: String,
    top2_macro: String,
    top3_macro: String,
    top4_macro: String,
    top5_macro: String,
    top6_macro: String,
    best_beats_existing_best: bool,
    best_enters_top6: bool,
    top6_count: usize,
    existing_top6_overlap: usize,
    balanced45_best_score: usize,
    best_gain_vs_balanced45_best: isize,
    top6_min_rank: isize,
    best_rotation_pattern: String,
    best_total_len: usize,
    best_f_total: usize,
    best_prefix_f: usize,
    best_suffix_f: usize,
    best_middle_f1: usize,
    best_middle_f2: usize,
    total_us: u64,
    enum_us: u64,
    eval_us: u64,
    dijkstra_run_add: usize,
    cache_hit_add: usize,
    cache_miss_add: usize,
}

#[derive(Clone, Debug, Default)]
struct Rot3MacroSaAnalysisStats {
    enabled: bool,
    eval_limit: usize,
    restart_count: usize,
    iter_per_restart: usize,
    archive_limit: usize,
    candidate_evaluated: usize,
    archive_size: usize,
    best_macro: String,
    best_score: usize,
    balanced45_best_score: usize,
    best_gain_vs_balanced45_best: isize,
    best_rank_against_existing: isize,
    best_beats_existing_best: bool,
    best_enters_top6: bool,
    top6_count: usize,
    top1_macro: String,
    top2_macro: String,
    top3_macro: String,
    top4_macro: String,
    top5_macro: String,
    top6_macro: String,
    best_rotation_pattern: String,
    best_total_len: usize,
    best_f_total: usize,
    best_prefix_f: usize,
    best_middle_f1: usize,
    best_middle_f2: usize,
    best_suffix_f: usize,
    total_us: u64,
    eval_us: u64,
    dijkstra_run_add: usize,
    cache_hit_add: usize,
    cache_miss_add: usize,
    wall: WallFeatureStats,
    top_macros: String,
    top_scores: String,
    top_ranks: String,
    top_gains_vs_balanced45_best: String,
    top_rotation_patterns: String,
    top_total_lens: String,
    top_f_totals: String,
    top_prefix_fs: String,
    top_middle_f1s: String,
    top_middle_f2s: String,
    top_suffix_fs: String,
    balanced45_best_macro: String,
    balanced45_top_macros: String,
    balanced45_top_scores: String,
    best_enters_top5: bool,
    top5_count: usize,
    top10_count: usize,
    current_macro_c_topk: usize,
    best_margin_to_existing_best: isize,
    best_margin_to_existing_5th: isize,
    best_margin_to_existing_6th: isize,
    accept_count: usize,
    improve_count: usize,
    best_update_count: usize,
}

#[derive(Clone, Debug, Default)]
struct Rot3FixedCAnalysisStats {
    enabled: bool,
    fixed_candidate_count: usize,
    existing_overlap_count: usize,
    total_candidate_count: usize,
    b_topk: usize,
    baseline_score: usize,
    expanded_score: usize,
    union_score: usize,
    gain: isize,
    expanded_diff: isize,
    selected: bool,
    expanded_selected: bool,
    btop6_rot3_count: usize,
    btop6_existing_count: usize,
    btop6_rot3_best_rank: isize,
    btop6_best_is_rot3: bool,
    btop6_best_macro: String,
    btop6_macros: String,
    c_candidate_count: usize,
    c_best_is_rot3: bool,
    c_best_macro: String,
    c_best_b_rank: isize,
    c_score_before_true_dp: usize,
    true_dp_score: usize,
    true_dp_gain: isize,
    true_dp_selected: bool,
    mismatch: usize,
    fallback: usize,
    parent_failure: usize,
    unreachable: usize,
    completed_failure: usize,
    safe_failure: usize,
    total_us: u64,
    b_eval_us: u64,
    c_build_us: u64,
    c_search_us: u64,
    true_dp_us: u64,
    dijkstra_run_add: usize,
    cache_hit_add: usize,
    cache_miss_add: usize,
    transition_build_add: usize,
    transition_reuse_add: usize,
}



#[derive(Clone, Debug, Default)]
struct Rot3SpeedVariantStats {
    score: usize,
    diff_vs_current: isize,
    gain_vs_current: isize,
    selected: bool,
    mismatch: usize,
    fallback: usize,
    parent_failure: usize,
    unreachable: usize,
    completed_failure: usize,
    safe_failure: usize,
    total_us: u64,
    b_eval_us: u64,
    c_build_us: u64,
    c_search_us: u64,
    true_dp_us: u64,
    dijkstra_run_add: usize,
    cache_hit_add: usize,
    cache_miss_add: usize,
    transition_build_add: usize,
    transition_reuse_add: usize,
}

#[derive(Clone, Debug, Default)]
struct Rot3SpeedAnalysisStats {
    enabled: bool,
    variant_count: usize,
    baseline_score: usize,
    baseline_time_us: u64,
    iter20000: Rot3SpeedVariantStats,
    cond_iter: Rot3SpeedVariantStats,
    iter15000: Rot3SpeedVariantStats,
    top5: Rot3SpeedVariantStats,
}

#[derive(Clone, Debug, Default)]
struct Rot3Compress45SeriesStats {
    score: usize,
    gain: isize,
    selected: bool,
    btop6_rot3_count: usize,
    btop6_best_is_rot3: bool,
    c_best_is_rot3: bool,
    c_best_macro: String,
    c_best_b_rank: isize,
    true_dp_gain: isize,
    true_dp_selected: bool,
    mismatch: usize,
    fallback: usize,
    parent_failure: usize,
    unreachable: usize,
    completed_failure: usize,
    safe_failure: usize,
    total_us: u64,
    b_eval_us: u64,
    c_build_us: u64,
    c_search_us: u64,
    true_dp_us: u64,
}

#[derive(Clone, Debug, Default)]
struct Rot3Compress45AnalysisStats {
    enabled: bool,
    population_count: usize,
    rot3_count: usize,
    existing_overlap_count: usize,
    frequency_count: usize,
    gain_count: usize,
    balanced_count: usize,
    small_rot3_count: usize,
    medium_rot3_count: usize,
    large_rot3_count: usize,
    small_existing_count: usize,
    medium_existing_count: usize,
    large_existing_count: usize,
    baseline_score: usize,
    expanded75_score: usize,
    frequency_score: usize,
    gain_score: usize,
    balanced_score: usize,
    union_score: usize,
    expanded75_gain: isize,
    frequency_gain: isize,
    gain_gain: isize,
    balanced_gain: isize,
    union_gain: isize,
    best_series: String,
    frequency_selected: bool,
    gain_selected: bool,
    balanced_selected: bool,
    frequency: Rot3Compress45SeriesStats,
    gain_series: Rot3Compress45SeriesStats,
    balanced: Rot3Compress45SeriesStats,
    mismatch: usize,
    fallback: usize,
    parent_failure: usize,
    unreachable: usize,
    completed_failure: usize,
    safe_failure: usize,
    total_us: u64,
    expanded75_us: u64,
    frequency_us: u64,
    gain_us: u64,
    balanced_us: u64,
    dijkstra_run_add: usize,
    cache_hit_add: usize,
    cache_miss_add: usize,
    transition_build_add: usize,
    transition_reuse_add: usize,
}


#[derive(Clone, Debug, Default)]
struct WallFeatureStats {
    horizontal_wall_count: usize,
    vertical_wall_count: usize,
    wall_count: usize,
    possible_wall_count: usize,
    wall_density_x10000: usize,
    degree0_cell_count: usize,
    degree1_cell_count: usize,
    degree2_cell_count: usize,
    degree3_cell_count: usize,
    degree4_cell_count: usize,
    open_edge_count: usize,
    dead_end_count: usize,
    corridor_cell_count: usize,
    straight_corridor_cell_count: usize,
    corner_cell_count: usize,
}

#[derive(Clone, Debug, Default)]
struct Rot2FixedExpansionStats {
    enabled: bool,
    version: String,
    added_count: usize,
    total_candidate_count: usize,
    duplicate_count: usize,
    candidates: String,
    candidate_lengths: String,
    candidate_rotation_sequences: String,
    b_top6_macros: String,
    b_top6_rot2_count: usize,
    b_top6_added_count: usize,
    b_best_score: usize,
    baseline_score: usize,
    expanded_score: usize,
    expanded_gain_vs_baseline: isize,
    expanded_best_macro: String,
    expanded_best_b_rank: isize,
    expanded_best_from_added: bool,
    true_dp_selected: bool,
    union_score: usize,
    union_gain_vs_baseline: isize,
    union_gain_vs_expanded: isize,
    union_best_source: String,
    union_best_macro: String,
    union_invariant_ok: bool,
    added_b_top6_count: usize,
    added_c_best_macro: String,
    added_final_best: bool,
    current45_final_best: bool,
    b_eval_time_us: u64,
    dijkstra_time_us: u64,
    transition_time_us: u64,
    c_build_time_us: u64,
    c_search_time_us: u64,
    true_dp_time_us: u64,
    total_time_us: u64,
    built: bool,
    safe: bool,
    mismatch: bool,
    fallback: bool,
    completed: bool,
    v_eq_m: bool,
    a_le_t: bool,
    expanded_le_t: bool,
    min_slack: isize,
    wall: WallFeatureStats,
}

#[derive(Clone, Debug, Default)]
struct Rot2ReselectStats {
    enabled: bool,
    version: String,
    n_band: String,
    baseline_score: usize,
    baseline_best_macro: String,
    frequency: TaskLocalSeriesResult,
    gain: TaskLocalSeriesResult,
    balanced: TaskLocalSeriesResult,
    expanded65: TaskLocalSeriesResult,
    frequency_candidate_count: usize,
    frequency_rotation0_count: usize,
    frequency_rotation1_count: usize,
    frequency_rotation2_count: usize,
    frequency_current45_retained_count: usize,
    frequency_added20_retained_count: usize,
    gain_candidate_count: usize,
    gain_rotation0_count: usize,
    gain_rotation1_count: usize,
    gain_rotation2_count: usize,
    gain_current45_retained_count: usize,
    gain_added20_retained_count: usize,
    balanced_candidate_count: usize,
    balanced_rotation0_count: usize,
    balanced_rotation1_count: usize,
    balanced_rotation2_count: usize,
    balanced_current45_retained_count: usize,
    balanced_added20_retained_count: usize,
    frequency_candidates: String,
    gain_candidates: String,
    balanced_candidates: String,
    baseline_frequency_union_score: usize,
    baseline_gain_union_score: usize,
    baseline_balanced_union_score: usize,
    three_set_union_score: usize,
    all_union_score: usize,
    all_union_gain: isize,
    all_union_best_source: String,
    invariant_ok: bool,
    total_time_us: u64,
}

#[derive(Clone, Debug, Default)]
struct TrueDpBestInsertionStats {
    enabled: bool,
    built: bool,
    safe: bool,
    selected: bool,
    baseline_score: usize,
    score: usize,
    gain: isize,
    initial_true_dp_score: usize,
    final_true_dp_score: usize,
    passes: usize,
    trials: usize,
    accepted: usize,
    gain_sum: usize,
    max_single_gain: usize,
    first_pass_gain: usize,
    last_pass_gain: usize,
    last_from: isize,
    last_to: isize,
    predicted_output: usize,
    actual_output: usize,
    predicted_expanded: usize,
    actual_expanded: usize,
    mismatch: bool,
    fallback: bool,
    parent_failure: bool,
    unreachable: bool,
    transition_time_us: u64,
    search_time_us: u64,
    dp_eval_time_us: u64,
    reconstruct_time_us: u64,
    validate_time_us: u64,
    total_time_us: u64,
    min_slack: isize,
}

#[derive(Clone, Debug, Default)]
struct BandMacroAnalysisStats {
    enabled: bool,
    version: String,
    n_band: String,
    compact_count: usize,
    medium_count: usize,
    full_count: usize,
    insurance_count: usize,
    recommended_count: usize,
    baseline: BandMacroSeriesResult,
    compact: BandMacroSeriesResult,
    medium: BandMacroSeriesResult,
    full: BandMacroSeriesResult,
    insured: BandMacroSeriesResult,
    best_series: String,
    best_macro: String,
    best_b_rank: isize,
    best_outside_fixed45: bool,
    experiment_total_time_us: u64,
}

struct Solver {
    rng: StdRng,
    start: Instant,
    input: Input,
    pos: usize,
    dir: usize,
    answer: Vec<char>,
    local_search_stats: LocalSearchStats,
    simulated_annealing_stats: SimulatedAnnealingStats,
    macro_analysis: MacroAnalysis,
    macro_application_stats: MacroApplicationStats,
    macro2_analysis: Macro2Analysis,
    macro2_safe_analysis: Macro2SafeAnalysis,
    macro2_switch_analysis: Macro2SwitchAnalysis,
    r_only_analysis: ROnlyAnalysis,
    route_bias_analysis: RouteBiasAnalysis,
    route_bias_selection_stats: RouteBiasSelectionStats,
    fixed_macro_analysis: FixedMacroAnalysis,
    fixed_macro_candidate_analysis_records: Vec<FixedMacroCandidateAnalysisRecord>,
    structured_macro_analysis_order: Option<Vec<usize>>,
    true_order_dp_analysis_base_order: Option<Vec<usize>>,
    true_order_dp_analysis_search_orders: Vec<TrueOrderDpAnalysisOrder>,
    true_order_dp_candidate_stats: TrueOrderDpCandidateStats,
    true_dp_top6_analysis_stats: TrueDpTop6AnalysisStats,
    rot3_macro_analysis_stats: Rot3MacroAnalysisStats,
    rot3_macro_sa_analysis_stats: Rot3MacroSaAnalysisStats,
    rot3_fixed_c_analysis_stats: Rot3FixedCAnalysisStats,
    rot3_compress45_analysis_stats: Rot3Compress45AnalysisStats,
    rot3_speed_analysis_stats: Rot3SpeedAnalysisStats,
    true_dp_best_insertion_source: Option<MacroGreedySearchResult>,
    dynamic_macro_analysis_order: Option<Vec<usize>>,
    dynamic_macro_search_stats: DynamicMacroSearchStats,
    fixed_macro_selection_stats: FixedMacroSelectionStats,
    fixed_order_search_stats: FixedOrderSearchStats,
    macro_greedy_stats: MacroGreedyStats,
    macro_greedy_search_stats: MacroGreedySearchStats,
    macro_reselect_stats: MacroReselectStats,
    macro_btop6_stats: MacroBTop6Stats,
    macro_union_stats: MacroUnionStats,
    fixed_macro_path_cache: RefCell<HashMap<u64, HashMap<usize, FixedMacroDijkstraResult>>>,
    fixed_macro_cache_stats: RefCell<FixedMacroCacheStats>,
    fixed_macro_order_dp_stats: RefCell<FixedMacroOrderDpStats>,
    fixed_macro_transition_matrices: RefCell<HashMap<u64, Rc<FixedMacroTransitionMatrix>>>,
    fixed_macro_transition_matrix_stats: RefCell<FixedMacroTransitionMatrixStats>,
    fixed_macro_swap_delta_stats: RefCell<FixedMacroSwapDeltaStats>,
    fixed_macro_insert_delta_stats: RefCell<FixedMacroInsertDeltaStats>,
    fixed_macro_segment_relocate_stats: RefCell<FixedMacroSegmentRelocateStats>,
    fixed_macro_swap_delta_eval_serial: Cell<usize>,
    fixed_macro_insert_delta_eval_serial: Cell<usize>,
    fixed_macro_segment_relocate_eval_serial: Cell<usize>,
    stage_timing_stats: RefCell<StageTimingStats>,
    multi_macro_analysis: MultiMacroAnalysis,
}

fn best_b_rank_for_macro(
    source: Option<&MacroGreedySearchResult>,
    b_top6: &[&'static str],
) -> isize {
    source
        .and_then(|result| b_top6.iter().position(|&name| name == result.macro_name))
        .map(|rank| rank as isize + 1)
        .unwrap_or(-1)
}

impl Solver {
    fn new(seed: u64, start: Instant, input: Input) -> Self {
        let rng = StdRng::seed_from_u64(seed);

        Self {
            rng,
            start,
            input,
            pos: 0,
            dir: RIGHT,
            answer: Vec::new(),
            local_search_stats: LocalSearchStats::default(),
            simulated_annealing_stats: SimulatedAnnealingStats::default(),
            macro_analysis: MacroAnalysis {
                best_start: -1,
                ..MacroAnalysis::default()
            },
            macro_application_stats: MacroApplicationStats::default(),
            macro2_analysis: Macro2Analysis::default(),
            macro2_safe_analysis: Macro2SafeAnalysis::default(),
            macro2_switch_analysis: Macro2SwitchAnalysis {
                best_cut: -1,
                ..Macro2SwitchAnalysis::default()
            },
            r_only_analysis: ROnlyAnalysis::default(),
            route_bias_analysis: RouteBiasAnalysis::default(),
            route_bias_selection_stats: RouteBiasSelectionStats::default(),
            fixed_macro_analysis: FixedMacroAnalysis::default(),
            fixed_macro_candidate_analysis_records: Vec::new(),
            structured_macro_analysis_order: None,
            true_order_dp_analysis_base_order: None,
            true_order_dp_analysis_search_orders: Vec::new(),
            true_order_dp_candidate_stats: TrueOrderDpCandidateStats::default(),
            true_dp_top6_analysis_stats: TrueDpTop6AnalysisStats::default(),
            rot3_macro_analysis_stats: Rot3MacroAnalysisStats::default(),
            rot3_macro_sa_analysis_stats: Rot3MacroSaAnalysisStats::default(),
            rot3_fixed_c_analysis_stats: Rot3FixedCAnalysisStats::default(),
            rot3_compress45_analysis_stats: Rot3Compress45AnalysisStats::default(),
            rot3_speed_analysis_stats: Rot3SpeedAnalysisStats::default(),
            true_dp_best_insertion_source: None,
            dynamic_macro_analysis_order: None,
            dynamic_macro_search_stats: DynamicMacroSearchStats::default(),
            fixed_macro_selection_stats: FixedMacroSelectionStats::default(),
            fixed_order_search_stats: FixedOrderSearchStats::default(),
            macro_greedy_stats: MacroGreedyStats::default(),
            macro_greedy_search_stats: MacroGreedySearchStats::default(),
            macro_reselect_stats: MacroReselectStats::default(),
            macro_btop6_stats: MacroBTop6Stats::default(),
            macro_union_stats: MacroUnionStats::default(),
            fixed_macro_path_cache: RefCell::new(HashMap::new()),
            fixed_macro_cache_stats: RefCell::new(FixedMacroCacheStats::default()),
            fixed_macro_order_dp_stats: RefCell::new(FixedMacroOrderDpStats::default()),
            fixed_macro_transition_matrices: RefCell::new(HashMap::new()),
            fixed_macro_transition_matrix_stats: RefCell::new(FixedMacroTransitionMatrixStats::default()),
            fixed_macro_swap_delta_stats: RefCell::new(FixedMacroSwapDeltaStats::default()),
            fixed_macro_insert_delta_stats: RefCell::new(FixedMacroInsertDeltaStats::default()),
            fixed_macro_segment_relocate_stats: RefCell::new(FixedMacroSegmentRelocateStats::default()),
            fixed_macro_swap_delta_eval_serial: Cell::new(0),
            fixed_macro_insert_delta_eval_serial: Cell::new(0),
            fixed_macro_segment_relocate_eval_serial: Cell::new(0),
            stage_timing_stats: RefCell::new(StageTimingStats::default()),
            multi_macro_analysis: MultiMacroAnalysis::default(),
        }
    }

    fn solve(&mut self) {
        let solve_start = Instant::now();

        let stage_start = Instant::now();
        let graph = self.build_graph();
        let parents = self.build_all_parents(&graph);
        let distances = self.build_all_distances(&graph);
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().precompute_us +=
                stage_start.elapsed().as_micros() as u64;
        }

        let stage_start = Instant::now();
        let mut order = self.build_greedy_order(&parents);
        let initial_cost = self.order_cost(&order, &parents);
        self.local_search_stats = LocalSearchStats {
            initial_score: initial_cost,
            final_score: initial_cost,
            ..LocalSearchStats::default()
        };

        if ENABLE_LOCAL_SEARCH {
            let (improved_order, stats) = self.improve_order(order, &parents, initial_cost);
            order = improved_order;
            self.local_search_stats = stats;
        }

        let sa_initial_cost = self.order_cost(&order, &parents);
        self.simulated_annealing_stats = SimulatedAnnealingStats {
            initial_score: sa_initial_cost,
            final_score: sa_initial_cost,
            ..SimulatedAnnealingStats::default()
        };

        if ENABLE_SIMULATED_ANNEALING {
            let (annealed_order, stats) = self.anneal_order(order, &parents, sa_initial_cost);
            order = annealed_order;
            self.simulated_annealing_stats = stats;
        }
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().a_order_search_us +=
                stage_start.elapsed().as_micros() as u64;
        }

        let stage_start = Instant::now();
        self.answer = self.build_answer_from_order(&order, &parents);
        let basic_answer = self.answer.clone();
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().a_normal_candidate_us +=
                stage_start.elapsed().as_micros() as u64;
        }

        let stage_start = Instant::now();
        let route_bias_answer = self.build_answer_from_order_route_bias(&order, &distances, &graph);
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().a_route_bias_us +=
                stage_start.elapsed().as_micros() as u64;
        }

        if ENABLE_EXTRA_ANALYSIS {
            self.analyze_multi_macro_candidates(&basic_answer);
        }
        let stage_start = Instant::now();
        self.apply_best_macro_if_safe();
        if ENABLE_EXTRA_ANALYSIS {
            self.analyze_macro2_candidates();
            self.analyze_macro2_safe_candidates();
            self.analyze_macro2_switch_candidates();
            self.analyze_r_only_candidates(&basic_answer);
        }
        let current_candidate = self.answer.clone();
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().a_normal_candidate_us +=
                stage_start.elapsed().as_micros() as u64;
        }

        let stage_start = Instant::now();
        let route_bias_candidate = self.analyze_route_bias_candidates(&route_bias_answer);
        self.select_best_candidate(current_candidate, route_bias_candidate);
        let baseline_candidate = self.answer.clone();
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().a_route_bias_us +=
                stage_start.elapsed().as_micros() as u64;
        }

        let stage_start = Instant::now();
        let fixed_macro_candidate = self.analyze_fixed_macro_candidates(&order, &graph);
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().b_fixed_macro_45_us +=
                stage_start.elapsed().as_micros() as u64;
        }

        let stage_start = Instant::now();
        let fixed_order_candidate = self.analyze_fixed_order_search(&order, &graph);
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().b_fixed_order_search_us +=
                stage_start.elapsed().as_micros() as u64;
        }

        let b_top6: Vec<&'static str> = self
            .fixed_macro_analysis
            .ranked_names
            .iter()
            .copied()
            .take(MACRO_UNION_TOP_K)
            .collect();

        let transition_before_c = self.stage_timing_stats.borrow().transition_matrix_build_us;
        let stage_start = Instant::now();
        let (macro_greedy_candidate, macro_greedy_seeds) =
            self.analyze_macro_greedy_candidates(
                &order,
                &graph,
                &b_top6,
                MACRO_BTOP6_VERSION,
            );
        if ENABLE_STAGE_TIMING_LOG {
            let elapsed = stage_start.elapsed().as_micros() as u64;
            let mut timing = self.stage_timing_stats.borrow_mut();
            timing.c_macro_greedy_build_us += elapsed;
            timing.c_btop6_build_us += elapsed;
        }

        let stage_start = Instant::now();
        let (macro_greedy_search_result, macro_greedy_search_results) =
            self.analyze_macro_greedy_search(&macro_greedy_seeds, &graph);
        if ENABLE_STAGE_TIMING_LOG {
            let elapsed = stage_start.elapsed().as_micros() as u64;
            let mut timing = self.stage_timing_stats.borrow_mut();
            timing.c_macro_greedy_search_us += elapsed;
            timing.c_btop6_search_us += elapsed;
            timing.c_transition_matrix_us +=
                timing.transition_matrix_build_us.saturating_sub(transition_before_c);
        }

        let stage_start = Instant::now();
        let macro_reselect_candidate = self.analyze_macro_reselect(
            macro_greedy_search_result.as_ref(),
            &graph,
        );
        if ENABLE_STAGE_TIMING_LOG {
            let elapsed = if ENABLE_MACRO_RESELECT {
                stage_start.elapsed().as_micros() as u64
            } else {
                0
            };
            let mut timing = self.stage_timing_stats.borrow_mut();
            timing.c_macro_reselect_us += elapsed;
            timing.c_btop6_reselect_us += elapsed;
            timing.c_btop6_total_us = timing.c_btop6_build_us
                + timing.c_btop6_search_us
                + timing.c_btop6_reselect_us;
        }
        let macro_greedy_search_candidate = macro_greedy_search_result
            .as_ref()
            .map(|result| result.candidate.clone());

        let search_eval = macro_greedy_search_candidate
            .as_ref()
            .map(|candidate| self.evaluate_candidate(candidate));
        let true_order_dp_candidate = if ENABLE_TRUE_ORDER_DP_CANDIDATE {
            self.build_true_order_dp_candidate(
                macro_greedy_search_result.as_ref(),
                &graph,
                search_eval,
            )
        } else {
            self.true_order_dp_candidate_stats = TrueOrderDpCandidateStats::default();
            None
        };
        let baseline_true_score = match (search_eval, true_order_dp_candidate.as_ref()) {
            (Some(search), Some(_)) => search.score.min(self.true_order_dp_candidate_stats.score),
            (Some(search), None) => search.score,
            (None, Some(_)) => self.true_order_dp_candidate_stats.score,
            (None, None) => self.input.t * self.input.m,
        };
        let true_dp_top6_candidate = self.analyze_true_dp_top6(
            &macro_greedy_search_results,
            &b_top6,
            best_b_rank_for_macro(macro_greedy_search_result.as_ref(), &b_top6),
            baseline_true_score,
            true_order_dp_candidate.as_ref(),
            &graph,
        );

        let reselect_eval = macro_reselect_candidate
            .as_ref()
            .map(|candidate| self.evaluate_candidate(candidate));
        let final_btop6_eval = match (search_eval, reselect_eval) {
            (Some(search), Some(reselect)) if reselect.safe && reselect.score < search.score => reselect,
            (Some(search), _) => search,
            (None, Some(reselect)) => reselect,
            (None, None) => CandidateEvaluation {
                score: self.input.t * self.input.m,
                a: 0,
                expanded: 0,
                completed: false,
                slack: self.input.t as isize,
                safe: false,
            },
        };
        let best_macro = macro_greedy_search_result
            .as_ref()
            .map(|result| result.macro_name)
            .unwrap_or("");
        let best_b_rank = b_top6
            .iter()
            .position(|&name| name == best_macro)
            .map(|rank| rank as isize + 1)
            .unwrap_or(-1);
        self.macro_btop6_stats = MacroBTop6Stats {
            enabled: ENABLE_MACRO_BTOP6,
            version: MACRO_BTOP6_VERSION.to_string(),
            candidate_count: b_top6.len(),
            macros: b_top6.join("|"),
            best_macro: best_macro.to_string(),
            best_b_rank,
            best_score: search_eval.map_or(self.input.t * self.input.m, |eval| eval.score),
            score: final_btop6_eval.score,
            completed: final_btop6_eval.completed,
            a: final_btop6_eval.a,
            expanded: final_btop6_eval.expanded,
            slack: final_btop6_eval.slack,
            reselect_initial_macro: self.macro_reselect_stats.initial_macro.clone(),
            reselect_best_macro: self.macro_reselect_stats.best_macro.clone(),
            reselect_gain: self.macro_reselect_stats.gain,
            ..MacroBTop6Stats::default()
        };

        // The previous union experiment is disabled. Keep its JSON columns for compatibility.
        self.macro_union_stats = MacroUnionStats {
            enabled: false,
            version: MACRO_UNION_VERSION.to_string(),
            b_top6_count: b_top6.len(),
            fixed6_count: MACRO_GREEDY_CANDIDATE_NAMES.len(),
            b_top6_macros: b_top6.join("|"),
            search_macros: b_top6.join("|"),
            ..MacroUnionStats::default()
        };
        let macro_union_candidate: Option<Vec<char>> = None;

        let stage_start = Instant::now();
        self.select_best_fixed_macro_candidate(
            baseline_candidate,
            fixed_macro_candidate,
            fixed_order_candidate,
            macro_greedy_candidate,
            macro_greedy_search_candidate,
            true_order_dp_candidate,
            true_dp_top6_candidate,
            macro_reselect_candidate,
            macro_union_candidate,
        );
        if ENABLE_STAGE_TIMING_LOG {
            let mut timing = self.stage_timing_stats.borrow_mut();
            timing.final_select_us += stage_start.elapsed().as_micros() as u64;
        }

        self.analyze_rot3_macro_candidates(&order, &graph);
        self.analyze_rot3_macro_sa_candidates(&order, &graph);
        let rot3_fixed_baseline_score = self.evaluate_candidate(&self.answer).score;
        self.analyze_rot3_fixed_c_candidates(&order, &graph, rot3_fixed_baseline_score);
        self.analyze_rot3_compress45_candidates(&order, &graph, rot3_fixed_baseline_score);
        self.analyze_rot3_speed_variants(
            &order,
            &graph,
            rot3_fixed_baseline_score,
            solve_start.elapsed().as_micros() as u64,
        );

        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().total_us = solve_start.elapsed().as_micros() as u64;
        }
    }

    fn build_greedy_order(&self, parents: &[Vec<Option<usize>>]) -> Vec<usize> {
        let mut order = Vec::with_capacity(self.input.m);
        let mut done = vec![false; self.input.m];
        let mut pos = 0usize;
        let mut dir = RIGHT;

        for _ in 0..self.input.m {
            let mut best: Option<(usize, usize)> = None;
            for k in 0..self.input.m {
                if done[k] {
                    continue;
                }
                let task = self.input.tasks[k];
                let (pickup_cost, pickup_dir) =
                    self.estimated_move_cost(pos, dir, task.ball, parents);
                let (delivery_cost, _) =
                    self.estimated_move_cost(task.ball, pickup_dir, task.basket, parents);
                let cost = pickup_cost + delivery_cost;
                if best.map_or(true, |(best_cost, best_k)| (cost, k) < (best_cost, best_k)) {
                    best = Some((cost, k));
                }
            }

            let k = best.expect("there must be an unfinished task").1;
            done[k] = true;
            order.push(k);

            let task = self.input.tasks[k];
            let (_, pickup_dir) = self.estimated_move_cost(pos, dir, task.ball, parents);
            let (_, delivery_dir) =
                self.estimated_move_cost(task.ball, pickup_dir, task.basket, parents);
            pos = task.basket;
            dir = delivery_dir;
        }

        order
    }

    fn improve_order(
        &self,
        mut order: Vec<usize>,
        parents: &[Vec<Option<usize>>],
        initial_cost: usize,
    ) -> (Vec<usize>, LocalSearchStats) {
        let mut current_cost = initial_cost;
        let mut stats = LocalSearchStats {
            initial_score: initial_cost,
            final_score: initial_cost,
            ..LocalSearchStats::default()
        };

        for _ in 0..LOCAL_SEARCH_MAX_PASSES {
            stats.passes_used += 1;
            let mut improved = false;

            'swap_search: for i in 0..order.len() {
                for j in (i + 1)..order.len() {
                    let mut candidate = order.clone();
                    candidate.swap(i, j);
                    let candidate_cost = self.order_cost(&candidate, parents);
                    if candidate_cost < current_cost {
                        order = candidate;
                        current_cost = candidate_cost;
                        stats.final_score = current_cost;
                        stats.improve_count += 1;
                        stats.swap_count += 1;
                        improved = true;
                        break 'swap_search;
                    }
                }
            }

            if improved {
                continue;
            }

            'insert_search: for i in 0..order.len() {
                for j in 0..order.len() {
                    if i == j {
                        continue;
                    }
                    let mut candidate = order.clone();
                    let task = candidate.remove(i);
                    candidate.insert(j, task);
                    let candidate_cost = self.order_cost(&candidate, parents);
                    if candidate_cost < current_cost {
                        order = candidate;
                        current_cost = candidate_cost;
                        stats.final_score = current_cost;
                        stats.improve_count += 1;
                        stats.insert_count += 1;
                        improved = true;
                        break 'insert_search;
                    }
                }
            }

            if !improved {
                break;
            }
        }

        (order, stats)
    }

    fn anneal_order(
        &mut self,
        mut current_order: Vec<usize>,
        parents: &[Vec<Option<usize>>],
        initial_cost: usize,
    ) -> (Vec<usize>, SimulatedAnnealingStats) {
        let mut current_cost = initial_cost;
        let mut best_order = current_order.clone();
        let mut best_cost = initial_cost;
        let mut stats = SimulatedAnnealingStats {
            initial_score: initial_cost,
            final_score: initial_cost,
            iter_count: SA_ITERATIONS,
            ..SimulatedAnnealingStats::default()
        };

        if current_order.len() < 2 || SA_ITERATIONS == 0 {
            return (best_order, stats);
        }

        for iter in 0..SA_ITERATIONS {
            let temp = if SA_ITERATIONS <= 1 {
                SA_END_TEMP
            } else {
                let progress = iter as f64 / (SA_ITERATIONS - 1) as f64;
                SA_START_TEMP + (SA_END_TEMP - SA_START_TEMP) * progress
            };

            let mut candidate = current_order.clone();
            let mut i = self.rng.gen_range(0..candidate.len());
            let mut j = self.rng.gen_range(0..candidate.len());
            while i == j {
                j = self.rng.gen_range(0..candidate.len());
            }

            let is_swap = self.rng.gen_range(0..SA_SWAP_PROB_DEN) < SA_SWAP_PROB_NUM;
            if is_swap {
                stats.swap_trial_count += 1;
                if i > j {
                    std::mem::swap(&mut i, &mut j);
                }
                candidate.swap(i, j);
            } else {
                stats.insert_trial_count += 1;
                let task = candidate.remove(i);
                candidate.insert(j, task);
            }

            let candidate_cost = self.order_cost(&candidate, parents);
            let delta = candidate_cost as isize - current_cost as isize;
            let accept = if delta <= 0 {
                true
            } else {
                let probability = (-(delta as f64) / temp).exp();
                self.rng.gen_range(0.0..1.0) < probability
            };

            if accept {
                current_order = candidate;
                current_cost = candidate_cost;
                stats.accept_count += 1;
                if is_swap {
                    stats.swap_accept_count += 1;
                } else {
                    stats.insert_accept_count += 1;
                }
                if delta <= 0 {
                    stats.improve_count += 1;
                }

                if current_cost < best_cost {
                    best_order = current_order.clone();
                    best_cost = current_cost;
                    stats.final_score = best_cost;
                    stats.best_update_count += 1;
                    if is_swap {
                        stats.swap_best_update_count += 1;
                    } else {
                        stats.insert_best_update_count += 1;
                    }
                }
            }
        }

        (best_order, stats)
    }

    fn order_cost(&self, order: &[usize], parents: &[Vec<Option<usize>>]) -> usize {
        let mut pos = 0usize;
        let mut dir = RIGHT;
        let mut cost = 0usize;

        for &k in order {
            let task = self.input.tasks[k];
            let (pickup_cost, pickup_dir) = self.estimated_move_cost(pos, dir, task.ball, parents);
            let (delivery_cost, delivery_dir) =
                self.estimated_move_cost(task.ball, pickup_dir, task.basket, parents);
            cost += pickup_cost + delivery_cost + 2;
            pos = task.basket;
            dir = delivery_dir;
        }

        cost
    }

    fn build_answer_from_order(
        &self,
        order: &[usize],
        parents: &[Vec<Option<usize>>],
    ) -> Vec<char> {
        let mut answer = Vec::new();
        let mut pos = 0usize;
        let mut dir = RIGHT;

        for &k in order {
            let task = self.input.tasks[k];
            self.append_move_to(&mut answer, &mut pos, &mut dir, task.ball, parents);
            answer.push('S');
            self.append_move_to(&mut answer, &mut pos, &mut dir, task.basket, parents);
            answer.push('S');
        }

        answer
    }


    fn build_answer_from_order_route_bias(
        &self,
        order: &[usize],
        distances: &[Vec<usize>],
        graph: &[Vec<usize>],
    ) -> Vec<char> {
        let mut answer = Vec::new();
        let mut pos = 0usize;
        let mut dir = RIGHT;

        for &k in order {
            let task = self.input.tasks[k];
            self.append_move_to_route_bias(&mut answer, &mut pos, &mut dir, task.ball, distances, graph);
            answer.push('S');
            self.append_move_to_route_bias(
                &mut answer,
                &mut pos,
                &mut dir,
                task.basket,
                distances,
                graph,
            );
            answer.push('S');
        }

        answer
    }

    fn build_graph(&self) -> Vec<Vec<usize>> {
        let n = self.input.n;
        let v: Vec<Vec<u8>> = self.input.v.iter().map(|s| s.as_bytes().to_vec()).collect();
        let h: Vec<Vec<u8>> = self.input.h.iter().map(|s| s.as_bytes().to_vec()).collect();
        let mut graph = vec![Vec::new(); n * n];

        for i in 0..n {
            for j in 0..n {
                let id = i * n + j;
                if i > 0 && h[i - 1][j] == b'0' {
                    graph[id].push((i - 1) * n + j);
                }
                if j + 1 < n && v[i][j] == b'0' {
                    graph[id].push(i * n + (j + 1));
                }
                if i + 1 < n && h[i][j] == b'0' {
                    graph[id].push((i + 1) * n + j);
                }
                if j > 0 && v[i][j - 1] == b'0' {
                    graph[id].push(i * n + (j - 1));
                }
            }
        }

        graph
    }

    fn build_all_parents(&self, graph: &[Vec<usize>]) -> Vec<Vec<Option<usize>>> {
        let cell_count = self.input.n * self.input.n;
        let mut all_parents = vec![vec![None; cell_count]; cell_count];

        for src in 0..cell_count {
            let mut queue = VecDeque::new();
            all_parents[src][src] = Some(src);
            queue.push_back(src);

            while let Some(cur) = queue.pop_front() {
                for &next in &graph[cur] {
                    if all_parents[src][next].is_none() {
                        all_parents[src][next] = Some(cur);
                        queue.push_back(next);
                    }
                }
            }
        }

        all_parents
    }


    fn build_all_distances(&self, graph: &[Vec<usize>]) -> Vec<Vec<usize>> {
        let cell_count = self.input.n * self.input.n;
        let mut all_distances = vec![vec![usize::MAX; cell_count]; cell_count];

        for src in 0..cell_count {
            let mut queue = VecDeque::new();
            all_distances[src][src] = 0;
            queue.push_back(src);

            while let Some(cur) = queue.pop_front() {
                let next_dist = all_distances[src][cur] + 1;
                for &next in &graph[cur] {
                    if all_distances[src][next] == usize::MAX {
                        all_distances[src][next] = next_dist;
                        queue.push_back(next);
                    }
                }
            }
        }

        all_distances
    }

    fn estimated_move_cost(
        &self,
        src: usize,
        start_dir: usize,
        target: usize,
        parents: &[Vec<Option<usize>>],
    ) -> (usize, usize) {
        if src == target {
            return (0, start_dir);
        }

        let mut rev_path = Vec::new();
        let mut cur = target;
        while cur != src {
            rev_path.push(cur);
            cur = parents[src][cur].expect("all cells must be connected");
        }
        rev_path.reverse();

        let mut pos = src;
        let mut dir = start_dir;
        let mut cost = 0;

        for next in rev_path {
            let next_dir = self.direction_between(pos, next);
            let turn = (next_dir + 4 - dir) % 4;
            cost += match turn {
                0 => 0,
                1 => 1,
                2 => 2,
                3 => 1,
                _ => unreachable!(),
            };
            cost += 1;
            pos = next;
            dir = next_dir;
        }

        (cost, dir)
    }


    fn append_move_to(
        &self,
        answer: &mut Vec<char>,
        pos: &mut usize,
        dir: &mut usize,
        target: usize,
        parents: &[Vec<Option<usize>>],
    ) {
        if *pos == target {
            return;
        }

        let src = *pos;
        let mut rev_path = Vec::new();
        let mut cur = target;
        while cur != src {
            rev_path.push(cur);
            cur = parents[src][cur].expect("all cells must be connected");
        }
        rev_path.reverse();

        for next in rev_path {
            let next_dir = self.direction_between(*pos, next);
            Self::append_turn_to(answer, dir, next_dir);
            answer.push('F');
            *pos = next;
        }
    }


    fn append_move_to_route_bias(
        &self,
        answer: &mut Vec<char>,
        pos: &mut usize,
        dir: &mut usize,
        target: usize,
        distances: &[Vec<usize>],
        graph: &[Vec<usize>],
    ) {
        while *pos != target {
            let current_dist = distances[*pos][target];
            let mut best: Option<(usize, usize, usize)> = None;

            for &next in &graph[*pos] {
                if distances[next][target] + 1 != current_dist {
                    continue;
                }
                let next_dir = self.direction_between(*pos, next);
                let turn = (next_dir + 4 - *dir) % 4;
                let turn_rank = match turn {
                    0 => 0,
                    1 => 1,
                    2 => 2,
                    3 => 3,
                    _ => unreachable!(),
                };
                let key = (turn_rank, next_dir, next);
                if best.map_or(true, |best_key| key < best_key) {
                    best = Some(key);
                }
            }

            let (_, next_dir, next) = best.expect("target must be reachable by a shortest step");
            Self::append_turn_to(answer, dir, next_dir);
            answer.push('F');
            *pos = next;
        }
    }

    fn direction_between(&self, from: usize, to: usize) -> usize {
        let n = self.input.n;
        let fi = from / n;
        let fj = from % n;
        let ti = to / n;
        let tj = to % n;

        if ti + 1 == fi && tj == fj {
            UP
        } else if ti == fi && tj == fj + 1 {
            RIGHT
        } else if ti == fi + 1 && tj == fj {
            DOWN
        } else if ti == fi && tj + 1 == fj {
            LEFT
        } else {
            panic!("non-adjacent path step: {} -> {}", from, to);
        }
    }


    fn append_turn_to(answer: &mut Vec<char>, dir: &mut usize, target_dir: usize) {
        match (target_dir + 4 - *dir) % 4 {
            0 => {}
            1 => {
                answer.push('R');
                *dir = (*dir + 1) % 4;
            }
            2 => {
                answer.push('R');
                answer.push('R');
                *dir = (*dir + 2) % 4;
            }
            3 => {
                answer.push('L');
                *dir = (*dir + 3) % 4;
            }
            _ => unreachable!(),
        }
    }

    fn ans(&self) {
        let mut out = String::new();
        for &op in &self.answer {
            out.push(op);
            out.push('\n');
        }
        print!("{}", out);
    }

    fn simulate_ops(&self, ops: &[char]) -> SimulationResult {
        let n = self.input.n;
        let mut pos = 0usize;
        let mut dir = RIGHT;
        let mut holding: Option<usize> = None;
        let mut ball_on_cell = vec![None; n * n];
        let mut expanded = 0usize;
        let mut recording = false;
        let mut current_macro: Vec<char> = Vec::new();
        let mut registered_macro: Vec<char> = Vec::new();

        for k in 0..self.input.m {
            ball_on_cell[self.input.tasks[k].ball] = Some(k);
        }

        let mut terminated = false;
        for &op in ops {
            if terminated {
                break;
            }

            match op {
                'M' => {
                    if recording {
                        registered_macro = current_macro.clone();
                        current_macro.clear();
                        recording = false;
                    } else {
                        current_macro.clear();
                        recording = true;
                    }
                }
                'P' => {
                    for &macro_op in &registered_macro {
                        if expanded >= self.input.t {
                            terminated = true;
                            break;
                        }
                        Self::apply_basic_op(
                            macro_op,
                            &mut pos,
                            &mut dir,
                            &mut holding,
                            &mut ball_on_cell,
                            self,
                        );
                        expanded += 1;
                        if recording {
                            current_macro.push(macro_op);
                        }
                    }
                }
                'F' | 'R' | 'L' | 'S' => {
                    if expanded >= self.input.t {
                        terminated = true;
                        break;
                    }
                    Self::apply_basic_op(
                        op,
                        &mut pos,
                        &mut dir,
                        &mut holding,
                        &mut ball_on_cell,
                        self,
                    );
                    expanded += 1;
                    if recording {
                        current_macro.push(op);
                    }
                }
                _ => {}
            }
        }

        let mut completed_count = 0;
        for k in 0..self.input.m {
            if ball_on_cell[self.input.tasks[k].basket] == Some(k) {
                completed_count += 1;
            }
        }

        SimulationResult {
            completed_count,
            expanded,
        }
    }

    fn apply_basic_op(
        op: char,
        pos: &mut usize,
        dir: &mut usize,
        holding: &mut Option<usize>,
        ball_on_cell: &mut [Option<usize>],
        solver: &Self,
    ) {
        match op {
            'F' => {
                *pos = solver.next_pos_after_f(*pos, *dir);
            }
            'R' => {
                *dir = (*dir + 1) % 4;
            }
            'L' => {
                *dir = (*dir + 3) % 4;
            }
            'S' => {
                std::mem::swap(holding, &mut ball_on_cell[*pos]);
            }
            _ => {}
        }
    }

    fn next_pos_after_f(&self, pos: usize, dir: usize) -> usize {
        let n = self.input.n;
        let i = pos / n;
        let j = pos % n;

        match dir {
            UP => {
                if i > 0 && self.input.h[i - 1].as_bytes()[j] == b'0' {
                    (i - 1) * n + j
                } else {
                    pos
                }
            }
            RIGHT => {
                if j + 1 < n && self.input.v[i].as_bytes()[j] == b'0' {
                    i * n + (j + 1)
                } else {
                    pos
                }
            }
            DOWN => {
                if i + 1 < n && self.input.h[i].as_bytes()[j] == b'0' {
                    (i + 1) * n + j
                } else {
                    pos
                }
            }
            LEFT => {
                if j > 0 && self.input.v[i].as_bytes()[j - 1] == b'0' {
                    i * n + (j - 1)
                } else {
                    pos
                }
            }
            _ => unreachable!(),
        }
    }

    fn score_from_values(&self, completed: usize, output_len: usize) -> usize {
        if completed == self.input.m {
            output_len
        } else {
            self.input.t * (self.input.m - completed)
        }
    }

    fn analyze_macro_candidates(&self, ops: &[char]) -> MacroAnalysis {
        self.analyze_macro_candidates_filtered(ops, false)
    }

    fn analyze_macro_candidates_filtered(&self, ops: &[char], basic_only: bool) -> MacroAnalysis {
        let a = ops.len();
        let mut analysis = MacroAnalysis {
            best_start: -1,
            ..MacroAnalysis::default()
        };

        if a < MACRO_MIN_LEN {
            return analysis;
        }

        let max_len = MACRO_MAX_LEN.min(a);
        for len in MACRO_MIN_LEN..=max_len {
            let mut positions_by_pattern: HashMap<String, Vec<usize>> = HashMap::new();

            for start in 0..=a - len {
                if basic_only && ops[start..start + len].iter().any(|&op| op == 'M' || op == 'P') {
                    continue;
                }
                let pattern: String = ops[start..start + len].iter().collect();
                positions_by_pattern.entry(pattern).or_default().push(start);
            }

            analysis.candidate_count += positions_by_pattern.len();

            for positions in positions_by_pattern.values() {
                let mut occ = 0usize;
                let mut first_start: Option<usize> = None;
                let mut next_allowed_start = 0usize;

                for &start in positions {
                    if start >= next_allowed_start {
                        if first_start.is_none() {
                            first_start = Some(start);
                        }
                        occ += 1;
                        next_allowed_start = start + len;
                    }
                }

                if occ < 2 {
                    continue;
                }

                let x = occ - 1;
                let saving = x * (len - 1);
                if saving <= 2 {
                    continue;
                }
                let saving = saving - 2;
                analysis.profitable_count += 1;

                let start = first_start.expect("occ >= 1");
                let is_better = saving > analysis.best_saving
                    || (saving == analysis.best_saving
                        && (len > analysis.best_len
                            || (len == analysis.best_len
                                && (occ > analysis.best_occ
                                    || (occ == analysis.best_occ
                                        && (analysis.best_start < 0
                                            || (start as isize) < analysis.best_start))))));

                if is_better {
                    analysis.best_len = len;
                    analysis.best_occ = occ;
                    analysis.best_saving = saving;
                    analysis.best_start = start as isize;
                }
            }
        }

        analysis
    }

    fn make_macro_phase_candidate(
        positions: &[usize],
        pattern_len: usize,
        l: usize,
        r: usize,
        uses_split_interval: bool,
    ) -> Option<MacroPhaseCandidate> {
        if r <= l || r - l < 2 {
            return None;
        }
        let occ = r - l;
        let raw_saving = (occ - 1) * (pattern_len - 1);
        if raw_saving <= 2 {
            return None;
        }
        Some(MacroPhaseCandidate {
            start_pos: positions[l],
            end_pos: positions[r - 1] + pattern_len,
            pattern_len,
            saving: raw_saving - 2,
            uses_split_interval,
        })
    }

    fn push_macro_phase_candidate(
        candidates: &mut Vec<MacroPhaseCandidate>,
        positions: &[usize],
        pattern_len: usize,
        l: usize,
        r: usize,
        uses_split_interval: bool,
    ) {
        if let Some(candidate) = Self::make_macro_phase_candidate(
            positions,
            pattern_len,
            l,
            r,
            uses_split_interval,
        ) {
            candidates.push(candidate);
        }
    }

    fn enumerate_multi_macro_candidates(&self, ops: &[char]) -> (usize, Vec<MacroPhaseCandidate>) {
        let a = ops.len();
        let mut candidate_count = 0usize;
        let mut candidates = Vec::new();

        if a < MACRO_MIN_LEN {
            return (0, candidates);
        }

        let max_len = MACRO_MAX_LEN.min(a);
        for len in MACRO_MIN_LEN..=max_len {
            let mut positions_by_pattern: HashMap<String, Vec<usize>> = HashMap::new();

            for start in 0..=a - len {
                let pattern: String = ops[start..start + len].iter().collect();
                positions_by_pattern.entry(pattern).or_default().push(start);
            }

            for positions in positions_by_pattern.values() {
                let mut non_overlapping = Vec::new();
                let mut next_allowed_start = 0usize;
                for &start in positions {
                    if start >= next_allowed_start {
                        non_overlapping.push(start);
                        next_allowed_start = start + len;
                    }
                }

                let occ = non_overlapping.len();
                if occ < 2 {
                    continue;
                }

                candidate_count += 1;
                Self::push_macro_phase_candidate(&mut candidates, &non_overlapping, len, 0, occ, false);

                let edge_limit = MULTI_MACRO_SPLIT_EDGE_LIMIT.min(occ.saturating_sub(1));
                for used_occ in 2..=edge_limit {
                    Self::push_macro_phase_candidate(
                        &mut candidates,
                        &non_overlapping,
                        len,
                        0,
                        used_occ,
                        true,
                    );
                    Self::push_macro_phase_candidate(
                        &mut candidates,
                        &non_overlapping,
                        len,
                        occ - used_occ,
                        occ,
                        true,
                    );
                }

                let block_occ_limit = MULTI_MACRO_BLOCK_OCC_LIMIT.min(occ);
                let mut block_count = 0usize;
                'blocks: for used_occ in 2..=block_occ_limit {
                    for l in 0..=occ - used_occ {
                        if l == 0 && used_occ == occ {
                            continue;
                        }
                        Self::push_macro_phase_candidate(
                            &mut candidates,
                            &non_overlapping,
                            len,
                            l,
                            l + used_occ,
                            true,
                        );
                        block_count += 1;
                        if block_count >= MULTI_MACRO_MAX_BLOCKS_PER_PATTERN {
                            break 'blocks;
                        }
                    }
                }
            }
        }

        candidates.sort_by(|a, b| {
            b.saving
                .cmp(&a.saving)
                .then_with(|| a.start_pos.cmp(&b.start_pos))
                .then_with(|| a.end_pos.cmp(&b.end_pos))
                .then_with(|| b.pattern_len.cmp(&a.pattern_len))
        });
        candidates.dedup_by(|a, b| {
            a.start_pos == b.start_pos
                && a.end_pos == b.end_pos
                && a.pattern_len == b.pattern_len
                && a.saving == b.saving
                && a.uses_split_interval == b.uses_split_interval
        });
        if candidates.len() > MULTI_MACRO_TOP_CANDIDATES {
            candidates.truncate(MULTI_MACRO_TOP_CANDIDATES);
        }

        (candidate_count, candidates)
    }

    fn better_multi_macro_state(
        a: MultiMacroDpState,
        b: MultiMacroDpState,
    ) -> MultiMacroDpState {
        if b.saving > a.saving
            || (b.saving == a.saving
                && (b.phase_count > a.phase_count
                    || (b.phase_count == a.phase_count && b.max_phase_len > a.max_phase_len)))
        {
            b
        } else {
            a
        }
    }

    fn analyze_multi_macro_candidates(&mut self, ops: &[char]) {
        if !ENABLE_MULTI_MACRO_ANALYSIS {
            self.multi_macro_analysis = MultiMacroAnalysis::default();
            return;
        }

        let (candidate_count, mut candidates) = self.enumerate_multi_macro_candidates(ops);
        let profitable_count = candidates.len();
        let top_candidate_saving = candidates.first().map_or(0, |candidate| candidate.saving);

        candidates.sort_by(|a, b| {
            a.end_pos
                .cmp(&b.end_pos)
                .then_with(|| a.start_pos.cmp(&b.start_pos))
                .then_with(|| b.saving.cmp(&a.saving))
        });

        let n = candidates.len();
        let mut prev = vec![0usize; n];
        for i in 0..n {
            let mut ok = 0usize;
            let mut ng = i + 1;
            while ng - ok > 1 {
                let mid = (ok + ng) / 2;
                if candidates[mid - 1].end_pos <= candidates[i].start_pos {
                    ok = mid;
                } else {
                    ng = mid;
                }
            }
            prev[i] = ok;
        }

        let mut dp = vec![vec![MultiMacroDpState::default(); n + 1]; MULTI_MACRO_MAX_PHASES + 1];
        for k in 1..=MULTI_MACRO_MAX_PHASES {
            for i in 1..=n {
                let skip = dp[k][i - 1];
                let candidate = &candidates[i - 1];
                let base = dp[k - 1][prev[i - 1]];
                let take = MultiMacroDpState {
                    saving: base.saving + candidate.saving,
                    phase_count: base.phase_count + 1,
                    uses_split_interval: base.uses_split_interval || candidate.uses_split_interval,
                    max_phase_len: base.max_phase_len.max(candidate.pattern_len),
                };
                dp[k][i] = Self::better_multi_macro_state(skip, take);
            }
        }

        let mut analysis = MultiMacroAnalysis {
            candidate_count,
            profitable_count,
            top_candidate_saving,
            ..MultiMacroAnalysis::default()
        };
        for k in 1..=MULTI_MACRO_MAX_PHASES {
            let state = dp[k][n];
            analysis.best_saving[k] = state.saving;
            analysis.best_phase_count[k] = state.phase_count;
            if k == MULTI_MACRO_MAX_PHASES {
                analysis.best_uses_split_interval = state.uses_split_interval;
                analysis.best_max_phase_len = state.max_phase_len;
            }
        }

        self.multi_macro_analysis = analysis;
    }

    fn analyze_macro2_candidates(&mut self) {
        let best = self.analyze_macro_candidates(&self.answer);
        let contains_macro_op = if best.best_len > 0 && best.best_start >= 0 {
            let start = best.best_start as usize;
            self.answer[start..start + best.best_len]
                .iter()
                .any(|&op| op == 'M' || op == 'P')
        } else {
            false
        };
        let basic_best = self.analyze_macro_candidates_filtered(&self.answer, true);

        self.macro2_analysis = Macro2Analysis {
            best,
            contains_macro_op,
            basic_best,
        };
    }

    fn analyze_macro2_safe_candidates(&mut self) {
        let region_start = self
            .answer
            .iter()
            .rposition(|&op| op == 'P')
            .map_or(0usize, |pos| pos + 1);
        let region_len = self.answer.len().saturating_sub(region_start);
        let region_count = if region_len > 0 { 1 } else { 0 };

        let mut best = self.analyze_macro_candidates_filtered(&self.answer[region_start..], true);
        if best.best_start >= 0 {
            best.best_start += region_start as isize;
        }

        self.macro2_safe_analysis = Macro2SafeAnalysis {
            best,
            region_count,
            region_len,
            basic_only: true,
        };
    }

    fn extract_registered_macro_pattern(ops: &[char]) -> Vec<char> {
        let Some(first_m) = ops.iter().position(|&op| op == 'M') else {
            return Vec::new();
        };
        let Some(second_rel) = ops[first_m + 1..].iter().position(|&op| op == 'M') else {
            return Vec::new();
        };
        let second_m = first_m + 1 + second_rel;
        ops[first_m + 1..second_m].to_vec()
    }

    fn expand_suffix_with_macro(ops: &[char], cut: usize, macro_pattern: &[char]) -> Vec<char> {
        let mut expanded = Vec::new();
        for &op in &ops[cut..] {
            match op {
                'P' => expanded.extend_from_slice(macro_pattern),
                'F' | 'R' | 'L' | 'S' => expanded.push(op),
                'M' => {}
                _ => {}
            }
        }
        expanded
    }

    fn sample_macro2_switch_cuts(mut cuts: Vec<usize>) -> Vec<usize> {
        cuts.sort_unstable();
        cuts.dedup();
        if cuts.len() <= MACRO2_SWITCH_MAX_EVALS {
            return cuts;
        }

        let original_len = cuts.len();
        let mut sampled = Vec::with_capacity(MACRO2_SWITCH_MAX_EVALS);
        for idx in 0..MACRO2_SWITCH_MAX_EVALS {
            let src = if MACRO2_SWITCH_MAX_EVALS <= 1 {
                0
            } else {
                idx * (original_len - 1) / (MACRO2_SWITCH_MAX_EVALS - 1)
            };
            sampled.push(cuts[src]);
        }
        sampled.sort_unstable();
        sampled.dedup();
        sampled
    }

    fn analyze_macro2_switch_candidates(&mut self) {
        let macro_pattern = Self::extract_registered_macro_pattern(&self.answer);
        let macro1_len = macro_pattern.len();
        if macro1_len == 0 {
            self.macro2_switch_analysis = Macro2SwitchAnalysis {
                best_cut: -1,
                ..Macro2SwitchAnalysis::default()
            };
            return;
        }

        let cuts: Vec<usize> = self
            .answer
            .iter()
            .enumerate()
            .filter_map(|(pos, &op)| if op == 'P' { Some(pos + 1) } else { None })
            .collect();
        let cuts = Self::sample_macro2_switch_cuts(cuts);
        if cuts.is_empty() {
            self.macro2_switch_analysis = Macro2SwitchAnalysis {
                best_cut: -1,
                ..Macro2SwitchAnalysis::default()
            };
            return;
        }

        let mut best = Macro2SwitchAnalysis {
            best_net_saving: isize::MIN,
            best_cut: -1,
            ..Macro2SwitchAnalysis::default()
        };
        let mut eval_count = 0usize;
        let mut total_candidate_count = 0usize;
        let mut total_profitable_count = 0usize;

        for cut in cuts {
            eval_count += 1;
            let suffix_p_count = self.answer[cut..].iter().filter(|&&op| op == 'P').count();
            let lost_p_saving = suffix_p_count * macro1_len.saturating_sub(1);
            let expanded_suffix = Self::expand_suffix_with_macro(&self.answer, cut, &macro_pattern);
            let second = self.analyze_macro_candidates_filtered(&expanded_suffix, true);
            total_candidate_count += second.candidate_count;
            total_profitable_count += second.profitable_count;
            let net_saving = second.best_saving as isize - lost_p_saving as isize;

            let is_better = best.best_cut < 0
                || net_saving > best.best_net_saving
                || (net_saving == best.best_net_saving
                    && (second.best_saving > best.second_saving
                        || (second.best_saving == best.second_saving
                            && (lost_p_saving < best.lost_p_saving
                                || (lost_p_saving == best.lost_p_saving
                                    && (cut as isize) < best.best_cut)))));

            if is_better {
                best.best_net_saving = net_saving;
                best.best_cut = cut as isize;
                best.second_saving = second.best_saving;
                best.lost_p_saving = lost_p_saving;
                best.best_len = second.best_len;
                best.best_occ = second.best_occ;
            }
        }

        best.candidate_count = total_candidate_count;
        best.profitable_count = total_profitable_count;
        best.eval_count = eval_count;
        self.macro2_switch_analysis = best;
    }

    fn build_r_only_ops(ops: &[char]) -> (Vec<char>, usize) {
        let mut r_only = Vec::with_capacity(ops.len());
        let mut l_count = 0usize;

        for &op in ops {
            match op {
                'L' => {
                    r_only.extend_from_slice(&['R', 'R', 'R']);
                    l_count += 1;
                }
                'F' | 'R' | 'S' => r_only.push(op),
                _ => {}
            }
        }

        (r_only, l_count)
    }

    fn count_non_overlapping_pattern(ops: &[char], pattern: &[char]) -> usize {
        if pattern.is_empty() || ops.len() < pattern.len() {
            return 0;
        }

        let mut count = 0usize;
        let mut i = 0usize;
        while i + pattern.len() <= ops.len() {
            if ops[i..i + pattern.len()] == *pattern {
                count += 1;
                i += pattern.len();
            } else {
                i += 1;
            }
        }

        count
    }

    fn analyze_r_only_candidates(&mut self, basic_ops: &[char]) {
        let (r_only_ops, l_count) = Self::build_r_only_ops(basic_ops);
        let analysis = self.analyze_macro_candidates(&r_only_ops);

        let output_len_before_macro = r_only_ops.len();
        let mut output_len_after_macro = output_len_before_macro;
        let mut actual_saving = 0usize;
        let mut candidate_output = r_only_ops.clone();

        if analysis.best_len > 0 && analysis.best_occ >= 2 && analysis.best_saving > 0 {
            let start = analysis.best_start as usize;
            let pattern = &r_only_ops[start..start + analysis.best_len];
            let compressed = self.build_one_macro_output(&r_only_ops, pattern);
            if compressed.len() < output_len_after_macro {
                output_len_after_macro = compressed.len();
                actual_saving = output_len_before_macro - output_len_after_macro;
                candidate_output = compressed;
            }
        }

        let simulation = self.simulate_ops(&candidate_output);
        let completed = simulation.completed_count == self.input.m;
        let slack = self.input.t as isize - simulation.expanded as isize;
        let gain_vs_current = self.answer.len() as isize - output_len_after_macro as isize;

        self.r_only_analysis = ROnlyAnalysis {
            l_count,
            base_len: basic_ops.len(),
            len_increase: r_only_ops.len().saturating_sub(basic_ops.len()),
            macro_best_len: analysis.best_len,
            macro_best_occ: analysis.best_occ,
            macro_best_saving: analysis.best_saving,
            output_len_before_macro,
            output_len_after_macro,
            actual_saving,
            gain_vs_current,
            expanded: simulation.expanded,
            slack,
            completed,
            pattern_ffr_occ: Self::count_non_overlapping_pattern(&r_only_ops, R_ONLY_PATTERN_FFR),
            pattern_fffr_occ: Self::count_non_overlapping_pattern(&r_only_ops, R_ONLY_PATTERN_FFFR),
            pattern_ffffr_occ: Self::count_non_overlapping_pattern(&r_only_ops, R_ONLY_PATTERN_FFFFR),
            pattern_ffffrf_occ: Self::count_non_overlapping_pattern(&r_only_ops, R_ONLY_PATTERN_FFFFRF),
        };
    }



    fn find_fixed_macro_ops(&self, name: &str) -> Option<&'static [char]> {
        fixed_macro_candidates_for_n(self.input.n)
            .iter()
            .find(|&&(candidate_name, _, _)| candidate_name == name)
            .map(|&(_, macro_ops, _)| macro_ops)
    }

    fn make_fixed_order_neighbor(
        rng: &mut StdRng,
        order: &[usize],
    ) -> (Vec<usize>, FixedOrderNeighborKind, usize, usize) {
        let n = order.len();
        let roll = rng.gen_range(0..FIXED_ORDER_NEIGHBOR_WEIGHT_TOTAL);

        if roll < FIXED_ORDER_NEIGHBOR_WEIGHT_SWAP {
            let mut next_order = order.to_vec();
            let i = rng.gen_range(0..n);
            let mut j = rng.gen_range(0..n);
            if i == j {
                j = (j + 1) % n;
            }
            next_order.swap(i, j);
            return (next_order, FixedOrderNeighborKind::Swap, i.min(j), 0);
        }

        if roll < FIXED_ORDER_NEIGHBOR_WEIGHT_SWAP + FIXED_ORDER_NEIGHBOR_WEIGHT_INSERT {
            let mut next_order = order.to_vec();
            let from = rng.gen_range(0..n);
            let mut to = rng.gen_range(0..n);
            if from == to {
                to = (to + 1) % n;
            }
            let value = next_order.remove(from);
            next_order.insert(to, value);
            return (next_order, FixedOrderNeighborKind::Insert, from.min(to), 0);
        }

        let max_len = FIXED_MACRO_SEGMENT_RELOCATE_MAX_LEN.min(n.saturating_sub(1));
        if !ENABLE_FIXED_MACRO_SEGMENT_RELOCATE || max_len < FIXED_MACRO_SEGMENT_RELOCATE_MIN_LEN {
            let mut next_order = order.to_vec();
            let i = rng.gen_range(0..n);
            let mut j = rng.gen_range(0..n);
            if i == j {
                j = (j + 1) % n;
            }
            next_order.swap(i, j);
            return (next_order, FixedOrderNeighborKind::Swap, i.min(j), 0);
        }

        let len = rng.gen_range(FIXED_MACRO_SEGMENT_RELOCATE_MIN_LEN..=max_len);
        let left = rng.gen_range(0..=n - len);
        let mut rest = Vec::with_capacity(n - len);
        rest.extend_from_slice(&order[..left]);
        rest.extend_from_slice(&order[left + len..]);
        let mut to = rng.gen_range(0..=rest.len());
        if to == left {
            to = (to + 1) % (rest.len() + 1);
        }
        let mut next_order = Vec::with_capacity(n);
        next_order.extend_from_slice(&rest[..to]);
        next_order.extend_from_slice(&order[left..left + len]);
        next_order.extend_from_slice(&rest[to..]);
        let start = order
            .iter()
            .zip(next_order.iter())
            .position(|(a, b)| a != b)
            .unwrap_or(n);
        (next_order, FixedOrderNeighborKind::SegmentRelocate, start, len)
    }

    fn analyze_fixed_order_search(&mut self, order: &[usize], graph: &[Vec<usize>]) -> Option<Vec<char>> {
        let condition_fixed_score = self.fixed_macro_analysis.best_score;
        let condition_fixed_gain = self.fixed_macro_analysis.gain_vs_current;
        let gate_version = FIXED_ORDER_SEARCH_GATE_VERSION.to_string();

        if !ENABLE_FIXED_ORDER_SEARCH || self.fixed_macro_analysis.best_name.is_empty() {
            self.fixed_order_search_stats = FixedOrderSearchStats {
                enabled: ENABLE_FIXED_ORDER_SEARCH,
                skipped: true,
                skip_reason: if ENABLE_FIXED_ORDER_SEARCH {
                    "no_fixed_macro".to_string()
                } else {
                    "disabled".to_string()
                },
                condition_fixed_score,
                condition_fixed_gain,
                gate_version,
                ..FixedOrderSearchStats::default()
            };
            return None;
        }

        let eval_macro = self.fixed_macro_analysis.best_name.clone();
        let condition_passed = !ENABLE_CONDITIONAL_FIXED_ORDER_SEARCH
            || condition_fixed_score >= FIXED_ORDER_SEARCH_MIN_FIXED_SCORE
            || condition_fixed_gain >= FIXED_ORDER_SEARCH_MIN_FIXED_GAIN;

        if !condition_passed {
            self.fixed_order_search_stats = FixedOrderSearchStats {
                enabled: true,
                eval_macro,
                score: self.fixed_macro_analysis.best_score,
                completed: self.fixed_macro_analysis.best_completed,
                a: self.fixed_macro_analysis.best_a,
                expanded: self.fixed_macro_analysis.best_expanded,
                slack: self.fixed_macro_analysis.best_slack,
                skipped: true,
                skip_reason: "condition_not_met".to_string(),
                condition_fixed_score,
                condition_fixed_gain,
                condition_passed,
                gate_version,
                ..FixedOrderSearchStats::default()
            };
            return None;
        }

        let Some(macro_ops) = self.find_fixed_macro_ops(&eval_macro) else {
            self.fixed_order_search_stats = FixedOrderSearchStats {
                enabled: true,
                eval_macro,
                skipped: true,
                skip_reason: "macro_not_found".to_string(),
                condition_fixed_score,
                condition_fixed_gain,
                condition_passed,
                gate_version,
                ..FixedOrderSearchStats::default()
            };
            return None;
        };

        let transition_matrix = self.get_fixed_macro_transition_matrix(macro_ops, graph);
        let mut best_order = order.to_vec();
        let mut best_candidate = self.build_fixed_macro_candidate(&best_order, macro_ops, graph);
        let mut best_eval = self.evaluate_candidate(&best_candidate);
        let mut best_dp_eval = self.evaluate_fixed_macro_order_dp(&best_order, &transition_matrix);
        best_dp_eval = self.validate_fixed_macro_order_dp(best_dp_eval, best_eval);
        let mut best_prefix = self.build_fixed_macro_order_prefix(&best_order, &transition_matrix);
        let mut improve_count = 0usize;
        let mut swap_try_count = 0usize;
        let mut insert_try_count = 0usize;
        let mut swap_improve_count = 0usize;
        let mut insert_improve_count = 0usize;
        let mut swap_accept_count = 0usize;
        let mut insert_accept_count = 0usize;
        let mut swap_gain = 0usize;
        let mut insert_gain = 0usize;
        let mut swap_max_gain = 0usize;
        let mut insert_max_gain = 0usize;
        let mut last_improve_neighbor = "none".to_string();

        if !best_eval.safe {
            self.fixed_order_search_stats = FixedOrderSearchStats {
                enabled: true,
                score: best_eval.score,
                eval_macro,
                iter: 0,
                completed: best_eval.completed,
                a: best_eval.a,
                expanded: best_eval.expanded,
                slack: best_eval.slack,
                skipped: true,
                skip_reason: "initial_candidate_unsafe".to_string(),
                condition_fixed_score,
                condition_fixed_gain,
                condition_passed,
                gate_version,
                ..FixedOrderSearchStats::default()
            };
            return None;
        }

        let n = best_order.len();
        if n >= 2 {
            for _ in 0..FIXED_ORDER_SEARCH_ITER {
                let (next_order, neighbor_kind, delta_start, segment_len) =
                    Self::make_fixed_order_neighbor(&mut self.rng, &best_order);
                match neighbor_kind {
                    FixedOrderNeighborKind::Swap => swap_try_count += 1,
                    FixedOrderNeighborKind::Insert => insert_try_count += 1,
                    FixedOrderNeighborKind::SegmentRelocate => {
                        if ENABLE_DETAILED_ANALYSIS_LOG {
                            let mut stats = self.fixed_macro_segment_relocate_stats.borrow_mut();
                            stats.try_count += 1;
                            if segment_len < stats.len_try_count.len() {
                                stats.len_try_count[segment_len] += 1;
                            }
                        }
                    }
                }

                let use_swap_delta = neighbor_kind == FixedOrderNeighborKind::Swap
                    && ENABLE_FIXED_MACRO_SWAP_DELTA;
                let use_insert_delta = neighbor_kind == FixedOrderNeighborKind::Insert
                    && ENABLE_FIXED_MACRO_INSERT_DELTA;
                let use_segment_delta = neighbor_kind == FixedOrderNeighborKind::SegmentRelocate
                    && ENABLE_FIXED_MACRO_SEGMENT_RELOCATE;
                let (mut dp_eval, mut candidate_prefix) = if use_swap_delta {
                    self.evaluate_fixed_macro_swap_delta(
                        &next_order, delta_start, &best_prefix, &transition_matrix,
                    )
                } else if use_insert_delta {
                    self.evaluate_fixed_macro_insert_delta(
                        &next_order, delta_start, &best_prefix, &transition_matrix,
                    )
                } else if use_segment_delta {
                    self.evaluate_fixed_macro_segment_relocate_delta(
                        &next_order, delta_start, &best_prefix, &transition_matrix,
                    )
                } else {
                    (self.evaluate_fixed_macro_order_dp(&next_order, &transition_matrix), Vec::new())
                };
                if use_swap_delta {
                    let (verified_eval, fell_back) = self.verify_fixed_macro_swap_delta(
                        &next_order, dp_eval, &transition_matrix,
                    );
                    dp_eval = verified_eval;
                    if fell_back {
                        candidate_prefix = self.build_fixed_macro_order_prefix(&next_order, &transition_matrix);
                    }
                } else if use_insert_delta {
                    let (verified_eval, fell_back) = self.verify_fixed_macro_insert_delta(
                        &next_order, dp_eval, &transition_matrix,
                    );
                    dp_eval = verified_eval;
                    if fell_back {
                        candidate_prefix = self.build_fixed_macro_order_prefix(&next_order, &transition_matrix);
                    }
                } else if use_segment_delta {
                    let (verified_eval, fell_back) = self.verify_fixed_macro_segment_relocate_delta(
                        &next_order, dp_eval, &transition_matrix,
                    );
                    dp_eval = verified_eval;
                    if fell_back {
                        candidate_prefix = self.build_fixed_macro_order_prefix(&next_order, &transition_matrix);
                    }
                }
                if dp_eval.safe && dp_eval.output_cost < best_dp_eval.output_cost {
                    if ENABLE_DETAILED_ANALYSIS_LOG
                        && neighbor_kind == FixedOrderNeighborKind::SegmentRelocate
                    {
                        let mut stats = self.fixed_macro_segment_relocate_stats.borrow_mut();
                        stats.improve_count += 1;
                        if segment_len < stats.len_improve_count.len() {
                            stats.len_improve_count[segment_len] += 1;
                        }
                    }
                    let candidate = self.build_fixed_macro_candidate(&next_order, macro_ops, graph);
                    let eval = self.evaluate_candidate(&candidate);
                    dp_eval = self.validate_fixed_macro_order_dp(dp_eval, eval);
                    if !eval.safe || eval.score >= best_eval.score {
                        continue;
                    }
                    let gain = best_eval.score - eval.score;
                    match neighbor_kind {
                        FixedOrderNeighborKind::Swap => {
                            swap_improve_count += 1;
                            swap_accept_count += 1;
                            swap_gain += gain;
                            swap_max_gain = swap_max_gain.max(gain);
                            last_improve_neighbor = "swap".to_string();
                            if ENABLE_DETAILED_ANALYSIS_LOG {
                                self.fixed_macro_swap_delta_stats.borrow_mut().accept_count += 1;
                            }
                        }
                        FixedOrderNeighborKind::Insert => {
                            insert_improve_count += 1;
                            insert_accept_count += 1;
                            if ENABLE_DETAILED_ANALYSIS_LOG {
                                self.fixed_macro_insert_delta_stats.borrow_mut().accept_count += 1;
                            }
                            insert_gain += gain;
                            insert_max_gain = insert_max_gain.max(gain);
                            last_improve_neighbor = "insert".to_string();
                        }
                        FixedOrderNeighborKind::SegmentRelocate => {
                            if ENABLE_DETAILED_ANALYSIS_LOG {
                                let mut stats = self.fixed_macro_segment_relocate_stats.borrow_mut();
                                stats.accept_count += 1;
                                stats.gain += gain;
                                stats.max_gain = stats.max_gain.max(gain);
                                if segment_len < stats.len_gain.len() {
                                    stats.len_gain[segment_len] += gain;
                                }
                            }
                            last_improve_neighbor = "segment_relocate".to_string();
                        }
                    }
                    best_order = next_order;
                    best_candidate = candidate;
                    best_eval = eval;
                    best_dp_eval = dp_eval;
                    best_prefix = if use_swap_delta || use_insert_delta || use_segment_delta {
                        candidate_prefix
                    } else {
                        self.build_fixed_macro_order_prefix(&best_order, &transition_matrix)
                    };
                    improve_count += 1;
                }
            }
        }

        self.fixed_order_search_stats = FixedOrderSearchStats {
            enabled: true,
            score: best_eval.score,
            eval_macro,
            iter: if n >= 2 { FIXED_ORDER_SEARCH_ITER } else { 0 },
            improve_count,
            completed: best_eval.completed,
            a: best_eval.a,
            expanded: best_eval.expanded,
            slack: best_eval.slack,
            skipped: false,
            skip_reason: "run".to_string(),
            condition_fixed_score,
            condition_fixed_gain,
            run_count_flag: 1,
            condition_passed,
            gate_version,
            swap_try_count,
            insert_try_count,
            swap_improve_count,
            insert_improve_count,
            swap_accept_count,
            insert_accept_count,
            swap_gain,
            insert_gain,
            swap_max_gain,
            insert_max_gain,
            last_improve_neighbor,
            ..FixedOrderSearchStats::default()
        };

        Some(best_candidate)
    }


    fn generate_rot3_macro_candidates(
        &self,
    ) -> (usize, usize, usize, Vec<Rot3MacroCandidate>) {
        let existing_names: HashSet<String> = fixed_macro_candidates_for_n(self.input.n)
            .iter()
            .map(|(name, _, _)| (*name).to_string())
            .collect();
        let rotation_patterns = [
            ['R', 'R', 'R'],
            ['R', 'R', 'L'],
            ['R', 'L', 'R'],
            ['R', 'L', 'L'],
            ['L', 'R', 'R'],
            ['L', 'R', 'L'],
            ['L', 'L', 'R'],
            ['L', 'L', 'L'],
        ];

        let mut raw_count = 0usize;
        let mut existing_overlap_count = 0usize;
        let mut seen = HashSet::new();
        let mut candidates = Vec::new();

        for pattern in rotation_patterns {
            let rotation_pattern: String = pattern.iter().collect();
            for a in 0..=ROT3_MACRO_PREFIX_F_MAX {
                for b in 0..=ROT3_MACRO_MIDDLE_F_MAX {
                    for c in 0..=ROT3_MACRO_MIDDLE_F_MAX {
                        for d in 0..=ROT3_MACRO_SUFFIX_F_MAX {
                            let f_total = a + b + c + d;
                            let total_len = f_total + 3;
                            if total_len < ROT3_MACRO_MIN_LEN
                                || total_len > ROT3_MACRO_MAX_LEN
                                || f_total < ROT3_MACRO_MIN_F_TOTAL
                                || f_total > ROT3_MACRO_MAX_F_TOTAL
                            {
                                continue;
                            }
                            raw_count += 1;

                            let mut ops = Vec::with_capacity(total_len);
                            ops.extend(std::iter::repeat('F').take(a));
                            ops.push(pattern[0]);
                            ops.extend(std::iter::repeat('F').take(b));
                            ops.push(pattern[1]);
                            ops.extend(std::iter::repeat('F').take(c));
                            ops.push(pattern[2]);
                            ops.extend(std::iter::repeat('F').take(d));
                            let name: String = ops.iter().collect();

                            if !seen.insert(name.clone()) {
                                continue;
                            }
                            if existing_names.contains(&name) {
                                existing_overlap_count += 1;
                                continue;
                            }

                            let candidate_index = candidates.len();
                            candidates.push(Rot3MacroCandidate {
                                candidate_index,
                                name,
                                ops,
                                rotation_pattern: rotation_pattern.clone(),
                                total_len,
                                f_total,
                                prefix_f: a,
                                middle_f1: b,
                                middle_f2: c,
                                suffix_f: d,
                            });
                        }
                    }
                }
            }
        }

        let unique_count = seen.len();
        let duplicate_count = raw_count.saturating_sub(unique_count);
        (raw_count, duplicate_count, existing_overlap_count, candidates)
    }


    fn rot3_state_is_valid(&self, state: &Rot3MacroState) -> bool {
        let a = state.runs[0];
        let b = state.runs[1];
        let c = state.runs[2];
        let d = state.runs[3];
        if a > ROT3_MACRO_PREFIX_F_MAX
            || b > ROT3_MACRO_MIDDLE_F_MAX
            || c > ROT3_MACRO_MIDDLE_F_MAX
            || d > ROT3_MACRO_SUFFIX_F_MAX
        {
            return false;
        }
        if !state
            .rotations
            .iter()
            .all(|&ch| ch == 'R' || ch == 'L')
        {
            return false;
        }
        let f_total = a + b + c + d;
        let total_len = f_total + 3;
        ROT3_MACRO_MIN_LEN <= total_len
            && total_len <= ROT3_MACRO_MAX_LEN
            && ROT3_MACRO_MIN_F_TOTAL <= f_total
            && f_total <= ROT3_MACRO_MAX_F_TOTAL
    }

    fn rot3_candidate_from_state(
        &self,
        state: &Rot3MacroState,
        candidate_index: usize,
    ) -> Option<Rot3MacroCandidate> {
        if !self.rot3_state_is_valid(state) {
            return None;
        }
        let a = state.runs[0];
        let b = state.runs[1];
        let c = state.runs[2];
        let d = state.runs[3];
        let f_total = a + b + c + d;
        let total_len = f_total + 3;
        let mut ops = Vec::with_capacity(total_len);
        ops.extend(std::iter::repeat('F').take(a));
        ops.push(state.rotations[0]);
        ops.extend(std::iter::repeat('F').take(b));
        ops.push(state.rotations[1]);
        ops.extend(std::iter::repeat('F').take(c));
        ops.push(state.rotations[2]);
        ops.extend(std::iter::repeat('F').take(d));
        let name: String = ops.iter().collect();
        let rotation_pattern: String = state.rotations.iter().collect();
        Some(Rot3MacroCandidate {
            candidate_index,
            name,
            ops,
            rotation_pattern,
            total_len,
            f_total,
            prefix_f: a,
            middle_f1: b,
            middle_f2: c,
            suffix_f: d,
        })
    }

    fn parse_rot3_macro_state(&self, name: &str) -> Option<Rot3MacroState> {
        let chars: Vec<char> = name.chars().collect();
        let mut index = 0usize;
        let mut runs = [0usize; 4];
        let mut rotations = ['R'; 3];
        for part in 0..3 {
            while index < chars.len() && chars[index] == 'F' {
                runs[part] += 1;
                index += 1;
            }
            if index >= chars.len() || (chars[index] != 'R' && chars[index] != 'L') {
                return None;
            }
            rotations[part] = chars[index];
            index += 1;
        }
        while index < chars.len() && chars[index] == 'F' {
            runs[3] += 1;
            index += 1;
        }
        if index != chars.len() {
            return None;
        }
        let state = Rot3MacroState { runs, rotations };
        if self.rot3_state_is_valid(&state) {
            Some(state)
        } else {
            None
        }
    }

    fn random_rot3_macro_state(&self, rng: &mut StdRng) -> Rot3MacroState {
        for _ in 0..256 {
            let state = Rot3MacroState {
                runs: [
                    rng.gen_range(0..=ROT3_MACRO_PREFIX_F_MAX),
                    rng.gen_range(0..=ROT3_MACRO_MIDDLE_F_MAX),
                    rng.gen_range(0..=ROT3_MACRO_MIDDLE_F_MAX),
                    rng.gen_range(0..=ROT3_MACRO_SUFFIX_F_MAX),
                ],
                rotations: [
                    if rng.gen_bool(0.5) { 'R' } else { 'L' },
                    if rng.gen_bool(0.5) { 'R' } else { 'L' },
                    if rng.gen_bool(0.5) { 'R' } else { 'L' },
                ],
            };
            if self.rot3_state_is_valid(&state) {
                return state;
            }
        }
        Rot3MacroState {
            runs: [4, 7, 0, 0],
            rotations: ['R', 'R', 'R'],
        }
    }

    fn perturb_rot3_macro_state(
        &self,
        state: &Rot3MacroState,
        rng: &mut StdRng,
    ) -> Rot3MacroState {
        for _ in 0..64 {
            let mut next = state.clone();
            match rng.gen_range(0..5) {
                0 => {
                    let i = rng.gen_range(0..4);
                    if rng.gen_bool(0.5) {
                        next.runs[i] = next.runs[i].saturating_add(1);
                    } else {
                        next.runs[i] = next.runs[i].saturating_sub(1);
                    }
                }
                1 => {
                    let from = rng.gen_range(0..4);
                    let to = rng.gen_range(0..4);
                    if from != to && next.runs[from] > 0 {
                        next.runs[from] -= 1;
                        next.runs[to] += 1;
                    }
                }
                2 => {
                    let i = rng.gen_range(0..3);
                    next.rotations[i] = if next.rotations[i] == 'R' { 'L' } else { 'R' };
                }
                3 => {
                    let i = rng.gen_range(0..4);
                    let max_value = match i {
                        0 => ROT3_MACRO_PREFIX_F_MAX,
                        1 | 2 => ROT3_MACRO_MIDDLE_F_MAX,
                        _ => ROT3_MACRO_SUFFIX_F_MAX,
                    };
                    next.runs[i] = rng.gen_range(0..=max_value);
                }
                _ => {
                    next.rotations = [
                        if rng.gen_bool(0.5) { 'R' } else { 'L' },
                        if rng.gen_bool(0.5) { 'R' } else { 'L' },
                        if rng.gen_bool(0.5) { 'R' } else { 'L' },
                    ];
                }
            }
            if self.rot3_state_is_valid(&next) {
                return next;
            }
        }
        self.random_rot3_macro_state(rng)
    }



    fn run_rot3_compress45_series(
        &mut self,
        entries: &[(&'static str, &'static [char], bool)],
        order: &[usize],
        graph: &[Vec<usize>],
        baseline_score: usize,
    ) -> Rot3Compress45SeriesStats {
        let total_start = Instant::now();

        let b_eval_start = Instant::now();
        let mut b_records: Vec<(usize, usize, &'static str, &'static [char], bool, CandidateEvaluation)> =
            Vec::new();
        for (index, &(name, macro_ops, is_rot3)) in entries.iter().enumerate() {
            let candidate = self.build_fixed_macro_candidate(order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            if eval.safe {
                b_records.push((eval.score, index, name, macro_ops, is_rot3, eval));
            }
        }
        b_records.sort_by_key(|&(score, index, _, _, _, _)| (score, index));
        let b_eval_us = b_eval_start.elapsed().as_micros() as u64;

        let b_top6: Vec<(usize, &'static str, &'static [char], bool, CandidateEvaluation)> =
            b_records
                .iter()
                .take(ROT3_FIXED_C_B_TOP_K)
                .map(|&(_, index, name, ops, is_rot3, eval)| (index, name, ops, is_rot3, eval))
                .collect();

        let btop6_rot3_count = b_top6.iter().filter(|(_, _, _, is_rot3, _)| *is_rot3).count();
        let btop6_best_is_rot3 = b_top6.first().map_or(false, |(_, _, _, is_rot3, _)| *is_rot3);

        let normal_macro_greedy_stats = self.macro_greedy_stats.clone();
        let normal_macro_greedy_search_stats = self.macro_greedy_search_stats.clone();

        let c_build_start = Instant::now();
        let mut seeds = Vec::with_capacity(b_top6.len());
        let mut best_greedy_eval: Option<CandidateEvaluation> = None;
        for &(_, name, macro_ops, _, _) in &b_top6 {
            let greedy_order = self.build_macro_greedy_order(macro_ops, graph);
            let candidate = self.build_fixed_macro_candidate(&greedy_order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            if !eval.safe {
                continue;
            }
            seeds.push(MacroGreedySeed {
                name,
                macro_ops,
                order: greedy_order,
                candidate,
                eval,
            });
            if best_greedy_eval.as_ref().map_or(true, |current| eval.score < current.score) {
                best_greedy_eval = Some(eval);
            }
        }
        let c_build_us = c_build_start.elapsed().as_micros() as u64;

        let c_search_start = Instant::now();
        let (search_best, search_results) = self.analyze_macro_greedy_search(&seeds, graph);
        let c_search_us = c_search_start.elapsed().as_micros() as u64;

        self.macro_greedy_stats = normal_macro_greedy_stats;
        self.macro_greedy_search_stats = normal_macro_greedy_search_stats;

        let c_best_score_before_true_dp = search_best
            .as_ref()
            .map(|source| self.evaluate_candidate(&source.candidate).score)
            .or(best_greedy_eval.map(|eval| eval.score))
            .unwrap_or(self.input.t * self.input.m);
        let mut best_score = c_best_score_before_true_dp;
        let mut c_best_macro = search_best
            .as_ref()
            .map(|source| source.macro_name.to_string())
            .unwrap_or_default();
        let mut c_best_b_rank = search_best
            .as_ref()
            .and_then(|source| b_top6.iter().position(|(_, name, _, _, _)| *name == source.macro_name))
            .map(|rank| rank as isize + 1)
            .unwrap_or(-1);
        let mut c_best_is_rot3 = search_best
            .as_ref()
            .and_then(|source| b_top6.iter().find(|(_, name, _, _, _)| *name == source.macro_name))
            .map(|(_, _, _, is_rot3, _)| *is_rot3)
            .unwrap_or(false);

        let true_dp_start = Instant::now();
        let mut true_dp_gain = 0isize;
        let mut true_dp_selected = false;
        let mut mismatch = 0usize;
        let mut fallback = 0usize;
        let mut parent_failure = 0usize;
        let mut unreachable = 0usize;
        let mut completed_failure = 0usize;
        let mut safe_failure = 0usize;

        for source in &search_results {
            let source_score = self.evaluate_candidate(&source.candidate).score;
            let (_candidate, stats) =
                self.evaluate_true_order_dp_source(Some(source), graph, source_score);
            mismatch += usize::from(stats.mismatch);
            fallback += usize::from(stats.fallback);
            parent_failure += usize::from(stats.parent_restore_failed);
            unreachable += usize::from(stats.unreachable);
            completed_failure += usize::from(!stats.completed);
            safe_failure += usize::from(!stats.safe);

            if stats.safe && !stats.mismatch && stats.score < best_score {
                best_score = stats.score;
                true_dp_selected = true;
                true_dp_gain = c_best_score_before_true_dp as isize - stats.score as isize;
                c_best_macro = source.macro_name.to_string();
                c_best_b_rank = b_top6
                    .iter()
                    .position(|(_, name, _, _, _)| *name == source.macro_name)
                    .map(|rank| rank as isize + 1)
                    .unwrap_or(-1);
                c_best_is_rot3 = b_top6
                    .iter()
                    .find(|(_, name, _, _, _)| *name == source.macro_name)
                    .map(|(_, _, _, is_rot3, _)| *is_rot3)
                    .unwrap_or(false);
            }
        }
        let true_dp_us = true_dp_start.elapsed().as_micros() as u64;

        Rot3Compress45SeriesStats {
            score: best_score,
            gain: baseline_score as isize - best_score as isize,
            selected: best_score < baseline_score,
            btop6_rot3_count,
            btop6_best_is_rot3,
            c_best_is_rot3,
            c_best_macro,
            c_best_b_rank,
            true_dp_gain,
            true_dp_selected,
            mismatch,
            fallback,
            parent_failure,
            unreachable,
            completed_failure,
            safe_failure,
            total_us: total_start.elapsed().as_micros() as u64,
            b_eval_us,
            c_build_us,
            c_search_us,
            true_dp_us,
        }
    }


    fn analyze_rot3_speed_variants(
        &mut self,
        order: &[usize],
        graph: &[Vec<usize>],
        baseline_score: usize,
        baseline_time_us: u64,
    ) {
        let enabled = rot3_speed_analysis_enabled();
        self.rot3_speed_analysis_stats = Rot3SpeedAnalysisStats {
            enabled,
            variant_count: 4,
            baseline_score,
            baseline_time_us,
            ..Rot3SpeedAnalysisStats::default()
        };
        if !enabled {
            return;
        }

        let entries = fixed_macro_candidates_for_n(self.input.n);
        let total_start = Instant::now();

        let iter20000 = self.run_rot3_speed_variant(
            entries,
            order,
            graph,
            baseline_score,
            ROT3_SPEED_ITER_20000,
            ROT3_SPEED_DEFAULT_TOPK,
            "speed_iter20000",
        );

        let cond_iter = if self.input.m >= 25 || self.input.t >= 7000 {
            self.run_rot3_speed_variant(
                entries,
                order,
                graph,
                baseline_score,
                ROT3_SPEED_COND_ITER,
                ROT3_SPEED_DEFAULT_TOPK,
                "speed_cond_iter20000",
            )
        } else {
            Rot3SpeedVariantStats {
                score: baseline_score,
                diff_vs_current: 0,
                gain_vs_current: 0,
                selected: false,
                ..Rot3SpeedVariantStats::default()
            }
        };

        let iter15000 = self.run_rot3_speed_variant(
            entries,
            order,
            graph,
            baseline_score,
            ROT3_SPEED_ITER_15000,
            ROT3_SPEED_DEFAULT_TOPK,
            "speed_iter15000",
        );

        let top5 = self.run_rot3_speed_variant(
            entries,
            order,
            graph,
            baseline_score,
            MACRO_GREEDY_SEARCH_ITER,
            ROT3_SPEED_TOP5,
            "speed_top5",
        );

        self.rot3_speed_analysis_stats = Rot3SpeedAnalysisStats {
            enabled,
            variant_count: 4,
            baseline_score,
            baseline_time_us,
            iter20000,
            cond_iter,
            iter15000,
            top5,
        };

        eprintln!(
            r#"ROT3_SPEED_ANALYSIS {{"version":"{}","baseline_score":{},"baseline_time_us":{},"iter20000_score":{},"iter20000_diff":{},"cond_iter_score":{},"cond_iter_diff":{},"iter15000_score":{},"iter15000_diff":{},"top5_score":{},"top5_diff":{},"total_us":{}}}"#,
            ROT3_SPEED_ANALYSIS_VERSION,
            self.rot3_speed_analysis_stats.baseline_score,
            self.rot3_speed_analysis_stats.baseline_time_us,
            self.rot3_speed_analysis_stats.iter20000.score,
            self.rot3_speed_analysis_stats.iter20000.diff_vs_current,
            self.rot3_speed_analysis_stats.cond_iter.score,
            self.rot3_speed_analysis_stats.cond_iter.diff_vs_current,
            self.rot3_speed_analysis_stats.iter15000.score,
            self.rot3_speed_analysis_stats.iter15000.diff_vs_current,
            self.rot3_speed_analysis_stats.top5.score,
            self.rot3_speed_analysis_stats.top5.diff_vs_current,
            total_start.elapsed().as_micros() as u64,
        );
    }

    fn run_rot3_speed_variant(
        &mut self,
        entries: &[(&'static str, &'static [char], bool)],
        order: &[usize],
        graph: &[Vec<usize>],
        baseline_score: usize,
        iter_limit: usize,
        top_k: usize,
        version: &str,
    ) -> Rot3SpeedVariantStats {
        let total_start = Instant::now();
        let cache_before = self.fixed_macro_cache_stats.borrow().clone();
        let transition_before = self.fixed_macro_transition_matrix_stats.borrow().clone();

        let b_eval_start = Instant::now();
        let mut b_records: Vec<(usize, usize, &'static str, &'static [char], CandidateEvaluation)> =
            Vec::new();
        for (index, &(name, macro_ops, _)) in entries.iter().enumerate() {
            let candidate = self.build_fixed_macro_candidate(order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            if eval.safe {
                b_records.push((eval.score, index, name, macro_ops, eval));
            }
        }
        b_records.sort_by_key(|&(score, index, _, _, _)| (score, index));
        let b_eval_us = b_eval_start.elapsed().as_micros() as u64;

        let selected: Vec<(&'static str, &'static [char], CandidateEvaluation)> = b_records
            .iter()
            .take(top_k)
            .map(|&(_, _, name, macro_ops, eval)| (name, macro_ops, eval))
            .collect();

        let c_build_start = Instant::now();
        let mut seeds = Vec::with_capacity(selected.len());
        let mut best_greedy_eval: Option<CandidateEvaluation> = None;
        for &(name, macro_ops, _) in &selected {
            let greedy_order = self.build_macro_greedy_order(macro_ops, graph);
            let candidate = self.build_fixed_macro_candidate(&greedy_order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            if !eval.safe {
                continue;
            }
            seeds.push(MacroGreedySeed {
                name,
                macro_ops,
                order: greedy_order,
                candidate,
                eval,
            });
            if best_greedy_eval.as_ref().map_or(true, |current| eval.score < current.score) {
                best_greedy_eval = Some(eval);
            }
        }
        let c_build_us = c_build_start.elapsed().as_micros() as u64;

        let normal_macro_greedy_search_stats = self.macro_greedy_search_stats.clone();
        let c_search_start = Instant::now();
        let (search_best, search_results) =
            self.analyze_macro_greedy_search_with_iter(&seeds, graph, iter_limit, version);
        let c_search_us = c_search_start.elapsed().as_micros() as u64;
        self.macro_greedy_search_stats = normal_macro_greedy_search_stats;

        let mut variant_score = search_best
            .as_ref()
            .map(|source| self.evaluate_candidate(&source.candidate).score)
            .or(best_greedy_eval.map(|eval| eval.score))
            .unwrap_or(self.input.t * self.input.m);

        let true_dp_start = Instant::now();
        let mut mismatch = 0usize;
        let mut fallback = 0usize;
        let mut parent_failure = 0usize;
        let mut unreachable = 0usize;
        let mut completed_failure = 0usize;
        let mut safe_failure = 0usize;

        for source in &search_results {
            let source_score = self.evaluate_candidate(&source.candidate).score;
            let (_candidate, stats) =
                self.evaluate_true_order_dp_source(Some(source), graph, source_score);
            mismatch += usize::from(stats.mismatch);
            fallback += usize::from(stats.fallback);
            parent_failure += usize::from(stats.parent_restore_failed);
            unreachable += usize::from(stats.unreachable);
            completed_failure += usize::from(!stats.completed);
            safe_failure += usize::from(!stats.safe);

            if stats.safe && !stats.mismatch && stats.score < variant_score {
                variant_score = stats.score;
            }
        }
        let true_dp_us = true_dp_start.elapsed().as_micros() as u64;

        let cache_after = self.fixed_macro_cache_stats.borrow().clone();
        let transition_after = self.fixed_macro_transition_matrix_stats.borrow().clone();
        let diff_vs_current = variant_score as isize - baseline_score as isize;
        Rot3SpeedVariantStats {
            score: variant_score,
            diff_vs_current,
            gain_vs_current: baseline_score as isize - variant_score as isize,
            selected: variant_score < baseline_score,
            mismatch,
            fallback,
            parent_failure,
            unreachable,
            completed_failure,
            safe_failure,
            total_us: total_start.elapsed().as_micros() as u64,
            b_eval_us,
            c_build_us,
            c_search_us,
            true_dp_us,
            dijkstra_run_add: cache_after
                .dijkstra_run_count
                .saturating_sub(cache_before.dijkstra_run_count),
            cache_hit_add: cache_after.hit_count.saturating_sub(cache_before.hit_count),
            cache_miss_add: cache_after.miss_count.saturating_sub(cache_before.miss_count),
            transition_build_add: transition_after
                .build_count
                .saturating_sub(transition_before.build_count),
            transition_reuse_add: transition_after
                .reuse_count
                .saturating_sub(transition_before.reuse_count),
        }
    }


    fn analyze_rot3_compress45_candidates(
        &mut self,
        order: &[usize],
        graph: &[Vec<usize>],
        baseline_score: usize,
    ) {
        let enabled = rot3_compress45_analysis_enabled();
        self.rot3_compress45_analysis_stats = Rot3Compress45AnalysisStats {
            enabled,
            baseline_score,
            expanded75_score: baseline_score,
            frequency_score: baseline_score,
            gain_score: baseline_score,
            balanced_score: baseline_score,
            union_score: baseline_score,
            ..Rot3Compress45AnalysisStats::default()
        };
        if !enabled {
            return;
        }

        let total_start = Instant::now();
        let cache_before = self.fixed_macro_cache_stats.borrow().clone();
        let transition_before = self.fixed_macro_transition_matrix_stats.borrow().clone();

        let fixed_entries = fixed_macro_candidates_for_n(self.input.n);
        let existing_names: HashSet<&'static str> =
            fixed_entries.iter().map(|(name, _, _)| *name).collect();

        let mut rot3_entries: Vec<(&'static str, &'static [char], bool)> = Vec::new();
        let mut existing_overlap_count = 0usize;
        let mut seen_rot3 = HashSet::new();
        for &(name, ops, is_new) in rot3_fixed_candidate_entries() {
            if !seen_rot3.insert(name) {
                continue;
            }
            if existing_names.contains(name) {
                existing_overlap_count += 1;
                continue;
            }
            rot3_entries.push((name, ops, is_new));
        }

        let mut expanded_entries: Vec<(&'static str, &'static [char], bool)> =
            Vec::with_capacity(fixed_entries.len() + rot3_entries.len());
        expanded_entries.extend_from_slice(fixed_entries);
        expanded_entries.extend(rot3_entries.iter().copied());

        let frequency_entries =
            build_rot3_compress45_entries(rot3_compress45_names_for_n(self.input.n, "frequency"));
        let gain_entries =
            build_rot3_compress45_entries(rot3_compress45_names_for_n(self.input.n, "gain"));
        let balanced_entries =
            build_rot3_compress45_entries(rot3_compress45_names_for_n(self.input.n, "balanced"));

        let expanded_start = Instant::now();
        let expanded75 = self.run_rot3_compress45_series(&expanded_entries, order, graph, baseline_score);
        let expanded75_us = expanded_start.elapsed().as_micros() as u64;

        let frequency_start = Instant::now();
        let frequency = self.run_rot3_compress45_series(&frequency_entries, order, graph, baseline_score);
        let frequency_us = frequency_start.elapsed().as_micros() as u64;

        let gain_start = Instant::now();
        let gain_series = self.run_rot3_compress45_series(&gain_entries, order, graph, baseline_score);
        let gain_us = gain_start.elapsed().as_micros() as u64;

        let balanced_start = Instant::now();
        let balanced = self.run_rot3_compress45_series(&balanced_entries, order, graph, baseline_score);
        let balanced_us = balanced_start.elapsed().as_micros() as u64;

        let mut union_score = baseline_score;
        let mut best_series = "baseline".to_string();
        for (name, score) in [
            ("expanded75", expanded75.score),
            ("frequency", frequency.score),
            ("gain", gain_series.score),
            ("balanced", balanced.score),
        ] {
            if score < union_score {
                union_score = score;
                best_series = name.to_string();
            }
        }

        let mismatch = expanded75.mismatch + frequency.mismatch + gain_series.mismatch + balanced.mismatch;
        let fallback = expanded75.fallback + frequency.fallback + gain_series.fallback + balanced.fallback;
        let parent_failure = expanded75.parent_failure
            + frequency.parent_failure
            + gain_series.parent_failure
            + balanced.parent_failure;
        let unreachable = expanded75.unreachable
            + frequency.unreachable
            + gain_series.unreachable
            + balanced.unreachable;
        let completed_failure = expanded75.completed_failure
            + frequency.completed_failure
            + gain_series.completed_failure
            + balanced.completed_failure;
        let safe_failure = expanded75.safe_failure
            + frequency.safe_failure
            + gain_series.safe_failure
            + balanced.safe_failure;

        let cache_after = self.fixed_macro_cache_stats.borrow().clone();
        let transition_after = self.fixed_macro_transition_matrix_stats.borrow().clone();

        let small_rot3_count = ROT3_COMPRESS45_SMALL_BALANCED
            .iter()
            .filter(|&&name| seen_rot3.contains(name))
            .count();
        let medium_rot3_count = ROT3_COMPRESS45_MEDIUM_BALANCED
            .iter()
            .filter(|&&name| seen_rot3.contains(name))
            .count();
        let large_rot3_count = ROT3_COMPRESS45_LARGE_BALANCED
            .iter()
            .filter(|&&name| seen_rot3.contains(name))
            .count();

        self.rot3_compress45_analysis_stats = Rot3Compress45AnalysisStats {
            enabled,
            population_count: expanded_entries.len(),
            rot3_count: rot3_entries.len(),
            existing_overlap_count,
            frequency_count: frequency_entries.len(),
            gain_count: gain_entries.len(),
            balanced_count: balanced_entries.len(),
            small_rot3_count,
            medium_rot3_count,
            large_rot3_count,
            small_existing_count: ROT3_COMPRESS45_SMALL_BALANCED.len().saturating_sub(small_rot3_count),
            medium_existing_count: ROT3_COMPRESS45_MEDIUM_BALANCED.len().saturating_sub(medium_rot3_count),
            large_existing_count: ROT3_COMPRESS45_LARGE_BALANCED.len().saturating_sub(large_rot3_count),
            baseline_score,
            expanded75_score: expanded75.score,
            frequency_score: frequency.score,
            gain_score: gain_series.score,
            balanced_score: balanced.score,
            union_score,
            expanded75_gain: baseline_score as isize - expanded75.score as isize,
            frequency_gain: baseline_score as isize - frequency.score as isize,
            gain_gain: baseline_score as isize - gain_series.score as isize,
            balanced_gain: baseline_score as isize - balanced.score as isize,
            union_gain: baseline_score as isize - union_score as isize,
            best_series,
            frequency_selected: frequency.score < baseline_score,
            gain_selected: gain_series.score < baseline_score,
            balanced_selected: balanced.score < baseline_score,
            frequency,
            gain_series,
            balanced,
            mismatch,
            fallback,
            parent_failure,
            unreachable,
            completed_failure,
            safe_failure,
            total_us: total_start.elapsed().as_micros() as u64,
            expanded75_us,
            frequency_us,
            gain_us,
            balanced_us,
            dijkstra_run_add: cache_after
                .dijkstra_run_count
                .saturating_sub(cache_before.dijkstra_run_count),
            cache_hit_add: cache_after.hit_count.saturating_sub(cache_before.hit_count),
            cache_miss_add: cache_after.miss_count.saturating_sub(cache_before.miss_count),
            transition_build_add: transition_after
                .build_count
                .saturating_sub(transition_before.build_count),
            transition_reuse_add: transition_after
                .reuse_count
                .saturating_sub(transition_before.reuse_count),
        };

        eprintln!(
            r#"ROT3_COMPRESS45_ANALYSIS {{"version":"{}","population_count":{},"rot3_count":{},"baseline_score":{},"expanded75_score":{},"frequency_score":{},"gain_score":{},"balanced_score":{},"union_score":{},"union_gain":{},"best_series":"{}","frequency_rot3_count":{},"gain_rot3_count":{},"balanced_rot3_count":{},"total_us":{}}}"#,
            ROT3_COMPRESS45_ANALYSIS_VERSION,
            self.rot3_compress45_analysis_stats.population_count,
            self.rot3_compress45_analysis_stats.rot3_count,
            self.rot3_compress45_analysis_stats.baseline_score,
            self.rot3_compress45_analysis_stats.expanded75_score,
            self.rot3_compress45_analysis_stats.frequency_score,
            self.rot3_compress45_analysis_stats.gain_score,
            self.rot3_compress45_analysis_stats.balanced_score,
            self.rot3_compress45_analysis_stats.union_score,
            self.rot3_compress45_analysis_stats.union_gain,
            self.rot3_compress45_analysis_stats.best_series.as_str(),
            self.rot3_compress45_analysis_stats.frequency.btop6_rot3_count,
            self.rot3_compress45_analysis_stats.gain_series.btop6_rot3_count,
            self.rot3_compress45_analysis_stats.balanced.btop6_rot3_count,
            self.rot3_compress45_analysis_stats.total_us,
        );
    }

    fn analyze_rot3_fixed_c_candidates(
        &mut self,
        order: &[usize],
        graph: &[Vec<usize>],
        baseline_score: usize,
    ) {
        let enabled = rot3_fixed_c_analysis_enabled();
        self.rot3_fixed_c_analysis_stats = Rot3FixedCAnalysisStats {
            enabled,
            b_topk: ROT3_FIXED_C_B_TOP_K,
            baseline_score,
            expanded_score: baseline_score,
            union_score: baseline_score,
            ..Rot3FixedCAnalysisStats::default()
        };
        if !enabled {
            return;
        }

        let total_start = Instant::now();
        let cache_before = self.fixed_macro_cache_stats.borrow().clone();
        let transition_before = self.fixed_macro_transition_matrix_stats.borrow().clone();

        let fixed_entries = fixed_macro_candidates_for_n(self.input.n);
        let existing_names: HashSet<&'static str> =
            fixed_entries.iter().map(|(name, _, _)| *name).collect();

        let mut rot3_entries: Vec<(&'static str, &'static [char], bool)> = Vec::new();
        let mut existing_overlap_count = 0usize;
        let mut seen_rot3 = HashSet::new();
        for &(name, ops, is_new) in rot3_fixed_candidate_entries() {
            if !seen_rot3.insert(name) {
                continue;
            }
            if existing_names.contains(name) {
                existing_overlap_count += 1;
                continue;
            }
            rot3_entries.push((name, ops, is_new));
        }

        let mut combined: Vec<(&'static str, &'static [char], bool)> =
            Vec::with_capacity(fixed_entries.len() + rot3_entries.len());
        combined.extend_from_slice(fixed_entries);
        combined.extend(rot3_entries.iter().copied());

        let b_eval_start = Instant::now();
        let mut b_records: Vec<(usize, usize, &'static str, &'static [char], bool, CandidateEvaluation)> =
            Vec::new();
        for (index, &(name, macro_ops, _)) in combined.iter().enumerate() {
            let candidate = self.build_fixed_macro_candidate(order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            if eval.safe {
                let is_rot3 = index >= fixed_entries.len();
                b_records.push((eval.score, index, name, macro_ops, is_rot3, eval));
            }
        }
        b_records.sort_by_key(|&(score, index, _, _, _, _)| (score, index));
        let b_eval_us = b_eval_start.elapsed().as_micros() as u64;

        let b_top6: Vec<(usize, &'static str, &'static [char], bool, CandidateEvaluation)> =
            b_records
                .iter()
                .take(ROT3_FIXED_C_B_TOP_K)
                .map(|&(_, index, name, ops, is_rot3, eval)| (index, name, ops, is_rot3, eval))
                .collect();

        let btop6_macros = b_top6
            .iter()
            .map(|(_, name, _, _, _)| *name)
            .collect::<Vec<_>>()
            .join("|");
        let btop6_rot3_count = b_top6.iter().filter(|(_, _, _, is_rot3, _)| *is_rot3).count();
        let btop6_rot3_best_rank = b_top6
            .iter()
            .position(|(_, _, _, is_rot3, _)| *is_rot3)
            .map(|rank| rank as isize + 1)
            .unwrap_or(-1);
        let btop6_best_is_rot3 = b_top6.first().map_or(false, |(_, _, _, is_rot3, _)| *is_rot3);
        let btop6_best_macro = b_top6
            .first()
            .map(|(_, name, _, _, _)| (*name).to_string())
            .unwrap_or_default();

        let normal_macro_greedy_stats = self.macro_greedy_stats.clone();
        let normal_macro_greedy_search_stats = self.macro_greedy_search_stats.clone();

        let c_build_start = Instant::now();
        let mut seeds = Vec::with_capacity(b_top6.len());
        let mut best_greedy_eval: Option<CandidateEvaluation> = None;
        let mut best_greedy_candidate: Option<Vec<char>> = None;
        for &(_, name, macro_ops, _, _) in &b_top6 {
            let greedy_order = self.build_macro_greedy_order(macro_ops, graph);
            let candidate = self.build_fixed_macro_candidate(&greedy_order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            if !eval.safe {
                continue;
            }
            seeds.push(MacroGreedySeed {
                name,
                macro_ops,
                order: greedy_order,
                candidate: candidate.clone(),
                eval,
            });
            if best_greedy_eval.as_ref().map_or(true, |current| eval.score < current.score) {
                best_greedy_eval = Some(eval);
                best_greedy_candidate = Some(candidate);
            }
        }
        let _ = best_greedy_candidate;
        let c_build_us = c_build_start.elapsed().as_micros() as u64;

        let c_search_start = Instant::now();
        let (search_best, search_results) = self.analyze_macro_greedy_search(&seeds, graph);
        let c_search_us = c_search_start.elapsed().as_micros() as u64;

        self.macro_greedy_stats = normal_macro_greedy_stats;
        self.macro_greedy_search_stats = normal_macro_greedy_search_stats;

        let c_best_score_before_true_dp = search_best
            .as_ref()
            .map(|source| self.evaluate_candidate(&source.candidate).score)
            .or(best_greedy_eval.map(|eval| eval.score))
            .unwrap_or(self.input.t * self.input.m);
        let mut expanded_score = c_best_score_before_true_dp;
        let mut c_best_macro = search_best
            .as_ref()
            .map(|source| source.macro_name.to_string())
            .unwrap_or_default();
        let mut c_best_b_rank = search_best
            .as_ref()
            .and_then(|source| b_top6.iter().position(|(_, name, _, _, _)| *name == source.macro_name))
            .map(|rank| rank as isize + 1)
            .unwrap_or(-1);
        let c_best_is_rot3 = search_best
            .as_ref()
            .and_then(|source| b_top6.iter().find(|(_, name, _, _, _)| *name == source.macro_name))
            .map(|(_, _, _, is_rot3, _)| *is_rot3)
            .unwrap_or(false);

        let true_dp_start = Instant::now();
        let mut true_dp_score = c_best_score_before_true_dp;
        let mut true_dp_selected = false;
        let mut true_dp_best_macro = c_best_macro.clone();
        let mut true_dp_best_b_rank = c_best_b_rank;

        let mut mismatch = 0usize;
        let mut fallback = 0usize;
        let mut parent_failure = 0usize;
        let mut unreachable = 0usize;
        let mut completed_failure = 0usize;
        let mut safe_failure = 0usize;

        for source in &search_results {
            let source_score = self.evaluate_candidate(&source.candidate).score;
            let (_candidate, stats) =
                self.evaluate_true_order_dp_source(Some(source), graph, source_score);
            mismatch += usize::from(stats.mismatch);
            fallback += usize::from(stats.fallback);
            parent_failure += usize::from(stats.parent_restore_failed);
            unreachable += usize::from(stats.unreachable);
            completed_failure += usize::from(!stats.completed);
            safe_failure += usize::from(!stats.safe);

            if stats.safe && !stats.mismatch && stats.score < true_dp_score {
                true_dp_score = stats.score;
                true_dp_selected = true;
                true_dp_best_macro = source.macro_name.to_string();
                true_dp_best_b_rank = b_top6
                    .iter()
                    .position(|(_, name, _, _, _)| *name == source.macro_name)
                    .map(|rank| rank as isize + 1)
                    .unwrap_or(-1);
            }
        }
        let true_dp_us = true_dp_start.elapsed().as_micros() as u64;

        if true_dp_score < expanded_score {
            expanded_score = true_dp_score;
            c_best_macro = true_dp_best_macro;
            c_best_b_rank = true_dp_best_b_rank;
        }

        let expanded_selected = expanded_score < baseline_score;
        let union_score = baseline_score.min(expanded_score);
        let selected = union_score < baseline_score;
        let cache_after = self.fixed_macro_cache_stats.borrow().clone();
        let transition_after = self.fixed_macro_transition_matrix_stats.borrow().clone();

        let c_final_is_rot3 = b_top6
            .iter()
            .find(|(_, name, _, _, _)| *name == c_best_macro.as_str())
            .map(|(_, _, _, is_rot3, _)| *is_rot3)
            .unwrap_or(c_best_is_rot3);

        self.rot3_fixed_c_analysis_stats = Rot3FixedCAnalysisStats {
            enabled,
            fixed_candidate_count: rot3_entries.len(),
            existing_overlap_count,
            total_candidate_count: combined.len(),
            b_topk: ROT3_FIXED_C_B_TOP_K,
            baseline_score,
            expanded_score,
            union_score,
            gain: baseline_score as isize - union_score as isize,
            expanded_diff: expanded_score as isize - baseline_score as isize,
            selected,
            expanded_selected,
            btop6_rot3_count,
            btop6_existing_count: b_top6.len().saturating_sub(btop6_rot3_count),
            btop6_rot3_best_rank,
            btop6_best_is_rot3,
            btop6_best_macro,
            btop6_macros,
            c_candidate_count: search_results.len(),
            c_best_is_rot3: c_final_is_rot3,
            c_best_macro,
            c_best_b_rank,
            c_score_before_true_dp: c_best_score_before_true_dp,
            true_dp_score,
            true_dp_gain: c_best_score_before_true_dp as isize - true_dp_score as isize,
            true_dp_selected,
            mismatch,
            fallback,
            parent_failure,
            unreachable,
            completed_failure,
            safe_failure,
            total_us: total_start.elapsed().as_micros() as u64,
            b_eval_us,
            c_build_us,
            c_search_us,
            true_dp_us,
            dijkstra_run_add: cache_after
                .dijkstra_run_count
                .saturating_sub(cache_before.dijkstra_run_count),
            cache_hit_add: cache_after.hit_count.saturating_sub(cache_before.hit_count),
            cache_miss_add: cache_after.miss_count.saturating_sub(cache_before.miss_count),
            transition_build_add: transition_after
                .build_count
                .saturating_sub(transition_before.build_count),
            transition_reuse_add: transition_after
                .reuse_count
                .saturating_sub(transition_before.reuse_count),
        };

        eprintln!(
            r#"ROT3_FIXED_C_ANALYSIS {{"version":"{}","fixed_candidate_count":{},"existing_overlap_count":{},"total_candidate_count":{},"btop6_macros":"{}","btop6_rot3_count":{},"baseline_score":{},"expanded_score":{},"union_score":{},"gain":{},"c_best_macro":"{}","c_best_is_rot3":{},"true_dp_selected":{},"total_us":{}}}"#,
            ROT3_FIXED_C_ANALYSIS_VERSION,
            self.rot3_fixed_c_analysis_stats.fixed_candidate_count,
            self.rot3_fixed_c_analysis_stats.existing_overlap_count,
            self.rot3_fixed_c_analysis_stats.total_candidate_count,
            self.rot3_fixed_c_analysis_stats.btop6_macros.as_str(),
            self.rot3_fixed_c_analysis_stats.btop6_rot3_count,
            self.rot3_fixed_c_analysis_stats.baseline_score,
            self.rot3_fixed_c_analysis_stats.expanded_score,
            self.rot3_fixed_c_analysis_stats.union_score,
            self.rot3_fixed_c_analysis_stats.gain,
            self.rot3_fixed_c_analysis_stats.c_best_macro.as_str(),
            self.rot3_fixed_c_analysis_stats.c_best_is_rot3,
            self.rot3_fixed_c_analysis_stats.true_dp_selected,
            self.rot3_fixed_c_analysis_stats.total_us,
        );
    }

    fn compute_wall_feature_stats(&self, graph: &[Vec<usize>]) -> WallFeatureStats {
        let n = self.input.n;
        let cell_count = n * n;
        let horizontal_wall_count: usize = self
            .input
            .h
            .iter()
            .map(|row| row.bytes().filter(|&c| c == b'1').count())
            .sum();
        let vertical_wall_count: usize = self
            .input
            .v
            .iter()
            .map(|row| row.bytes().filter(|&c| c == b'1').count())
            .sum();
        let wall_count = horizontal_wall_count + vertical_wall_count;
        let possible_wall_count = 2 * n * (n - 1);
        let wall_density_x10000 = if possible_wall_count == 0 {
            0
        } else {
            wall_count * 10000 / possible_wall_count
        };

        let h: Vec<Vec<u8>> = self.input.h.iter().map(|row| row.as_bytes().to_vec()).collect();
        let v: Vec<Vec<u8>> = self.input.v.iter().map(|row| row.as_bytes().to_vec()).collect();
        let mut stats = WallFeatureStats {
            horizontal_wall_count,
            vertical_wall_count,
            wall_count,
            possible_wall_count,
            wall_density_x10000,
            ..WallFeatureStats::default()
        };

        for id in 0..cell_count {
            let i = id / n;
            let j = id % n;
            let up_open = i > 0 && h[i - 1][j] == b'0';
            let down_open = i + 1 < n && h[i][j] == b'0';
            let left_open = j > 0 && v[i][j - 1] == b'0';
            let right_open = j + 1 < n && v[i][j] == b'0';
            let degree = graph[id].len();
            match degree {
                0 => stats.degree0_cell_count += 1,
                1 => stats.degree1_cell_count += 1,
                2 => stats.degree2_cell_count += 1,
                3 => stats.degree3_cell_count += 1,
                4 => stats.degree4_cell_count += 1,
                _ => {}
            }
            stats.open_edge_count += degree;
            if degree == 1 {
                stats.dead_end_count += 1;
            }
            if degree == 2 {
                stats.corridor_cell_count += 1;
                if (up_open && down_open) || (left_open && right_open) {
                    stats.straight_corridor_cell_count += 1;
                } else {
                    stats.corner_cell_count += 1;
                }
            }
        }
        stats.open_edge_count /= 2;
        stats
    }

    fn analyze_rot3_macro_sa_candidates(&mut self, order: &[usize], graph: &[Vec<usize>]) {
        let enabled = rot3_macro_sa_analysis_enabled();
        self.rot3_macro_sa_analysis_stats = Rot3MacroSaAnalysisStats {
            enabled,
            eval_limit: ROT3_SA_EVAL_LIMIT,
            restart_count: ROT3_SA_RESTARTS,
            iter_per_restart: ROT3_SA_ITER_PER_RESTART,
            archive_limit: ROT3_SA_ARCHIVE_LIMIT,
            ..Rot3MacroSaAnalysisStats::default()
        };
        if !enabled {
            return;
        }

        let total_start = Instant::now();
        let cache_before = self.fixed_macro_cache_stats.borrow().clone();
        let existing_names: HashSet<String> = fixed_macro_candidates_for_n(self.input.n)
            .iter()
            .map(|(name, _, _)| (*name).to_string())
            .collect();

        let fixed_macro_candidates = fixed_macro_candidates_for_n(self.input.n);
        let mut existing_records = Vec::new();
        for record in &self.fixed_macro_candidate_analysis_records {
            existing_records.push(Rot3ExistingEvalRecord {
                macro_index: record.macro_index,
                name: record.macro_name,
                safe: record.safe,
                score: record.score,
            });
        }
        if existing_records.is_empty() {
            for (macro_index, &(name, macro_ops, _)) in fixed_macro_candidates.iter().enumerate() {
                let answer = self.build_fixed_macro_candidate(order, macro_ops, graph);
                let eval = self.evaluate_candidate(&answer);
                existing_records.push(Rot3ExistingEvalRecord {
                    macro_index,
                    name,
                    safe: eval.safe,
                    score: eval.score,
                });
            }
        }
        let safe_existing: Vec<&Rot3ExistingEvalRecord> =
            existing_records.iter().filter(|record| record.safe).collect();
        let mut sorted_existing = safe_existing.clone();
        sorted_existing.sort_by_key(|record| (record.score, record.macro_index));
        let balanced45_best_score = sorted_existing
            .first()
            .map(|record| record.score)
            .unwrap_or(self.input.t * self.input.m);
        let balanced45_best_macro = sorted_existing
            .first()
            .map(|record| record.name.to_string())
            .unwrap_or_default();
        let balanced45_top_macros = sorted_existing
            .iter()
            .take(ROT3_SA_TOP_LOG_COUNT)
            .map(|record| record.name.to_string())
            .collect::<Vec<_>>()
            .join("|");
        let balanced45_top_scores = sorted_existing
            .iter()
            .take(ROT3_SA_TOP_LOG_COUNT)
            .map(|record| record.score.to_string())
            .collect::<Vec<_>>()
            .join("|");
        let existing_5th_score = sorted_existing.get(4).map(|record| record.score).unwrap_or(0);
        let existing_6th_score = sorted_existing.get(5).map(|record| record.score).unwrap_or(0);
        let wall_features = self.compute_wall_feature_stats(graph);

        let mut rng = StdRng::seed_from_u64(
            ROT3_SA_SEED
                ^ ((self.input.n as u64) << 40)
                ^ ((self.input.m as u64) << 24)
                ^ (self.input.t as u64),
        );
        let mut evaluated: HashMap<String, Rot3MacroEvalRecord> = HashMap::new();
        let mut archive: Vec<Rot3SaArchiveEntry> = Vec::new();
        let mut candidate_serial = 0usize;
        let mut eval_us = 0u64;
        let mut accept_count = 0usize;
        let mut improve_count = 0usize;
        let mut best_update_count = 0usize;
        let mut best_score_seen = usize::MAX;

        let mut evaluate_state = |solver: &mut Solver,
                                  state: &Rot3MacroState,
                                  evaluated: &mut HashMap<String, Rot3MacroEvalRecord>,
                                  archive: &mut Vec<Rot3SaArchiveEntry>,
                                  candidate_serial: &mut usize,
                                  eval_us: &mut u64|
         -> Option<Rot3MacroEvalRecord> {
            let candidate = solver.rot3_candidate_from_state(state, *candidate_serial)?;
            if existing_names.contains(&candidate.name) {
                return None;
            }
            if let Some(record) = evaluated.get(&candidate.name) {
                return Some(record.clone());
            }
            if evaluated.len() >= ROT3_SA_EVAL_LIMIT {
                return None;
            }
            *candidate_serial += 1;
            let start = Instant::now();
            let answer = solver.build_fixed_macro_candidate(order, &candidate.ops, graph);
            let eval = solver.evaluate_candidate(&answer);
            *eval_us += start.elapsed().as_micros() as u64;
            let record = Rot3MacroEvalRecord {
                candidate,
                safe: eval.safe,
                score: eval.score,
                completed: eval.completed,
                a: eval.a,
                expanded: eval.expanded,
                slack: eval.slack,
            };
            if record.safe {
                if record.score < best_score_seen {
                    best_score_seen = record.score;
                    best_update_count += 1;
                }
                let existing_better_count = safe_existing
                    .iter()
                    .filter(|existing| existing.score <= record.score)
                    .count();
                let rank_against_existing = existing_better_count as isize + 1;
                archive.push(Rot3SaArchiveEntry {
                    best_gain_vs_balanced45_best: balanced45_best_score as isize
                        - record.score as isize,
                    best_rank_against_existing: rank_against_existing,
                    best_beats_existing_best: record.score < balanced45_best_score,
                    best_enters_top5: rank_against_existing as usize <= 5,
                    best_enters_top6: rank_against_existing as usize <= 6,
                    record: record.clone(),
                });
                archive.sort_by_key(|entry| {
                    (entry.record.score, entry.record.candidate.name.clone())
                });
                if archive.len() > ROT3_SA_ARCHIVE_LIMIT {
                    archive.truncate(ROT3_SA_ARCHIVE_LIMIT);
                }
            }
            evaluated.insert(record.candidate.name.clone(), record.clone());
            Some(record)
        };

        let promising_states: Vec<Rot3MacroState> = ROT3_SA_PROMISING_MACROS
            .iter()
            .filter_map(|name| self.parse_rot3_macro_state(name))
            .collect();

        'outer: for restart in 0..ROT3_SA_RESTARTS {
            if evaluated.len() >= ROT3_SA_EVAL_LIMIT {
                break;
            }
            let mut current_state = if restart < promising_states.len() {
                promising_states[restart].clone()
            } else if !promising_states.is_empty() && rng.gen_bool(0.35) {
                let base = promising_states[rng.gen_range(0..promising_states.len())].clone();
                self.perturb_rot3_macro_state(&base, &mut rng)
            } else {
                self.random_rot3_macro_state(&mut rng)
            };
            let mut current_record = match evaluate_state(
                self,
                &current_state,
                &mut evaluated,
                &mut archive,
                &mut candidate_serial,
                &mut eval_us,
            ) {
                Some(record) => record,
                None => continue,
            };

            for iter in 0..ROT3_SA_ITER_PER_RESTART {
                if evaluated.len() >= ROT3_SA_EVAL_LIMIT {
                    break 'outer;
                }
                let next_state = self.perturb_rot3_macro_state(&current_state, &mut rng);
                let next_record = match evaluate_state(
                    self,
                    &next_state,
                    &mut evaluated,
                    &mut archive,
                    &mut candidate_serial,
                    &mut eval_us,
                ) {
                    Some(record) => record,
                    None => continue,
                };
                let progress = if ROT3_SA_ITER_PER_RESTART <= 1 {
                    1.0
                } else {
                    iter as f64 / (ROT3_SA_ITER_PER_RESTART - 1) as f64
                };
                let temp = ROT3_SA_START_TEMP
                    + (ROT3_SA_END_TEMP - ROT3_SA_START_TEMP) * progress;
                let delta = next_record.score as isize - current_record.score as isize;
                let accept = if delta <= 0 {
                    true
                } else {
                    let prob = (-(delta as f64) / temp.max(1e-9)).exp().min(1.0);
                    rng.gen_bool(prob)
                };
                if accept {
                    accept_count += 1;
                    if next_record.score < current_record.score {
                        improve_count += 1;
                    }
                    current_state = next_state;
                    current_record = next_record;
                }
            }
        }

        archive.sort_by_key(|entry| (entry.record.score, entry.record.candidate.name.clone()));
        if archive.len() > ROT3_SA_ARCHIVE_LIMIT {
            archive.truncate(ROT3_SA_ARCHIVE_LIMIT);
        }

        let cache_after = self.fixed_macro_cache_stats.borrow().clone();
        let mut stats = Rot3MacroSaAnalysisStats {
            enabled,
            eval_limit: ROT3_SA_EVAL_LIMIT,
            restart_count: ROT3_SA_RESTARTS,
            iter_per_restart: ROT3_SA_ITER_PER_RESTART,
            archive_limit: ROT3_SA_ARCHIVE_LIMIT,
            candidate_evaluated: evaluated.len(),
            archive_size: archive.len(),
            balanced45_best_score,
            balanced45_best_macro,
            balanced45_top_macros,
            balanced45_top_scores,
            wall: wall_features,
            current_macro_c_topk: MACRO_UNION_TOP_K,
            accept_count,
            improve_count,
            best_update_count,
            total_us: total_start.elapsed().as_micros() as u64,
            eval_us,
            dijkstra_run_add: cache_after
                .dijkstra_run_count
                .saturating_sub(cache_before.dijkstra_run_count),
            cache_hit_add: cache_after.hit_count.saturating_sub(cache_before.hit_count),
            cache_miss_add: cache_after.miss_count.saturating_sub(cache_before.miss_count),
            ..Rot3MacroSaAnalysisStats::default()
        };

        stats.top5_count = archive.iter().filter(|entry| entry.best_enters_top5).count();
        stats.top6_count = archive.iter().filter(|entry| entry.best_enters_top6).count();
        stats.top10_count = archive
            .iter()
            .filter(|entry| entry.best_rank_against_existing > 0 && entry.best_rank_against_existing <= 10)
            .count();

        for (rank, entry) in archive.iter().take(ROT3_MACRO_TOP_OUTPUT_COUNT).enumerate() {
            let name = entry.record.candidate.name.clone();
            match rank {
                0 => stats.top1_macro = name,
                1 => stats.top2_macro = name,
                2 => stats.top3_macro = name,
                3 => stats.top4_macro = name,
                4 => stats.top5_macro = name,
                5 => stats.top6_macro = name,
                _ => {}
            }
        }
        let top_entries: Vec<&Rot3SaArchiveEntry> = archive.iter().take(ROT3_SA_TOP_LOG_COUNT).collect();
        stats.top_macros = top_entries
            .iter()
            .map(|entry| entry.record.candidate.name.clone())
            .collect::<Vec<_>>()
            .join("|");
        stats.top_scores = top_entries
            .iter()
            .map(|entry| entry.record.score.to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top_ranks = top_entries
            .iter()
            .map(|entry| entry.best_rank_against_existing.to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top_gains_vs_balanced45_best = top_entries
            .iter()
            .map(|entry| entry.best_gain_vs_balanced45_best.to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top_rotation_patterns = top_entries
            .iter()
            .map(|entry| entry.record.candidate.rotation_pattern.clone())
            .collect::<Vec<_>>()
            .join("|");
        stats.top_total_lens = top_entries
            .iter()
            .map(|entry| entry.record.candidate.total_len.to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top_f_totals = top_entries
            .iter()
            .map(|entry| entry.record.candidate.f_total.to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top_prefix_fs = top_entries
            .iter()
            .map(|entry| entry.record.candidate.prefix_f.to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top_middle_f1s = top_entries
            .iter()
            .map(|entry| entry.record.candidate.middle_f1.to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top_middle_f2s = top_entries
            .iter()
            .map(|entry| entry.record.candidate.middle_f2.to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top_suffix_fs = top_entries
            .iter()
            .map(|entry| entry.record.candidate.suffix_f.to_string())
            .collect::<Vec<_>>()
            .join("|");

        if let Some(best) = archive.first() {
            let candidate = &best.record.candidate;
            stats.best_macro = candidate.name.clone();
            stats.best_score = best.record.score;
            stats.best_gain_vs_balanced45_best = best.best_gain_vs_balanced45_best;
            stats.best_rank_against_existing = best.best_rank_against_existing;
            stats.best_beats_existing_best = best.best_beats_existing_best;
            stats.best_enters_top5 = best.best_enters_top5;
            stats.best_enters_top6 = best.best_enters_top6;
            stats.best_margin_to_existing_best = stats.balanced45_best_score as isize - stats.best_score as isize;
            stats.best_margin_to_existing_5th = if existing_5th_score == 0 { 0 } else { existing_5th_score as isize - stats.best_score as isize };
            stats.best_margin_to_existing_6th = if existing_6th_score == 0 { 0 } else { existing_6th_score as isize - stats.best_score as isize };
            stats.best_rotation_pattern = candidate.rotation_pattern.clone();
            stats.best_total_len = candidate.total_len;
            stats.best_f_total = candidate.f_total;
            stats.best_prefix_f = candidate.prefix_f;
            stats.best_middle_f1 = candidate.middle_f1;
            stats.best_middle_f2 = candidate.middle_f2;
            stats.best_suffix_f = candidate.suffix_f;
        } else {
            stats.best_rank_against_existing = -1;
        }

        eprintln!(
            r#"ROT3_SA_ANALYSIS {{"version":"{}","eval_limit":{},"restart_count":{},"iter_per_restart":{},"candidate_evaluated":{},"archive_size":{},"top_macros":"{}","top_scores":"{}","top_ranks":"{}","top_gains_vs_balanced45_best":"{}","balanced45_best_score":{},"balanced45_best_macro":"{}","balanced45_top_macros":"{}","balanced45_top_scores":"{}","rot3_sa_best_macro":"{}","rot3_sa_best_score":{},"rot3_sa_best_rank_against_existing":{},"rot3_sa_best_gain_vs_balanced45_best":{},"rot3_sa_best_enters_top5":{},"rot3_sa_best_enters_top6":{},"rot3_sa_top5_count":{},"rot3_sa_top6_count":{},"rot3_sa_top10_count":{},"feature_wall_count":{},"feature_wall_density":{},"feature_corner_count":{},"feature_dead_end_count":{},"rot3_sa_total_us":{},"rot3_sa_eval_us":{},"rot3_sa_dijkstra_run_add":{}}}"#,
            ROT3_MACRO_SA_ANALYSIS_VERSION,
            stats.eval_limit,
            stats.restart_count,
            stats.iter_per_restart,
            stats.candidate_evaluated,
            stats.archive_size,
            stats.top_macros.as_str(),
            stats.top_scores.as_str(),
            stats.top_ranks.as_str(),
            stats.top_gains_vs_balanced45_best.as_str(),
            stats.balanced45_best_score,
            stats.balanced45_best_macro.as_str(),
            stats.balanced45_top_macros.as_str(),
            stats.balanced45_top_scores.as_str(),
            stats.best_macro.as_str(),
            stats.best_score,
            stats.best_rank_against_existing,
            stats.best_gain_vs_balanced45_best,
            stats.best_enters_top5,
            stats.best_enters_top6,
            stats.top5_count,
            stats.top6_count,
            stats.top10_count,
            stats.wall.wall_count,
            if stats.wall.possible_wall_count == 0 { 0.0 } else { stats.wall.wall_count as f64 / stats.wall.possible_wall_count as f64 },
            stats.wall.corner_cell_count,
            stats.wall.dead_end_count,
            stats.total_us,
            stats.eval_us,
            stats.dijkstra_run_add,
        );

        self.rot3_macro_sa_analysis_stats = stats;
    }

    fn analyze_rot3_macro_candidates(&mut self, order: &[usize], graph: &[Vec<usize>]) {
        let enabled = rot3_macro_analysis_enabled();
        self.rot3_macro_analysis_stats = Rot3MacroAnalysisStats {
            enabled,
            ..Rot3MacroAnalysisStats::default()
        };
        if !enabled {
            return;
        }

        let total_start = Instant::now();
        let enum_start = Instant::now();
        let (raw_count, duplicate_count, existing_overlap_count, candidates) =
            self.generate_rot3_macro_candidates();
        let enum_us = enum_start.elapsed().as_micros() as u64;

        let cache_before = self.fixed_macro_cache_stats.borrow().clone();
        let eval_start = Instant::now();

        let mut rot3_records = Vec::with_capacity(candidates.len());
        for candidate in candidates {
            let answer = self.build_fixed_macro_candidate(order, &candidate.ops, graph);
            let eval = self.evaluate_candidate(&answer);
            rot3_records.push(Rot3MacroEvalRecord {
                candidate,
                safe: eval.safe,
                score: eval.score,
                completed: eval.completed,
                a: eval.a,
                expanded: eval.expanded,
                slack: eval.slack,
            });
        }
        let eval_us = eval_start.elapsed().as_micros() as u64;
        let cache_after = self.fixed_macro_cache_stats.borrow().clone();

        let fixed_macro_candidates = fixed_macro_candidates_for_n(self.input.n);
        let mut existing_records = Vec::new();
        for record in &self.fixed_macro_candidate_analysis_records {
            existing_records.push(Rot3ExistingEvalRecord {
                macro_index: record.macro_index,
                name: record.macro_name,
                safe: record.safe,
                score: record.score,
            });
        }
        if existing_records.is_empty() {
            for (macro_index, &(name, macro_ops, _)) in fixed_macro_candidates.iter().enumerate() {
                let answer = self.build_fixed_macro_candidate(order, macro_ops, graph);
                let eval = self.evaluate_candidate(&answer);
                existing_records.push(Rot3ExistingEvalRecord {
                    macro_index,
                    name,
                    safe: eval.safe,
                    score: eval.score,
                });
            }
        }

        let mut safe_rot3_indices: Vec<usize> = rot3_records
            .iter()
            .enumerate()
            .filter(|(_, record)| record.safe)
            .map(|(index, _)| index)
            .collect();
        safe_rot3_indices.sort_by_key(|&index| {
            (
                rot3_records[index].score,
                rot3_records[index].candidate.candidate_index,
            )
        });

        let safe_existing: Vec<&Rot3ExistingEvalRecord> =
            existing_records.iter().filter(|record| record.safe).collect();
        let balanced45_best_score = safe_existing
            .iter()
            .map(|record| record.score)
            .min()
            .unwrap_or(self.input.t * self.input.m);
        let existing_top6_names: HashSet<&'static str> = self
            .fixed_macro_analysis
            .ranked_names
            .iter()
            .copied()
            .take(MACRO_UNION_TOP_K)
            .collect();

        let mut union_entries: Vec<(usize, usize, usize, usize)> = Vec::new();
        // source: 0=existing, 1=rot3. Existing wins exact ties to keep the current B tie-break.
        for record in &existing_records {
            if record.safe {
                union_entries.push((record.score, 0, record.macro_index, record.macro_index));
            }
        }
        for (record_index, record) in rot3_records.iter().enumerate() {
            if record.safe {
                union_entries.push((
                    record.score,
                    1,
                    record.candidate.candidate_index,
                    record_index,
                ));
            }
        }
        union_entries.sort_by_key(|&(score, source, candidate_index, _)| {
            (score, source, candidate_index)
        });

        let mut top6_count = 0usize;
        let mut existing_top6_overlap = 0usize;
        let mut top6_min_rank: isize = -1;
        for (rank0, &(_, source, _, record_index)) in union_entries.iter().enumerate() {
            if rank0 >= MACRO_UNION_TOP_K {
                break;
            }
            if source == 1 {
                top6_count += 1;
                if top6_min_rank < 0 {
                    top6_min_rank = rank0 as isize + 1;
                }
            } else {
                let name = existing_records[record_index].name;
                if existing_top6_names.contains(name) {
                    existing_top6_overlap += 1;
                }
            }
        }

        let mut stats = Rot3MacroAnalysisStats {
            enabled,
            candidate_count_raw: raw_count,
            candidate_count_unique: raw_count.saturating_sub(duplicate_count),
            candidate_count_after_filter: rot3_records.len(),
            duplicate_count,
            existing_overlap_count,
            balanced45_best_score,
            top6_count,
            existing_top6_overlap,
            top6_min_rank,
            enum_us,
            eval_us,
            total_us: total_start.elapsed().as_micros() as u64,
            dijkstra_run_add: cache_after
                .dijkstra_run_count
                .saturating_sub(cache_before.dijkstra_run_count),
            cache_hit_add: cache_after.hit_count.saturating_sub(cache_before.hit_count),
            cache_miss_add: cache_after.miss_count.saturating_sub(cache_before.miss_count),
            ..Rot3MacroAnalysisStats::default()
        };

        for (rank, &record_index) in safe_rot3_indices
            .iter()
            .take(ROT3_MACRO_TOP_OUTPUT_COUNT)
            .enumerate()
        {
            let name = rot3_records[record_index].candidate.name.clone();
            match rank {
                0 => stats.top1_macro = name,
                1 => stats.top2_macro = name,
                2 => stats.top3_macro = name,
                3 => stats.top4_macro = name,
                4 => stats.top5_macro = name,
                5 => stats.top6_macro = name,
                _ => {}
            }
        }

        if let Some(&best_index) = safe_rot3_indices.first() {
            let best = &rot3_records[best_index];
            let existing_better_count = safe_existing
                .iter()
                .filter(|record| record.score <= best.score)
                .count();
            let best_rank_against_existing = existing_better_count + 1;
            stats.best_macro = best.candidate.name.clone();
            stats.best_score = best.score;
            stats.best_rank_against_existing = best_rank_against_existing as isize;
            stats.best_beats_existing_best = best.score < balanced45_best_score;
            stats.best_enters_top6 = best_rank_against_existing <= MACRO_UNION_TOP_K;
            stats.best_gain_vs_balanced45_best =
                balanced45_best_score as isize - best.score as isize;
            stats.best_rotation_pattern = best.candidate.rotation_pattern.clone();
            stats.best_total_len = best.candidate.total_len;
            stats.best_f_total = best.candidate.f_total;
            stats.best_prefix_f = best.candidate.prefix_f;
            stats.best_suffix_f = best.candidate.suffix_f;
            stats.best_middle_f1 = best.candidate.middle_f1;
            stats.best_middle_f2 = best.candidate.middle_f2;
        } else {
            stats.best_rank_against_existing = -1;
            stats.top6_min_rank = -1;
        }

        eprintln!(
            r#"ROT3_MACRO_ANALYSIS {{"version":"{}","candidate_count_raw":{},"candidate_count_unique":{},"candidate_count_after_filter":{},"existing_overlap_count":{},"top1_macro":"{}","top2_macro":"{}","top3_macro":"{}","top4_macro":"{}","top5_macro":"{}","top6_macro":"{}","balanced45_best_score":{},"rot3_best_score":{},"rot3_best_rank_against_existing":{},"rot3_top6_count":{},"rot3_existing_top6_overlap":{},"rot3_total_us":{}}}"#,
            ROT3_MACRO_ANALYSIS_VERSION,
            stats.candidate_count_raw,
            stats.candidate_count_unique,
            stats.candidate_count_after_filter,
            stats.existing_overlap_count,
            stats.top1_macro.as_str(),
            stats.top2_macro.as_str(),
            stats.top3_macro.as_str(),
            stats.top4_macro.as_str(),
            stats.top5_macro.as_str(),
            stats.top6_macro.as_str(),
            stats.balanced45_best_score,
            stats.best_score,
            stats.best_rank_against_existing,
            stats.top6_count,
            stats.existing_top6_overlap,
            stats.total_us,
        );

        self.rot3_macro_analysis_stats = stats;
    }


    fn analyze_fixed_macro_candidates(&mut self, order: &[usize], graph: &[Vec<usize>]) -> Option<Vec<char>> {
        let current_eval = self.evaluate_candidate(&self.answer);
        let fixed_macro_candidates = fixed_macro_candidates_for_n(self.input.n);
        let mut best = FixedMacroAnalysis {
            candidate_count: fixed_macro_candidates.len(),
            ..FixedMacroAnalysis::default()
        };
        let mut best_candidate: Option<Vec<char>> = None;
        let mut ranked = Vec::new();
        let mut analysis_records = Vec::with_capacity(fixed_macro_candidates.len());

        for (candidate_index, &(name, macro_ops, is_new_candidate)) in
            fixed_macro_candidates.iter().enumerate()
        {
            let candidate = self.build_fixed_macro_candidate(order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            analysis_records.push(FixedMacroCandidateAnalysisRecord {
                macro_index: candidate_index,
                macro_name: name,
                safe: eval.safe,
                score: eval.score,
                completed: eval.completed,
                a: eval.a,
                expanded: eval.expanded,
                slack: eval.slack,
                rank: 0,
            });
            if !eval.safe {
                continue;
            }
            ranked.push((eval.score, candidate_index, name));

            if best.best_name.is_empty() || eval.score < best.best_score {
                best.best_name = name.to_string();
                best.best_score = eval.score;
                best.best_a = eval.a;
                best.best_expanded = eval.expanded;
                best.best_completed = eval.completed;
                best.best_slack = eval.slack;
                best.best_use_count = candidate.iter().filter(|&&op| op == 'P').count();
                best.best_def_len = macro_ops.len();
                best.best_is_new_candidate = is_new_candidate;
                best_candidate = Some(candidate);
            }
        }

        ranked.sort_by_key(|&(score, candidate_index, _)| (score, candidate_index));
        for (rank, &(_, candidate_index, _)) in ranked.iter().enumerate() {
            analysis_records[candidate_index].rank = rank + 1;
        }
        best.ranked_names = ranked.into_iter().map(|(_, _, name)| name).collect();
        if !best.best_name.is_empty() {
            best.gain_vs_current = current_eval.score as isize - best.best_score as isize;
        }
        self.fixed_macro_candidate_analysis_records = analysis_records;
        self.fixed_macro_analysis = best;
        best_candidate
    }




    fn analyze_macro_greedy_candidates(
        &mut self,
        reference_order: &[usize],
        graph: &[Vec<usize>],
        candidate_names: &[&'static str],
        candidate_set_version: &str,
    ) -> (Option<Vec<char>>, Vec<MacroGreedySeed>) {
        self.macro_greedy_stats = MacroGreedyStats {
            enabled: ENABLE_MACRO_GREEDY_ORDER,
            candidate_count: candidate_names.len(),
            candidate_set_version: candidate_set_version.to_string(),
            ..MacroGreedyStats::default()
        };

        if !ENABLE_MACRO_GREEDY_ORDER {
            return (None, Vec::new());
        }

        let mut seeds = Vec::new();
        let mut best_candidate: Option<Vec<char>> = None;
        let mut best_order = Vec::new();
        let mut best_eval: Option<CandidateEvaluation> = None;
        let mut best_name = "";
        let mut best_macro_len = 0usize;

        for &target_name in candidate_names {
            let Some(&(name, macro_ops, _)) = fixed_macro_candidates_for_n(self.input.n)
                .iter()
                .find(|&&(name, _, _)| name == target_name)
            else {
                continue;
            };

            let order = self.build_macro_greedy_order(macro_ops, graph);
            let candidate = self.build_fixed_macro_candidate(&order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            if !eval.safe {
                continue;
            }

            seeds.push(MacroGreedySeed {
                name,
                macro_ops,
                order: order.clone(),
                candidate: candidate.clone(),
                eval,
            });

            if best_eval.as_ref().map_or(true, |current| eval.score < current.score) {
                best_name = name;
                best_macro_len = macro_ops.len();
                best_order = order;
                best_eval = Some(eval);
                best_candidate = Some(candidate);
            }
        }

        if let (Some(candidate), Some(eval)) = (best_candidate.as_ref(), best_eval) {
            let order_same_position_count = reference_order
                .iter()
                .zip(best_order.iter())
                .filter(|(a, b)| a == b)
                .count();
            self.macro_greedy_stats.best_macro = best_name.to_string();
            self.macro_greedy_stats.score = eval.score;
            self.macro_greedy_stats.completed = eval.completed;
            self.macro_greedy_stats.a = eval.a;
            self.macro_greedy_stats.expanded = eval.expanded;
            self.macro_greedy_stats.slack = eval.slack;
            self.macro_greedy_stats.order_same_position_count = order_same_position_count;
            self.macro_greedy_stats.order_diff_count = reference_order.len() - order_same_position_count;
            self.macro_greedy_stats.best_macro_use_count =
                candidate.iter().filter(|&&op| op == 'P').count();
            self.macro_greedy_stats.best_macro_def_len = best_macro_len;
        }

        (best_candidate, seeds)
    }

    fn analyze_macro_greedy_search(
        &mut self,
        seeds: &[MacroGreedySeed],
        graph: &[Vec<usize>],
    ) -> (Option<MacroGreedySearchResult>, Vec<MacroGreedySearchResult>) {
        self.analyze_macro_greedy_search_with_iter(
            seeds,
            graph,
            MACRO_GREEDY_SEARCH_ITER,
            MACRO_GREEDY_SEARCH_VERSION,
        )
    }

    fn analyze_macro_greedy_search_with_iter(
        &mut self,
        seeds: &[MacroGreedySeed],
        graph: &[Vec<usize>],
        iter_limit: usize,
        version: &str,
    ) -> (Option<MacroGreedySearchResult>, Vec<MacroGreedySearchResult>) {
        self.macro_greedy_search_stats = MacroGreedySearchStats {
            enabled: ENABLE_MACRO_GREEDY_SEARCH,
            version: version.to_string(),
            iter: iter_limit,
            ..MacroGreedySearchStats::default()
        };

        if !ENABLE_MACRO_GREEDY_SEARCH || seeds.is_empty() {
            return (None, Vec::new());
        }

        // Match the band Full analysis: each macro uses a deterministic RNG derived
        // from its macro string, independent of candidate-set membership and order.
        let mut best_candidate: Option<Vec<char>> = None;
        let mut best_order: Option<Vec<usize>> = None;
        let mut best_eval: Option<CandidateEvaluation> = None;
        let mut best_name = "";
        let mut best_initial_score = 0usize;
        let mut best_order_diff_count = 0usize;
        let mut best_use_count = 0usize;
        let mut all_results = Vec::with_capacity(seeds.len());

        let mut total_improve_count = 0usize;
        let mut swap_try_count = 0usize;
        let mut insert_try_count = 0usize;
        let mut swap_improve_count = 0usize;
        let mut insert_improve_count = 0usize;
        let mut swap_gain = 0usize;
        let mut insert_gain = 0usize;
        let mut swap_max_gain = 0usize;
        let mut insert_max_gain = 0usize;
        let mut improved_macro_count = 0usize;

        for seed in seeds {
            let mut search_rng =
                StdRng::seed_from_u64(Self::dynamic_macro_seed(seed.name));
            let transition_matrix =
                self.get_fixed_macro_transition_matrix(seed.macro_ops, graph);
            let initial_order = seed.order.clone();
            let initial_score = seed.eval.score;
            let mut current_order = initial_order.clone();
            let mut current_candidate = seed.candidate.clone();
            let mut current_eval = seed.eval;
            let mut current_dp_eval =
                self.evaluate_fixed_macro_order_dp(&current_order, &transition_matrix);
            current_dp_eval = self.validate_fixed_macro_order_dp(current_dp_eval, current_eval);
            let mut current_prefix =
                self.build_fixed_macro_order_prefix(&current_order, &transition_matrix);

            if current_order.len() >= 2 {
                for _ in 0..iter_limit {
                    let (next_order, neighbor_kind, delta_start, segment_len) =
                        Self::make_fixed_order_neighbor(&mut search_rng, &current_order);
                    match neighbor_kind {
                        FixedOrderNeighborKind::Swap => swap_try_count += 1,
                        FixedOrderNeighborKind::Insert => insert_try_count += 1,
                        FixedOrderNeighborKind::SegmentRelocate => {
                            if ENABLE_DETAILED_ANALYSIS_LOG {
                                let mut stats = self.fixed_macro_segment_relocate_stats.borrow_mut();
                                stats.try_count += 1;
                                if segment_len < stats.len_try_count.len() {
                                    stats.len_try_count[segment_len] += 1;
                                }
                            }
                        }
                    }

                    let use_swap_delta = neighbor_kind == FixedOrderNeighborKind::Swap
                        && ENABLE_FIXED_MACRO_SWAP_DELTA;
                    let use_insert_delta = neighbor_kind == FixedOrderNeighborKind::Insert
                        && ENABLE_FIXED_MACRO_INSERT_DELTA;
                    let use_segment_delta = neighbor_kind == FixedOrderNeighborKind::SegmentRelocate
                        && ENABLE_FIXED_MACRO_SEGMENT_RELOCATE;
                    let (mut dp_eval, mut candidate_prefix) = if use_swap_delta {
                        self.evaluate_fixed_macro_swap_delta(
                            &next_order, delta_start, &current_prefix, &transition_matrix,
                        )
                    } else if use_insert_delta {
                        self.evaluate_fixed_macro_insert_delta(
                            &next_order, delta_start, &current_prefix, &transition_matrix,
                        )
                    } else if use_segment_delta {
                        self.evaluate_fixed_macro_segment_relocate_delta(
                            &next_order, delta_start, &current_prefix, &transition_matrix,
                        )
                    } else {
                        (self.evaluate_fixed_macro_order_dp(&next_order, &transition_matrix), Vec::new())
                    };
                    if use_swap_delta {
                        let (verified_eval, fell_back) = self.verify_fixed_macro_swap_delta(
                            &next_order, dp_eval, &transition_matrix,
                        );
                        dp_eval = verified_eval;
                        if fell_back {
                            candidate_prefix = self.build_fixed_macro_order_prefix(&next_order, &transition_matrix);
                        }
                    } else if use_insert_delta {
                        let (verified_eval, fell_back) = self.verify_fixed_macro_insert_delta(
                            &next_order, dp_eval, &transition_matrix,
                        );
                        dp_eval = verified_eval;
                        if fell_back {
                            candidate_prefix = self.build_fixed_macro_order_prefix(&next_order, &transition_matrix);
                        }
                    } else if use_segment_delta {
                        let (verified_eval, fell_back) = self.verify_fixed_macro_segment_relocate_delta(
                            &next_order, dp_eval, &transition_matrix,
                        );
                        dp_eval = verified_eval;
                        if fell_back {
                            candidate_prefix = self.build_fixed_macro_order_prefix(&next_order, &transition_matrix);
                        }
                    }
                    if dp_eval.safe && dp_eval.output_cost < current_dp_eval.output_cost {
                        if ENABLE_DETAILED_ANALYSIS_LOG
                            && neighbor_kind == FixedOrderNeighborKind::SegmentRelocate
                        {
                            let mut stats = self.fixed_macro_segment_relocate_stats.borrow_mut();
                            stats.improve_count += 1;
                            if segment_len < stats.len_improve_count.len() {
                                stats.len_improve_count[segment_len] += 1;
                            }
                        }
                        let candidate =
                            self.build_fixed_macro_candidate(&next_order, seed.macro_ops, graph);
                        let eval = self.evaluate_candidate(&candidate);
                        dp_eval = self.validate_fixed_macro_order_dp(dp_eval, eval);
                        if !eval.safe || eval.score >= current_eval.score {
                            continue;
                        }
                        let gain = current_eval.score - eval.score;
                        match neighbor_kind {
                            FixedOrderNeighborKind::Swap => {
                                swap_improve_count += 1;
                                swap_gain += gain;
                                swap_max_gain = swap_max_gain.max(gain);
                                if ENABLE_DETAILED_ANALYSIS_LOG {
                                    self.fixed_macro_swap_delta_stats.borrow_mut().accept_count += 1;
                                }
                            }
                            FixedOrderNeighborKind::Insert => {
                                insert_improve_count += 1;
                                if ENABLE_DETAILED_ANALYSIS_LOG {
                                    self.fixed_macro_insert_delta_stats.borrow_mut().accept_count += 1;
                                }
                                insert_gain += gain;
                                insert_max_gain = insert_max_gain.max(gain);
                            }
                            FixedOrderNeighborKind::SegmentRelocate => {
                                if ENABLE_DETAILED_ANALYSIS_LOG {
                                    let mut stats = self.fixed_macro_segment_relocate_stats.borrow_mut();
                                    stats.improve_count += 1;
                                    stats.accept_count += 1;
                                    stats.gain += gain;
                                    stats.max_gain = stats.max_gain.max(gain);
                                    if segment_len < stats.len_improve_count.len() {
                                        stats.len_improve_count[segment_len] += 1;
                                        stats.len_gain[segment_len] += gain;
                                    }
                                }
                            }
                        }
                        current_order = next_order;
                        current_candidate = candidate;
                        current_eval = eval;
                        current_dp_eval = dp_eval;
                        current_prefix = if use_swap_delta || use_insert_delta || use_segment_delta {
                            candidate_prefix
                        } else {
                            self.build_fixed_macro_order_prefix(&current_order, &transition_matrix)
                        };
                        total_improve_count += 1;
                    }
                }
            }

            if current_eval.score < initial_score {
                improved_macro_count += 1;
            }

            all_results.push(MacroGreedySearchResult {
                candidate: current_candidate.clone(),
                order: current_order.clone(),
                macro_name: seed.name,
            });

            if best_eval.as_ref().map_or(true, |best| current_eval.score < best.score) {
                best_name = seed.name;
                best_initial_score = initial_score;
                best_order_diff_count = initial_order
                    .iter()
                    .zip(current_order.iter())
                    .filter(|(a, b)| a != b)
                    .count();
                best_use_count = current_candidate.iter().filter(|&&op| op == 'P').count();
                best_eval = Some(current_eval);
                best_candidate = Some(current_candidate);
                best_order = Some(current_order);
            }

        }

        if let Some(eval) = best_eval {
            self.macro_greedy_search_stats.best_macro = best_name.to_string();
            self.macro_greedy_search_stats.score = eval.score;
            self.macro_greedy_search_stats.completed = eval.completed;
            self.macro_greedy_search_stats.a = eval.a;
            self.macro_greedy_search_stats.expanded = eval.expanded;
            self.macro_greedy_search_stats.slack = eval.slack;
            self.macro_greedy_search_stats.improve_count = total_improve_count;
            self.macro_greedy_search_stats.swap_try_count = swap_try_count;
            self.macro_greedy_search_stats.insert_try_count = insert_try_count;
            self.macro_greedy_search_stats.swap_improve_count = swap_improve_count;
            self.macro_greedy_search_stats.insert_improve_count = insert_improve_count;
            self.macro_greedy_search_stats.swap_gain = swap_gain;
            self.macro_greedy_search_stats.insert_gain = insert_gain;
            self.macro_greedy_search_stats.swap_max_gain = swap_max_gain;
            self.macro_greedy_search_stats.insert_max_gain = insert_max_gain;
            self.macro_greedy_search_stats.improved_macro_count = improved_macro_count;
            self.macro_greedy_search_stats.best_initial_score = best_initial_score;
            self.macro_greedy_search_stats.best_final_score = eval.score;
            self.macro_greedy_search_stats.best_order_diff_count = best_order_diff_count;
            self.macro_greedy_search_stats.best_macro_use_count = best_use_count;
        }

        let best = match (best_candidate, best_order) {
            (Some(candidate), Some(order)) => Some(MacroGreedySearchResult {
                candidate,
                order,
                macro_name: best_name,
            }),
            _ => None,
        };
        (best, all_results)
    }

    fn analyze_macro_reselect(
        &mut self,
        source: Option<&MacroGreedySearchResult>,
        graph: &[Vec<usize>],
    ) -> Option<Vec<char>> {
        self.macro_reselect_stats = MacroReselectStats {
            enabled: ENABLE_MACRO_RESELECT,
            source: MACRO_RESELECT_SOURCE.to_string(),
            candidate_count: if ENABLE_MACRO_RESELECT && source.is_some() {
                fixed_macro_candidates_for_n(self.input.n).len()
            } else {
                0
            },
            ..MacroReselectStats::default()
        };

        if !ENABLE_MACRO_RESELECT {
            if let Some(source) = source {
                let source_eval = self.evaluate_candidate(&source.candidate);
                self.macro_reselect_stats.initial_macro = source.macro_name.to_string();
                self.macro_reselect_stats.best_macro = source.macro_name.to_string();
                self.macro_reselect_stats.macro_changed = false;
                self.macro_reselect_stats.score = source_eval.score;
                self.macro_reselect_stats.gain = 0;
                self.macro_reselect_stats.selected = false;
                self.macro_reselect_stats.completed = source_eval.completed;
                self.macro_reselect_stats.a = source_eval.a;
                self.macro_reselect_stats.expanded = source_eval.expanded;
                self.macro_reselect_stats.slack = source_eval.slack;
            }
            return None;
        }
        let source = source?;
        self.macro_reselect_stats.initial_macro = source.macro_name.to_string();
        let source_eval = self.evaluate_candidate(&source.candidate);

        let mut best_candidate: Option<Vec<char>> = None;
        let mut best_eval: Option<CandidateEvaluation> = None;
        let mut best_name = "";

        for &(name, macro_ops, _) in fixed_macro_candidates_for_n(self.input.n) {
            let candidate = self.build_fixed_macro_candidate(&source.order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            if !eval.safe {
                continue;
            }
            if best_eval.as_ref().map_or(true, |best| eval.score < best.score) {
                best_name = name;
                best_eval = Some(eval);
                best_candidate = Some(candidate);
            }
        }

        if let Some(eval) = best_eval {
            self.macro_reselect_stats.best_macro = best_name.to_string();
            self.macro_reselect_stats.macro_changed = best_name != source.macro_name;
            self.macro_reselect_stats.score = eval.score;
            self.macro_reselect_stats.gain = source_eval.score as isize - eval.score as isize;
            self.macro_reselect_stats.completed = eval.completed;
            self.macro_reselect_stats.a = eval.a;
            self.macro_reselect_stats.expanded = eval.expanded;
            self.macro_reselect_stats.slack = eval.slack;
        }

        best_candidate
    }

    fn build_macro_greedy_order(
        &self,
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> Vec<usize> {
        let mut order = Vec::with_capacity(self.input.m);
        let mut done = vec![false; self.input.m];
        let (mut pos, mut dir) = self.apply_fixed_macro_to_state(0, RIGHT, macro_ops, graph);

        for _ in 0..self.input.m {
            let mut best: Option<((usize, usize, usize), usize, usize, usize)> = None;

            for k in 0..self.input.m {
                if done[k] {
                    continue;
                }

                let task = self.input.tasks[k];
                let (ops_to_ball, _, pickup_dir) =
                    self.shortest_fixed_macro_path(pos, dir, task.ball, macro_ops, graph);
                let (ops_to_basket, _, basket_dir) = self.shortest_fixed_macro_path(
                    task.ball,
                    pickup_dir,
                    task.basket,
                    macro_ops,
                    graph,
                );

                let output_cost = ops_to_ball.len() + 1 + ops_to_basket.len() + 1;
                let expanded_cost = self.fixed_macro_ops_expanded_cost(&ops_to_ball, macro_ops.len())
                    + 1
                    + self.fixed_macro_ops_expanded_cost(&ops_to_basket, macro_ops.len())
                    + 1;
                let key = (output_cost, expanded_cost, k);

                if best.as_ref().map_or(true, |(best_key, _, _, _)| key < *best_key) {
                    best = Some((key, k, task.basket, basket_dir));
                }
            }

            let (_, k, next_pos, next_dir) = best.expect("there must be an unfinished task");
            done[k] = true;
            order.push(k);
            pos = next_pos;
            dir = next_dir;
        }

        order
    }

    fn fixed_macro_ops_expanded_cost(&self, ops: &[char], macro_len: usize) -> usize {
        ops.iter()
            .map(|&op| if op == 'P' { macro_len } else { 1 })
            .sum()
    }

    fn fixed_macro_costs_to_target_by_dir(
        &self,
        start_pos: usize,
        start_dir: usize,
        target: usize,
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> [(usize, usize); 4] {
        if ENABLE_DETAILED_ANALYSIS_LOG {
            self.fixed_macro_order_dp_stats
                .borrow_mut()
                .transition_query_count += 1;
        }
        self.fixed_macro_cache_stats.borrow_mut().path_query_count += 1;

        let macro_key = Self::fixed_macro_cache_key(macro_ops);
        let start_state = start_pos * 4 + start_dir;
        let cache_hit = self
            .fixed_macro_path_cache
            .borrow()
            .get(&macro_key)
            .and_then(|by_start| by_start.get(&start_state))
            .is_some();

        if cache_hit {
            self.fixed_macro_cache_stats.borrow_mut().hit_count += 1;
        } else {
            let result = self.run_fixed_macro_dijkstra(start_pos, start_dir, macro_ops, graph);
            let mut cache = self.fixed_macro_path_cache.borrow_mut();
            cache.entry(macro_key).or_default().insert(start_state, result);
            let entries = cache.values().map(HashMap::len).sum();
            let mut stats = self.fixed_macro_cache_stats.borrow_mut();
            stats.miss_count += 1;
            stats.dijkstra_run_count += 1;
            stats.peak_entries = stats.peak_entries.max(entries);
        }

        let cache = self.fixed_macro_path_cache.borrow();
        let result = cache
            .get(&macro_key)
            .and_then(|by_start| by_start.get(&start_state))
            .expect("fixed macro DP cache entry must exist");
        std::array::from_fn(|dir| result.dist[target * 4 + dir])
    }

    fn get_fixed_macro_transition_matrix(
        &self,
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> Rc<FixedMacroTransitionMatrix> {
        let macro_key = Self::fixed_macro_cache_key(macro_ops);
        if let Some(matrix) = self
            .fixed_macro_transition_matrices
            .borrow()
            .get(&macro_key)
            .cloned()
        {
            self.fixed_macro_transition_matrix_stats.borrow_mut().reuse_count += 1;
            return matrix;
        }

        let before_queries = self.fixed_macro_cache_stats.borrow().path_query_count;
        let matrix = Rc::new(self.build_fixed_macro_transition_matrix(macro_ops, graph));
        let after_queries = self.fixed_macro_cache_stats.borrow().path_query_count;
        let entry_count = matrix.initial.len() + matrix.between.len();

        self.fixed_macro_transition_matrices
            .borrow_mut()
            .insert(macro_key, Rc::clone(&matrix));
        let mut stats = self.fixed_macro_transition_matrix_stats.borrow_mut();
        stats.build_count += 1;
        stats.entry_count += entry_count;
        stats.build_path_query_count += after_queries - before_queries;
        matrix
    }

    fn build_fixed_macro_transition_matrix(
        &self,
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> FixedMacroTransitionMatrix {
        let timing_start = Instant::now();
        let m = self.input.m;
        let unreachable = FixedMacroTransitionCost {
            output_cost: usize::MAX,
            expanded_cost: usize::MAX,
            reachable: false,
        };
        let mut initial = vec![unreachable; m * 4];
        let mut between = vec![unreachable; m * m * 16];

        // The delivery leg depends only on the destination task and pickup direction.
        let mut delivery_costs = vec![[(usize::MAX, usize::MAX); 4]; m * 4];
        for to_task in 0..m {
            let task = self.input.tasks[to_task];
            for pickup_dir in 0..4 {
                delivery_costs[to_task * 4 + pickup_dir] = self.fixed_macro_costs_to_target_by_dir(
                    task.ball,
                    pickup_dir,
                    task.basket,
                    macro_ops,
                    graph,
                );
            }
        }

        let (macro_pos, macro_dir) =
            self.apply_fixed_macro_to_state(0, RIGHT, macro_ops, graph);
        for to_task in 0..m {
            let task = self.input.tasks[to_task];
            let pickup_costs = self.fixed_macro_costs_to_target_by_dir(
                macro_pos,
                macro_dir,
                task.ball,
                macro_ops,
                graph,
            );
            let pickup_dir = Self::best_fixed_macro_end_dir(&pickup_costs);
            let pickup = pickup_costs[pickup_dir];
            for end_dir in 0..4 {
                let delivery = delivery_costs[to_task * 4 + pickup_dir][end_dir];
                initial[FixedMacroTransitionMatrix::initial_index(to_task, end_dir)] =
                    Self::combine_fixed_macro_task_cost(pickup, delivery);
            }
        }

        for from_task in 0..m {
            let from_pos = self.input.tasks[from_task].basket;
            for to_task in 0..m {
                let to = self.input.tasks[to_task];
                for start_dir in 0..4 {
                    let pickup_costs = self.fixed_macro_costs_to_target_by_dir(
                        from_pos,
                        start_dir,
                        to.ball,
                        macro_ops,
                        graph,
                    );
                    let pickup_dir = Self::best_fixed_macro_end_dir(&pickup_costs);
                    let pickup = pickup_costs[pickup_dir];
                    for end_dir in 0..4 {
                        let delivery = delivery_costs[to_task * 4 + pickup_dir][end_dir];
                        let index = FixedMacroTransitionMatrix::between_index(
                            m,
                            from_task,
                            to_task,
                            start_dir,
                            end_dir,
                        );
                        between[index] = Self::combine_fixed_macro_task_cost(pickup, delivery);
                    }
                }
            }
        }

        let matrix = FixedMacroTransitionMatrix {
            macro_output_cost: macro_ops.len() + 2,
            macro_expanded_cost: macro_ops.len(),
            initial,
            between,
        };
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().transition_matrix_build_us +=
                timing_start.elapsed().as_micros() as u64;
        }
        matrix
    }


    fn build_true_fixed_macro_transition_matrix_for_analysis(
        &self,
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> FixedMacroTransitionMatrixForAnalysis {
        let m = self.input.m;
        let unreachable = FixedMacroTransitionCost {
            output_cost: usize::MAX,
            expanded_cost: usize::MAX,
            reachable: false,
        };
        let mut initial = vec![unreachable; m * 4];
        let mut between = vec![unreachable; m * m * 16];
        let mut initial_pickup_dir = vec![0usize; m * 4];
        let mut between_pickup_dir = vec![0usize; m * m * 16];
        let mut delivery_costs = vec![[(usize::MAX, usize::MAX); 4]; m * 4];

        for to_task in 0..m {
            let task = self.input.tasks[to_task];
            for pickup_dir in 0..4 {
                delivery_costs[to_task * 4 + pickup_dir] = self.fixed_macro_costs_to_target_by_dir(
                    task.ball,
                    pickup_dir,
                    task.basket,
                    macro_ops,
                    graph,
                );
            }
        }

        let choose_best = |pickup_costs: &[(usize, usize); 4],
                           deliveries: &[[(usize, usize); 4]],
                           to_task: usize,
                           end_dir: usize|
         -> (FixedMacroTransitionCost, usize) {
            let mut best = unreachable;
            let mut best_pickup_dir = 0usize;
            for pickup_dir in 0..4 {
                let candidate = Self::combine_fixed_macro_task_cost(
                    pickup_costs[pickup_dir],
                    deliveries[to_task * 4 + pickup_dir][end_dir],
                );
                if candidate.reachable
                    && (!best.reachable
                        || (candidate.output_cost, candidate.expanded_cost)
                            < (best.output_cost, best.expanded_cost))
                {
                    best = candidate;
                    best_pickup_dir = pickup_dir;
                }
            }
            (best, best_pickup_dir)
        };

        let (macro_pos, macro_dir) =
            self.apply_fixed_macro_to_state(0, RIGHT, macro_ops, graph);
        for to_task in 0..m {
            let task = self.input.tasks[to_task];
            let pickup_costs = self.fixed_macro_costs_to_target_by_dir(
                macro_pos,
                macro_dir,
                task.ball,
                macro_ops,
                graph,
            );
            for end_dir in 0..4 {
                let index = FixedMacroTransitionMatrix::initial_index(to_task, end_dir);
                let (cost, pickup_dir) =
                    choose_best(&pickup_costs, &delivery_costs, to_task, end_dir);
                initial[index] = cost;
                initial_pickup_dir[index] = pickup_dir;
            }
        }

        for from_task in 0..m {
            let from_pos = self.input.tasks[from_task].basket;
            for to_task in 0..m {
                let to = self.input.tasks[to_task];
                for start_dir in 0..4 {
                    let pickup_costs = self.fixed_macro_costs_to_target_by_dir(
                        from_pos,
                        start_dir,
                        to.ball,
                        macro_ops,
                        graph,
                    );
                    for end_dir in 0..4 {
                        let index = FixedMacroTransitionMatrix::between_index(
                            m,
                            from_task,
                            to_task,
                            start_dir,
                            end_dir,
                        );
                        let (cost, pickup_dir) =
                            choose_best(&pickup_costs, &delivery_costs, to_task, end_dir);
                        between[index] = cost;
                        between_pickup_dir[index] = pickup_dir;
                    }
                }
            }
        }

        FixedMacroTransitionMatrixForAnalysis {
            matrix: FixedMacroTransitionMatrix {
                macro_output_cost: macro_ops.len() + 2,
                macro_expanded_cost: macro_ops.len(),
                initial,
                between,
            },
            initial_pickup_dir,
            between_pickup_dir,
        }
    }






    fn best_fixed_macro_end_dir(costs: &[(usize, usize); 4]) -> usize {
        let mut best_dir = 0usize;
        for dir in 1..4 {
            if costs[dir] < costs[best_dir] {
                best_dir = dir;
            }
        }
        best_dir
    }

    fn combine_fixed_macro_task_cost(
        pickup: (usize, usize),
        delivery: (usize, usize),
    ) -> FixedMacroTransitionCost {
        if pickup.0 == usize::MAX
            || pickup.1 == usize::MAX
            || delivery.0 == usize::MAX
            || delivery.1 == usize::MAX
        {
            return FixedMacroTransitionCost {
                output_cost: usize::MAX,
                expanded_cost: usize::MAX,
                reachable: false,
            };
        }
        FixedMacroTransitionCost {
            output_cost: pickup.0 + delivery.0 + 2,
            expanded_cost: pickup.1 + delivery.1 + 2,
            reachable: true,
        }
    }

    fn fixed_macro_order_prefix_base(
        &self,
        matrix: &FixedMacroTransitionMatrix,
    ) -> FixedMacroOrderDpEvaluation {
        FixedMacroOrderDpEvaluation {
            output_cost: matrix.macro_output_cost,
            expanded_cost: matrix.macro_expanded_cost,
            final_dir: RIGHT,
            reachable: true,
            safe: matrix.macro_output_cost <= self.input.t
                && matrix.macro_expanded_cost <= self.input.t,
        }
    }

    fn advance_fixed_macro_order_dp(
        &self,
        current: FixedMacroOrderDpEvaluation,
        previous_task: Option<usize>,
        task: usize,
        matrix: &FixedMacroTransitionMatrix,
    ) -> FixedMacroOrderDpEvaluation {
        if !current.reachable {
            return current;
        }

        let mut best_dir = 0usize;
        let mut best = FixedMacroTransitionCost {
            output_cost: usize::MAX,
            expanded_cost: usize::MAX,
            reachable: false,
        };
        for end_dir in 0..4 {
            let cost = if let Some(from_task) = previous_task {
                let index = FixedMacroTransitionMatrix::between_index(
                    self.input.m,
                    from_task,
                    task,
                    current.final_dir,
                    end_dir,
                );
                matrix.between[index]
            } else {
                matrix.initial[FixedMacroTransitionMatrix::initial_index(task, end_dir)]
            };
            if cost.reachable
                && (!best.reachable
                    || (cost.output_cost, cost.expanded_cost)
                        < (best.output_cost, best.expanded_cost))
            {
                best = cost;
                best_dir = end_dir;
            }
        }
        if ENABLE_DETAILED_ANALYSIS_LOG {
            self.fixed_macro_transition_matrix_stats.borrow_mut().lookup_count += 4;
        }

        if !best.reachable
            || current.output_cost > usize::MAX - best.output_cost
            || current.expanded_cost > usize::MAX - best.expanded_cost
        {
            return FixedMacroOrderDpEvaluation {
                final_dir: current.final_dir,
                ..FixedMacroOrderDpEvaluation::default()
            };
        }

        let output_cost = current.output_cost + best.output_cost;
        let expanded_cost = current.expanded_cost + best.expanded_cost;
        FixedMacroOrderDpEvaluation {
            output_cost,
            expanded_cost,
            final_dir: best_dir,
            reachable: true,
            safe: output_cost <= self.input.t && expanded_cost <= self.input.t,
        }
    }

    fn build_fixed_macro_order_prefix(
        &self,
        order: &[usize],
        matrix: &FixedMacroTransitionMatrix,
    ) -> Vec<FixedMacroOrderDpEvaluation> {
        let mut prefix = Vec::with_capacity(order.len() + 1);
        prefix.push(self.fixed_macro_order_prefix_base(matrix));
        for index in 0..order.len() {
            let previous_task = if index == 0 { None } else { Some(order[index - 1]) };
            let next = self.advance_fixed_macro_order_dp(
                prefix[index],
                previous_task,
                order[index],
                matrix,
            );
            prefix.push(next);
        }
        prefix
    }

    fn evaluate_fixed_macro_order_dp(
        &self,
        order: &[usize],
        matrix: &FixedMacroTransitionMatrix,
    ) -> FixedMacroOrderDpEvaluation {
        if ENABLE_DETAILED_ANALYSIS_LOG {
            self.fixed_macro_order_dp_stats.borrow_mut().eval_count += 1;
        }

        if !ENABLE_FIXED_MACRO_ORDER_DP || !ENABLE_FIXED_MACRO_TRANSITION_MATRIX {
            return FixedMacroOrderDpEvaluation::default();
        }

        self.build_fixed_macro_order_prefix(order, matrix)
            .last()
            .copied()
            .unwrap_or_default()
    }

    fn evaluate_fixed_macro_swap_delta(
        &self,
        swapped_order: &[usize],
        start: usize,
        current_prefix: &[FixedMacroOrderDpEvaluation],
        matrix: &FixedMacroTransitionMatrix,
    ) -> (FixedMacroOrderDpEvaluation, Vec<FixedMacroOrderDpEvaluation>) {
        let eval_serial = self.fixed_macro_swap_delta_eval_serial.get() + 1;
        self.fixed_macro_swap_delta_eval_serial.set(eval_serial);
        if ENABLE_DETAILED_ANALYSIS_LOG {
            let mut stats = self.fixed_macro_swap_delta_stats.borrow_mut();
            stats.eval_count += 1;
            stats.full_task_count += swapped_order.len();
            stats.recomputed_task_count += swapped_order.len().saturating_sub(start);
        }

        let mut prefix = Vec::with_capacity(swapped_order.len() + 1);
        prefix.extend_from_slice(&current_prefix[..=start]);
        for index in start..swapped_order.len() {
            let previous_task = if index == 0 {
                None
            } else {
                Some(swapped_order[index - 1])
            };
            let next = self.advance_fixed_macro_order_dp(
                prefix[index],
                previous_task,
                swapped_order[index],
                matrix,
            );
            prefix.push(next);
        }
        let eval = prefix.last().copied().unwrap_or_default();
        (eval, prefix)
    }

    fn verify_fixed_macro_swap_delta(
        &self,
        order: &[usize],
        delta_eval: FixedMacroOrderDpEvaluation,
        matrix: &FixedMacroTransitionMatrix,
    ) -> (FixedMacroOrderDpEvaluation, bool) {
        let eval_serial = self.fixed_macro_swap_delta_eval_serial.get();
        let should_verify = ENABLE_DELTA_SAMPLING_VERIFY
            && FIXED_MACRO_SWAP_DELTA_VERIFY_INTERVAL > 0
            && eval_serial % FIXED_MACRO_SWAP_DELTA_VERIFY_INTERVAL == 0;
        if !should_verify {
            return (delta_eval, false);
        }

        let full_eval = self.evaluate_fixed_macro_order_dp(order, matrix);
        let mut stats = self.fixed_macro_swap_delta_stats.borrow_mut();
        if delta_eval == full_eval {
            stats.match_count += 1;
            (delta_eval, false)
        } else {
            stats.mismatch_count += 1;
            stats.fallback_count += 1;
            (full_eval, true)
        }
    }

    fn evaluate_fixed_macro_segment_relocate_delta(
        &self,
        relocated_order: &[usize],
        start: usize,
        current_prefix: &[FixedMacroOrderDpEvaluation],
        matrix: &FixedMacroTransitionMatrix,
    ) -> (FixedMacroOrderDpEvaluation, Vec<FixedMacroOrderDpEvaluation>) {
        let eval_serial = self.fixed_macro_segment_relocate_eval_serial.get() + 1;
        self.fixed_macro_segment_relocate_eval_serial.set(eval_serial);
        if ENABLE_DETAILED_ANALYSIS_LOG {
            let mut stats = self.fixed_macro_segment_relocate_stats.borrow_mut();
            stats.eval_count += 1;
            stats.full_task_count += relocated_order.len();
            stats.recomputed_task_count += relocated_order.len().saturating_sub(start);
        }

        let mut prefix = Vec::with_capacity(relocated_order.len() + 1);
        prefix.extend_from_slice(&current_prefix[..=start]);
        for index in start..relocated_order.len() {
            let previous_task = if index == 0 { None } else { Some(relocated_order[index - 1]) };
            let next = self.advance_fixed_macro_order_dp(
                prefix[index], previous_task, relocated_order[index], matrix,
            );
            prefix.push(next);
        }
        let eval = prefix.last().copied().unwrap_or_default();
        (eval, prefix)
    }

    fn verify_fixed_macro_segment_relocate_delta(
        &self,
        order: &[usize],
        delta_eval: FixedMacroOrderDpEvaluation,
        matrix: &FixedMacroTransitionMatrix,
    ) -> (FixedMacroOrderDpEvaluation, bool) {
        let eval_serial = self.fixed_macro_segment_relocate_eval_serial.get();
        let should_verify = ENABLE_DELTA_SAMPLING_VERIFY
            && FIXED_MACRO_SEGMENT_RELOCATE_VERIFY_INTERVAL > 0
            && eval_serial % FIXED_MACRO_SEGMENT_RELOCATE_VERIFY_INTERVAL == 0;
        if !should_verify {
            return (delta_eval, false);
        }

        let full_eval = self.evaluate_fixed_macro_order_dp(order, matrix);
        let mut stats = self.fixed_macro_segment_relocate_stats.borrow_mut();
        if delta_eval == full_eval {
            stats.match_count += 1;
            (delta_eval, false)
        } else {
            stats.mismatch_count += 1;
            stats.fallback_count += 1;
            (full_eval, true)
        }
    }

    fn evaluate_fixed_macro_insert_delta(
        &self,
        inserted_order: &[usize],
        start: usize,
        current_prefix: &[FixedMacroOrderDpEvaluation],
        matrix: &FixedMacroTransitionMatrix,
    ) -> (FixedMacroOrderDpEvaluation, Vec<FixedMacroOrderDpEvaluation>) {
        let eval_serial = self.fixed_macro_insert_delta_eval_serial.get() + 1;
        self.fixed_macro_insert_delta_eval_serial.set(eval_serial);
        if ENABLE_DETAILED_ANALYSIS_LOG {
            let mut stats = self.fixed_macro_insert_delta_stats.borrow_mut();
            stats.eval_count += 1;
            stats.full_task_count += inserted_order.len();
            stats.recomputed_task_count += inserted_order.len().saturating_sub(start);
        }

        let mut prefix = Vec::with_capacity(inserted_order.len() + 1);
        prefix.extend_from_slice(&current_prefix[..=start]);
        for index in start..inserted_order.len() {
            let previous_task = if index == 0 {
                None
            } else {
                Some(inserted_order[index - 1])
            };
            let next = self.advance_fixed_macro_order_dp(
                prefix[index],
                previous_task,
                inserted_order[index],
                matrix,
            );
            prefix.push(next);
        }
        let eval = prefix.last().copied().unwrap_or_default();
        (eval, prefix)
    }

    fn verify_fixed_macro_insert_delta(
        &self,
        order: &[usize],
        delta_eval: FixedMacroOrderDpEvaluation,
        matrix: &FixedMacroTransitionMatrix,
    ) -> (FixedMacroOrderDpEvaluation, bool) {
        let eval_serial = self.fixed_macro_insert_delta_eval_serial.get();
        let should_verify = ENABLE_DELTA_SAMPLING_VERIFY
            && FIXED_MACRO_INSERT_DELTA_VERIFY_INTERVAL > 0
            && eval_serial % FIXED_MACRO_INSERT_DELTA_VERIFY_INTERVAL == 0;
        if !should_verify {
            return (delta_eval, false);
        }

        let full_eval = self.evaluate_fixed_macro_order_dp(order, matrix);
        let mut stats = self.fixed_macro_insert_delta_stats.borrow_mut();
        if delta_eval == full_eval {
            stats.match_count += 1;
            (delta_eval, false)
        } else {
            stats.mismatch_count += 1;
            stats.fallback_count += 1;
            (full_eval, true)
        }
    }

    fn validate_fixed_macro_order_dp(
        &self,
        dp_eval: FixedMacroOrderDpEvaluation,
        actual_eval: CandidateEvaluation,
    ) -> FixedMacroOrderDpEvaluation {
        let matches = dp_eval.reachable
            && dp_eval.output_cost == actual_eval.a
            && dp_eval.expanded_cost == actual_eval.expanded
            && dp_eval.safe == actual_eval.safe;
        let mut stats = self.fixed_macro_order_dp_stats.borrow_mut();
        if matches {
            stats.match_count += 1;
            dp_eval
        } else {
            stats.mismatch_count += 1;
            stats.fallback_count += 1;
            FixedMacroOrderDpEvaluation {
                output_cost: actual_eval.a,
                expanded_cost: actual_eval.expanded,
                final_dir: dp_eval.final_dir,
                reachable: actual_eval.completed,
                safe: actual_eval.safe,
            }
        }
    }


    fn evaluate_true_order_dp_source(
        &self,
        source: Option<&MacroGreedySearchResult>,
        graph: &[Vec<usize>],
        baseline_score: usize,
    ) -> (Option<Vec<char>>, TrueOrderDpCandidateStats) {
        let total_start = Instant::now();
        let mut stats = TrueOrderDpCandidateStats {
            enabled: true,
            baseline_score,
            ..TrueOrderDpCandidateStats::default()
        };
        let source = match source {
            Some(source) => source,
            None => {
                stats.fallback = true;
                stats.unreachable = true;
                return (None, stats);
            }
        };
        let macro_ops = match find_macro_ops_by_name(self.input.n, source.macro_name) {
            Some(ops) => ops,
            None => {
                stats.fallback = true;
                stats.parent_restore_failed = true;
                return (None, stats);
            }
        };

        let transition_start = Instant::now();
        let matrix = self.build_true_fixed_macro_transition_matrix_for_analysis(macro_ops, graph);
        stats.transition_time_us = transition_start.elapsed().as_micros() as u64;

        let dp_start = Instant::now();
        let restored = self.restore_true_fixed_macro_order_dp(&source.order, &matrix);
        stats.dp_time_us = dp_start.elapsed().as_micros() as u64;
        let (predicted_output, predicted_expanded, pickup_dirs, end_dirs) = match restored {
            Some(value) => value,
            None => {
                stats.fallback = true;
                stats.unreachable = true;
                stats.build_time_us = total_start.elapsed().as_micros() as u64;
                return (None, stats);
            }
        };
        stats.predicted_output = predicted_output;
        stats.predicted_expanded = predicted_expanded;

        let reconstruct_start = Instant::now();
        let candidate = match self.reconstruct_true_fixed_macro_candidate(
            &source.order,
            macro_ops,
            graph,
            &pickup_dirs,
            &end_dirs,
        ) {
            Some(candidate) => candidate,
            None => {
                stats.fallback = true;
                stats.parent_restore_failed = true;
                stats.reconstruct_time_us = reconstruct_start.elapsed().as_micros() as u64;
                stats.build_time_us = total_start.elapsed().as_micros() as u64;
                return (None, stats);
            }
        };
        stats.reconstruct_time_us = reconstruct_start.elapsed().as_micros() as u64;

        let validate_start = Instant::now();
        let eval = self.evaluate_candidate(&candidate);
        stats.validate_time_us = validate_start.elapsed().as_micros() as u64;
        stats.actual_output = candidate.len();
        stats.actual_expanded = eval.expanded;
        stats.score = eval.score;
        stats.safe = eval.safe;
        stats.completed = eval.completed;
        stats.gain = stats.baseline_score as isize - eval.score as isize;
        stats.mismatch = predicted_output != candidate.len() || predicted_expanded != eval.expanded;
        stats.built = true;
        stats.build_time_us = total_start.elapsed().as_micros() as u64;

        if stats.mismatch || !eval.safe {
            stats.fallback = true;
            return (None, stats);
        }
        (Some(candidate), stats)
    }

    fn build_true_order_dp_candidate(
        &mut self,
        source: Option<&MacroGreedySearchResult>,
        graph: &[Vec<usize>],
        baseline_eval: Option<CandidateEvaluation>,
    ) -> Option<Vec<char>> {
        let baseline_score = baseline_eval.map_or(self.input.t * self.input.m, |eval| eval.score);
        let (candidate, mut stats) =
            self.evaluate_true_order_dp_source(source, graph, baseline_score);
        stats.enabled = ENABLE_TRUE_ORDER_DP_CANDIDATE;
        self.true_order_dp_candidate_stats = stats;
        candidate
    }

    fn analyze_true_dp_top6(
        &mut self,
        sources: &[MacroGreedySearchResult],
        b_top6: &[&'static str],
        baseline_b_rank: isize,
        baseline_score: usize,
        baseline_true_candidate: Option<&Vec<char>>,
        graph: &[Vec<usize>],
    ) -> Option<Vec<char>> {
        let analysis_enabled = true_dp_top6_analysis_enabled();
        self.true_dp_top6_analysis_stats = TrueDpTop6AnalysisStats {
            enabled: analysis_enabled,
            candidate_count: sources.len(),
            baseline_score,
            top6_score: baseline_score,
            baseline_b_rank,
            selected_b_rank: baseline_b_rank,
            normal_enabled: true,
            ..TrueDpTop6AnalysisStats::default()
        };

        let total_start = Instant::now();
        let cache_before = self.fixed_macro_cache_stats.borrow().clone();
        let transition_before = self.fixed_macro_transition_matrix_stats.borrow().clone();
        let mut best_score = usize::MAX;
        let mut best_rank = -1isize;
        let mut best_candidate: Option<Vec<char>> = None;

        for source in sources {
            let rank = b_top6
                .iter()
                .position(|&name| name == source.macro_name)
                .map(|index| index as isize + 1)
                .unwrap_or(-1);
            let (candidate, stats, reused_baseline) = if rank == baseline_b_rank {
                let stats = self.true_order_dp_candidate_stats.clone();
                let candidate = if stats.built && stats.safe && !stats.mismatch {
                    baseline_true_candidate.cloned()
                } else {
                    None
                };
                (candidate, stats, true)
            } else {
                let source_score = self.evaluate_candidate(&source.candidate).score;
                let (candidate, stats) = self.evaluate_true_order_dp_source(
                    Some(source),
                    graph,
                    source_score,
                );
                (candidate, stats, false)
            };
            let candidate_is_safe = candidate.is_some() && stats.safe && !stats.mismatch;
            let analysis = &mut self.true_dp_top6_analysis_stats;
            analysis.applied_count += 1;
            analysis.built_count += usize::from(stats.built);
            analysis.safe_count += usize::from(candidate_is_safe);
            analysis.transition_reuse_count += usize::from(reused_baseline);
            analysis.fallback_count += usize::from(stats.fallback);
            analysis.unreachable_count += usize::from(stats.unreachable);
            analysis.parent_failure_count += usize::from(stats.parent_restore_failed);
            analysis.mismatch_count += usize::from(stats.mismatch);
            analysis.output_mismatch_count +=
                usize::from(stats.predicted_output != stats.actual_output);
            analysis.expanded_mismatch_count +=
                usize::from(stats.predicted_expanded != stats.actual_expanded);
            analysis.completed_failure_count += usize::from(stats.built && !stats.completed);
            analysis.safe_failure_count += usize::from(!stats.safe);
            analysis.transition_time_us += stats.transition_time_us;
            analysis.dp_time_us += stats.dp_time_us;
            analysis.reconstruct_time_us += stats.reconstruct_time_us;
            analysis.validate_time_us += stats.validate_time_us;

            if candidate_is_safe && stats.score < best_score {
                best_score = stats.score;
                best_rank = rank;
                best_candidate = candidate;
            }
        }

        let cache_after = self.fixed_macro_cache_stats.borrow().clone();
        let transition_after = self.fixed_macro_transition_matrix_stats.borrow().clone();
        let analysis = &mut self.true_dp_top6_analysis_stats;
        analysis.normal_built = best_candidate.is_some();
        analysis.normal_safe = best_candidate.is_some();
        if best_candidate.is_some() {
            analysis.top6_score = best_score;
            analysis.gain = baseline_score as isize - best_score as isize;
            analysis.selected = best_score < baseline_score;
            analysis.selected_b_rank = best_rank;
            analysis.reversal = analysis.selected && best_rank != baseline_b_rank;
            analysis.macro_changed = best_rank != baseline_b_rank;
        }
        analysis.total_time_us = total_start.elapsed().as_micros() as u64;
        analysis.dijkstra_additional_runs = cache_after
            .dijkstra_run_count
            .saturating_sub(cache_before.dijkstra_run_count);
        analysis.cache_hit_count = cache_after.hit_count.saturating_sub(cache_before.hit_count);
        analysis.cache_miss_count = cache_after.miss_count.saturating_sub(cache_before.miss_count);
        analysis.transition_build_count = analysis.applied_count
            .saturating_sub(analysis.transition_reuse_count);
        analysis.transition_reuse_count += transition_after
            .reuse_count
            .saturating_sub(transition_before.reuse_count);
        best_candidate
    }

    fn restore_true_fixed_macro_order_dp(
        &self,
        order: &[usize],
        matrix: &FixedMacroTransitionMatrixForAnalysis,
    ) -> Option<(usize, usize, Vec<usize>, Vec<usize>)> {
        if order.is_empty() {
            return Some((
                matrix.matrix.macro_output_cost,
                matrix.matrix.macro_expanded_cost,
                Vec::new(),
                Vec::new(),
            ));
        }
        let mut states = [TrueOrderDpState::default(); 4];
        let mut prev_dirs = vec![[usize::MAX; 4]; order.len()];
        let mut pickup_dirs = vec![[usize::MAX; 4]; order.len()];

        for end_dir in 0..4 {
            let index = FixedMacroTransitionMatrix::initial_index(order[0], end_dir);
            let cost = matrix.matrix.initial[index];
            if cost.reachable
                && matrix.matrix.macro_output_cost <= usize::MAX - cost.output_cost
                && matrix.matrix.macro_expanded_cost <= usize::MAX - cost.expanded_cost
            {
                states[end_dir] = TrueOrderDpState {
                    output_cost: matrix.matrix.macro_output_cost + cost.output_cost,
                    expanded_cost: matrix.matrix.macro_expanded_cost + cost.expanded_cost,
                    reachable: true,
                };
                prev_dirs[0][end_dir] = RIGHT;
                pickup_dirs[0][end_dir] = matrix.initial_pickup_dir[index];
            }
        }

        for index in 1..order.len() {
            let mut next = [TrueOrderDpState::default(); 4];
            for next_dir in 0..4 {
                let mut best_parent = usize::MAX;
                let mut best_pickup = usize::MAX;
                let mut best_key = (usize::MAX, usize::MAX);
                for dir in 0..4 {
                    if !states[dir].reachable {
                        continue;
                    }
                    let transition_index = FixedMacroTransitionMatrix::between_index(
                        self.input.m,
                        order[index - 1],
                        order[index],
                        dir,
                        next_dir,
                    );
                    let transition = matrix.matrix.between[transition_index];
                    if !transition.reachable
                        || states[dir].output_cost > usize::MAX - transition.output_cost
                        || states[dir].expanded_cost > usize::MAX - transition.expanded_cost
                    {
                        continue;
                    }
                    let key = (
                        states[dir].output_cost + transition.output_cost,
                        states[dir].expanded_cost + transition.expanded_cost,
                    );
                    if key < best_key {
                        best_key = key;
                        best_parent = dir;
                        best_pickup = matrix.between_pickup_dir[transition_index];
                    }
                }
                if best_parent != usize::MAX {
                    next[next_dir] = TrueOrderDpState {
                        output_cost: best_key.0,
                        expanded_cost: best_key.1,
                        reachable: true,
                    };
                    prev_dirs[index][next_dir] = best_parent;
                    pickup_dirs[index][next_dir] = best_pickup;
                }
            }
            states = next;
        }

        let mut final_dir = usize::MAX;
        let mut best_key = (usize::MAX, usize::MAX);
        for dir in 0..4 {
            if states[dir].reachable {
                let key = (states[dir].output_cost, states[dir].expanded_cost);
                if key < best_key {
                    best_key = key;
                    final_dir = dir;
                }
            }
        }
        if final_dir == usize::MAX {
            return None;
        }

        let mut restored_pickup_dirs = vec![usize::MAX; order.len()];
        let mut restored_end_dirs = vec![usize::MAX; order.len()];
        let mut dir = final_dir;
        for index in (0..order.len()).rev() {
            restored_end_dirs[index] = dir;
            restored_pickup_dirs[index] = pickup_dirs[index][dir];
            if restored_pickup_dirs[index] == usize::MAX {
                return None;
            }
            if index > 0 {
                dir = prev_dirs[index][dir];
                if dir == usize::MAX {
                    return None;
                }
            }
        }
        Some((
            best_key.0,
            best_key.1,
            restored_pickup_dirs,
            restored_end_dirs,
        ))
    }

    fn reconstruct_true_fixed_macro_candidate(
        &self,
        order: &[usize],
        macro_ops: &[char],
        graph: &[Vec<usize>],
        pickup_dirs: &[usize],
        end_dirs: &[usize],
    ) -> Option<Vec<char>> {
        if order.len() != pickup_dirs.len() || order.len() != end_dirs.len() {
            return None;
        }
        let mut answer = Vec::new();
        answer.push('M');
        answer.extend_from_slice(macro_ops);
        answer.push('M');

        let (mut pos, mut dir) = self.apply_fixed_macro_to_state(0, RIGHT, macro_ops, graph);
        for (index, &task_index) in order.iter().enumerate() {
            let task = self.input.tasks[task_index];
            let (to_pickup, next_pos, next_dir) = self.shortest_fixed_macro_path_to_dir(
                pos,
                dir,
                task.ball,
                pickup_dirs[index],
                macro_ops,
                graph,
            )?;
            answer.extend(to_pickup);
            pos = next_pos;
            dir = next_dir;
            answer.push('S');

            let (to_delivery, next_pos, next_dir) = self.shortest_fixed_macro_path_to_dir(
                pos,
                dir,
                task.basket,
                end_dirs[index],
                macro_ops,
                graph,
            )?;
            answer.extend(to_delivery);
            pos = next_pos;
            dir = next_dir;
            answer.push('S');
        }
        Some(answer)
    }

    fn shortest_fixed_macro_path_to_dir(
        &self,
        start_pos: usize,
        start_dir: usize,
        target: usize,
        target_dir: usize,
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> Option<(Vec<char>, usize, usize)> {
        let macro_key = Self::fixed_macro_cache_key(macro_ops);
        let start_state = start_pos * 4 + start_dir;
        let cache_hit = self
            .fixed_macro_path_cache
            .borrow()
            .get(&macro_key)
            .and_then(|by_start| by_start.get(&start_state))
            .is_some();
        if !cache_hit {
            let result = self.run_fixed_macro_dijkstra(start_pos, start_dir, macro_ops, graph);
            let mut cache = self.fixed_macro_path_cache.borrow_mut();
            cache
                .entry(macro_key)
                .or_default()
                .insert(start_state, result);
        }
        let cache = self.fixed_macro_path_cache.borrow();
        let result = cache.get(&macro_key)?.get(&start_state)?;
        self.reconstruct_fixed_macro_path_to_dir(
            start_pos,
            start_dir,
            target,
            target_dir,
            result,
        )
    }

    fn reconstruct_fixed_macro_path_to_dir(
        &self,
        start_pos: usize,
        start_dir: usize,
        target: usize,
        target_dir: usize,
        result: &FixedMacroDijkstraResult,
    ) -> Option<(Vec<char>, usize, usize)> {
        let start_state = start_pos * 4 + start_dir;
        let target_state = target * 4 + target_dir;
        if result.dist[target_state] == (usize::MAX, usize::MAX) {
            return None;
        }
        let mut ops = Vec::new();
        let mut cur = target_state;
        while cur != start_state {
            let encoded = *result.prev.get(cur)?;
            if encoded == usize::MAX {
                return None;
            }
            let op = match encoded % 4 {
                0 => 'F',
                1 => 'R',
                2 => 'L',
                _ => 'P',
            };
            ops.push(op);
            cur = encoded / 4;
        }
        ops.reverse();
        Some((ops, target, target_dir))
    }

    fn build_fixed_macro_candidate(
        &self,
        order: &[usize],
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> Vec<char> {
        let mut answer = Vec::new();
        answer.push('M');
        answer.extend_from_slice(macro_ops);
        answer.push('M');

        let mut pos = 0usize;
        let mut dir = RIGHT;
        let state = self.apply_fixed_macro_to_state(pos, dir, macro_ops, graph);
        pos = state.0;
        dir = state.1;

        for &k in order {
            let task = self.input.tasks[k];
            let (ops_to_ball, next_pos, next_dir) =
                self.shortest_fixed_macro_path(pos, dir, task.ball, macro_ops, graph);
            answer.extend(ops_to_ball);
            pos = next_pos;
            dir = next_dir;
            answer.push('S');

            let (ops_to_basket, next_pos, next_dir) =
                self.shortest_fixed_macro_path(pos, dir, task.basket, macro_ops, graph);
            answer.extend(ops_to_basket);
            pos = next_pos;
            dir = next_dir;
            answer.push('S');
        }

        answer
    }

    fn fixed_macro_cache_key(macro_ops: &[char]) -> u64 {
        let mut key = macro_ops.len() as u64;
        for &op in macro_ops {
            let code = match op {
                'F' => 0u64,
                'R' => 1u64,
                'L' => 2u64,
                _ => 3u64,
            };
            key = (key << 2) | code;
        }
        key
    }

    fn shortest_fixed_macro_path(
        &self,
        start_pos: usize,
        start_dir: usize,
        target: usize,
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> (Vec<char>, usize, usize) {
        if !ENABLE_FIXED_MACRO_PATH_CACHE {
            let result = self.run_fixed_macro_dijkstra(start_pos, start_dir, macro_ops, graph);
            return self.reconstruct_fixed_macro_path(
                start_pos,
                start_dir,
                target,
                &result,
            );
        }

        self.fixed_macro_cache_stats.borrow_mut().path_query_count += 1;

        let macro_key = Self::fixed_macro_cache_key(macro_ops);
        let start_state = start_pos * 4 + start_dir;
        let cache_hit = self
            .fixed_macro_path_cache
            .borrow()
            .get(&macro_key)
            .and_then(|by_start| by_start.get(&start_state))
            .is_some();

        if cache_hit {
            self.fixed_macro_cache_stats.borrow_mut().hit_count += 1;
        } else {
            let result = self.run_fixed_macro_dijkstra(start_pos, start_dir, macro_ops, graph);
            {
                let mut cache = self.fixed_macro_path_cache.borrow_mut();
                cache
                    .entry(macro_key)
                    .or_default()
                    .insert(start_state, result);
                let entries = cache.values().map(HashMap::len).sum();
                let mut stats = self.fixed_macro_cache_stats.borrow_mut();
                stats.miss_count += 1;
                stats.dijkstra_run_count += 1;
                stats.peak_entries = stats.peak_entries.max(entries);
            }
        }

        let reconstructed = {
            let cache = self.fixed_macro_path_cache.borrow();
            cache
                .get(&macro_key)
                .and_then(|by_start| by_start.get(&start_state))
                .map(|result| {
                    self.reconstruct_fixed_macro_path(
                        start_pos,
                        start_dir,
                        target,
                        result,
                    )
                })
        };

        if let Some(path) = reconstructed {
            self.fixed_macro_cache_stats
                .borrow_mut()
                .reconstructed_path_count += 1;
            path
        } else {
            self.fixed_macro_cache_stats.borrow_mut().fallback_count += 1;
            let result = self.run_fixed_macro_dijkstra(start_pos, start_dir, macro_ops, graph);
            self.reconstruct_fixed_macro_path(start_pos, start_dir, target, &result)
        }
    }

    fn run_fixed_macro_dijkstra(
        &self,
        start_pos: usize,
        start_dir: usize,
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> FixedMacroDijkstraResult {
        let timing_start = Instant::now();
        let cell_count = self.input.n * self.input.n;
        let state_count = cell_count * 4;
        let start_state = start_pos * 4 + start_dir;
        let mut dist = vec![(usize::MAX, usize::MAX); state_count];
        let mut prev = vec![usize::MAX; state_count];
        let mut heap = BinaryHeap::new();

        dist[start_state] = (0, 0);
        heap.push(Reverse((0usize, 0usize, start_state)));

        while let Some(Reverse((out_cost, expanded_cost, state))) = heap.pop() {
            if dist[state] != (out_cost, expanded_cost) {
                continue;
            }

            let pos = state / 4;
            let dir = state % 4;
            let next_output = out_cost + 1;

            let mut relax = |next_pos: usize,
                             next_dir: usize,
                             expanded_add: usize,
                             op_code: usize,
                             dist: &mut Vec<(usize, usize)>,
                             prev: &mut Vec<usize>,
                             heap: &mut BinaryHeap<Reverse<(usize, usize, usize)>>| {
                let next_state = next_pos * 4 + next_dir;
                let next_cost = (next_output, expanded_cost + expanded_add);
                if next_cost < dist[next_state] {
                    dist[next_state] = next_cost;
                    prev[next_state] = state * 4 + op_code;
                    heap.push(Reverse((next_cost.0, next_cost.1, next_state)));
                }
            };

            let next_pos = self.step_forward(pos, dir, graph);
            relax(next_pos, dir, 1, 0, &mut dist, &mut prev, &mut heap);
            relax(pos, (dir + 1) % 4, 1, 1, &mut dist, &mut prev, &mut heap);
            relax(pos, (dir + 3) % 4, 1, 2, &mut dist, &mut prev, &mut heap);
            let (macro_pos, macro_dir) =
                self.apply_fixed_macro_to_state(pos, dir, macro_ops, graph);
            relax(
                macro_pos,
                macro_dir,
                macro_ops.len(),
                3,
                &mut dist,
                &mut prev,
                &mut heap,
            );
        }

        let result = FixedMacroDijkstraResult { dist, prev };
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().fixed_macro_dijkstra_us +=
                timing_start.elapsed().as_micros() as u64;
        }
        result
    }

    fn reconstruct_fixed_macro_path(
        &self,
        start_pos: usize,
        start_dir: usize,
        target: usize,
        result: &FixedMacroDijkstraResult,
    ) -> (Vec<char>, usize, usize) {
        let timing_start = Instant::now();
        let start_state = start_pos * 4 + start_dir;
        let mut best_state = target * 4;
        for dir in 1..4 {
            let state = target * 4 + dir;
            if result.dist[state] < result.dist[best_state] {
                best_state = state;
            }
        }

        let mut ops = Vec::new();
        let mut cur = best_state;
        while cur != start_state {
            let encoded = result.prev[cur];
            assert_ne!(encoded, usize::MAX, "fixed macro path must be reachable");
            let op = match encoded % 4 {
                0 => 'F',
                1 => 'R',
                2 => 'L',
                _ => 'P',
            };
            ops.push(op);
            cur = encoded / 4;
        }
        ops.reverse();

        let path = (ops, target, best_state % 4);
        if ENABLE_STAGE_TIMING_LOG {
            self.stage_timing_stats.borrow_mut().fixed_macro_path_reconstruct_us +=
                timing_start.elapsed().as_micros() as u64;
        }
        path
    }

    fn apply_fixed_macro_to_state(
        &self,
        mut pos: usize,
        mut dir: usize,
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> (usize, usize) {
        for &op in macro_ops {
            match op {
                'F' => {
                    pos = self.step_forward(pos, dir, graph);
                }
                'R' => {
                    dir = (dir + 1) % 4;
                }
                'L' => {
                    dir = (dir + 3) % 4;
                }
                _ => {}
            }
        }
        (pos, dir)
    }

    fn step_forward(&self, pos: usize, dir: usize, graph: &[Vec<usize>]) -> usize {
        let n = self.input.n;
        let i = pos / n;
        let j = pos % n;
        let next = match dir {
            UP if i > 0 => Some((i - 1) * n + j),
            RIGHT if j + 1 < n => Some(i * n + (j + 1)),
            DOWN if i + 1 < n => Some((i + 1) * n + j),
            LEFT if j > 0 => Some(i * n + (j - 1)),
            _ => None,
        };

        if let Some(next_pos) = next {
            if graph[pos].contains(&next_pos) {
                return next_pos;
            }
        }
        pos
    }

    fn analyze_route_bias_candidates(&mut self, route_bias_ops: &[char]) -> Vec<char> {
        if !ENABLE_ROUTE_BIAS_ANALYSIS {
            self.route_bias_analysis = RouteBiasAnalysis::default();
            return route_bias_ops.to_vec();
        }

        let analysis = self.analyze_macro_candidates(route_bias_ops);
        let output_len_before_macro = route_bias_ops.len();
        let mut output_len_after_macro = output_len_before_macro;
        let mut actual_saving = 0usize;
        let mut candidate_output = route_bias_ops.to_vec();

        if analysis.best_len > 0 && analysis.best_occ >= 2 && analysis.best_saving > 0 {
            let start = analysis.best_start as usize;
            let pattern = &route_bias_ops[start..start + analysis.best_len];
            let compressed = self.build_one_macro_output(route_bias_ops, pattern);
            if compressed.len() < output_len_after_macro {
                output_len_after_macro = compressed.len();
                actual_saving = output_len_before_macro - output_len_after_macro;
                candidate_output = compressed;
            }
        }

        let simulation = self.simulate_ops(&candidate_output);
        let completed = simulation.completed_count == self.input.m;
        let slack = self.input.t as isize - simulation.expanded as isize;
        let gain_vs_current = self.answer.len() as isize - output_len_after_macro as isize;

        let (pattern_ffr_occ, pattern_fffr_occ, pattern_ffffr_occ, pattern_ffffrf_occ) =
            if ENABLE_DETAILED_ROUTE_BIAS_ANALYSIS {
                (
                    Self::count_non_overlapping_pattern(route_bias_ops, R_ONLY_PATTERN_FFR),
                    Self::count_non_overlapping_pattern(route_bias_ops, R_ONLY_PATTERN_FFFR),
                    Self::count_non_overlapping_pattern(route_bias_ops, R_ONLY_PATTERN_FFFFR),
                    Self::count_non_overlapping_pattern(route_bias_ops, R_ONLY_PATTERN_FFFFRF),
                )
            } else {
                (0, 0, 0, 0)
            };

        self.route_bias_analysis = RouteBiasAnalysis {
            enabled: true,
            base_len: route_bias_ops.len(),
            macro_best_len: analysis.best_len,
            macro_best_occ: analysis.best_occ,
            macro_best_saving: analysis.best_saving,
            output_len_before_macro,
            output_len_after_macro,
            actual_saving,
            gain_vs_current,
            completed,
            expanded: simulation.expanded,
            slack,
            pattern_ffr_occ,
            pattern_fffr_occ,
            pattern_ffffr_occ,
            pattern_ffffrf_occ,
        };

        candidate_output
    }

    fn apply_best_macro_if_safe(&mut self) {
        let original = self.answer.clone();
        let analysis = self.analyze_macro_candidates(&original);
        self.macro_analysis = analysis;

        let before_sim = self.simulate_ops(&original);
        self.macro_application_stats = MacroApplicationStats {
            output_len_before: original.len(),
            output_len_after: original.len(),
            expanded_len_after: before_sim.expanded,
            ..MacroApplicationStats::default()
        };

        if analysis.best_len == 0 || analysis.best_occ < 2 || analysis.best_saving == 0 {
            return;
        }

        let start = analysis.best_start as usize;
        let len = analysis.best_len;
        let pattern = original[start..start + len].to_vec();
        let compressed = self.build_one_macro_output(&original, &pattern);
        let apply_occ = Self::count_macro_replacements(&compressed);

        if apply_occ < 2 {
            return;
        }

        let after_sim = self.simulate_ops(&compressed);
        let before_score = self.score_from_values(before_sim.completed_count, original.len());
        let after_score = self.score_from_values(after_sim.completed_count, compressed.len());

        let is_safe = compressed.len() <= self.input.t
            && after_sim.expanded <= self.input.t
            && after_sim.expanded == before_sim.expanded
            && after_sim.completed_count == self.input.m
            && after_score < before_score;

        if !is_safe {
            return;
        }

        self.macro_application_stats = MacroApplicationStats {
            applied: true,
            actual_saving: original.len() - compressed.len(),
            output_len_before: original.len(),
            output_len_after: compressed.len(),
            expanded_len_after: after_sim.expanded,
            apply_occ,
        };
        self.answer = compressed;
    }

    fn build_one_macro_output(&self, original: &[char], pattern: &[char]) -> Vec<char> {
        let mut compressed = Vec::new();
        let mut i = 0usize;
        let mut used_macro_definition = false;

        while i < original.len() {
            if i + pattern.len() <= original.len()
                && original[i..i + pattern.len()] == *pattern
            {
                if !used_macro_definition {
                    compressed.push('M');
                    compressed.extend_from_slice(pattern);
                    compressed.push('M');
                    used_macro_definition = true;
                } else {
                    compressed.push('P');
                }
                i += pattern.len();
            } else {
                compressed.push(original[i]);
                i += 1;
            }
        }

        compressed
    }

    fn count_macro_replacements(ops: &[char]) -> usize {
        let mut count = 0usize;
        let mut recording = false;

        for &op in ops {
            if op == 'M' {
                if !recording {
                    count += 1;
                    recording = true;
                } else {
                    recording = false;
                }
            } else if op == 'P' {
                count += 1;
            }
        }

        count
    }


    fn evaluate_candidate(&self, ops: &[char]) -> CandidateEvaluation {
        let simulation = self.simulate_ops(ops);
        let completed = simulation.completed_count == self.input.m;
        let slack = self.input.t as isize - simulation.expanded as isize;
        let safe = ops.len() <= self.input.t && simulation.expanded <= self.input.t && completed;
        CandidateEvaluation {
            score: self.score_from_values(simulation.completed_count, ops.len()),
            a: ops.len(),
            expanded: simulation.expanded,
            completed,
            slack,
            safe,
        }
    }

    fn select_best_candidate(&mut self, current_candidate: Vec<char>, route_bias_candidate: Vec<char>) {
        let current_eval = self.evaluate_candidate(&current_candidate);
        let route_bias_eval = self.evaluate_candidate(&route_bias_candidate);

        let select_route_bias = if route_bias_eval.safe && current_eval.safe {
            route_bias_eval.score < current_eval.score
        } else if route_bias_eval.safe {
            true
        } else if current_eval.safe {
            false
        } else {
            route_bias_eval.score < current_eval.score
        };

        let selected_gain = current_eval.score as isize - route_bias_eval.score as isize;
        self.route_bias_selection_stats = RouteBiasSelectionStats {
            selected: select_route_bias,
            selected_gain,
            current_score: current_eval.score,
            route_bias_score: route_bias_eval.score,
            current_completed: current_eval.completed,
            route_bias_completed: route_bias_eval.completed,
            current_a: current_eval.a,
            route_bias_a: route_bias_eval.a,
            current_expanded: current_eval.expanded,
            route_bias_expanded: route_bias_eval.expanded,
            current_slack: current_eval.slack,
            route_bias_slack: route_bias_eval.slack,
        };

        self.answer = if select_route_bias {
            route_bias_candidate
        } else {
            current_candidate
        };
    }

    fn select_best_fixed_macro_candidate(
        &mut self,
        baseline_candidate: Vec<char>,
        fixed_macro_candidate: Option<Vec<char>>,
        fixed_order_candidate: Option<Vec<char>>,
        macro_greedy_candidate: Option<Vec<char>>,
        macro_greedy_search_candidate: Option<Vec<char>>,
        true_order_dp_candidate: Option<Vec<char>>,
        true_dp_top6_candidate: Option<Vec<char>>,
        macro_reselect_candidate: Option<Vec<char>>,
        macro_union_candidate: Option<Vec<char>>,
    ) {
        let baseline_eval = self.evaluate_candidate(&baseline_candidate);
        let fixed_eval = fixed_macro_candidate
            .as_ref()
            .map(|candidate| self.evaluate_candidate(candidate))
            .unwrap_or_else(|| CandidateEvaluation {
                score: self.input.t * self.input.m,
                a: 0,
                expanded: 0,
                completed: false,
                slack: self.input.t as isize,
                safe: false,
            });

        let select_fixed = if fixed_eval.safe && baseline_eval.safe {
            fixed_eval.score < baseline_eval.score
        } else if fixed_eval.safe {
            true
        } else if baseline_eval.safe {
            false
        } else {
            fixed_eval.score < baseline_eval.score
        };

        let existing_eval = if select_fixed { fixed_eval } else { baseline_eval };
        let fixed_order_eval = fixed_order_candidate
            .as_ref()
            .map(|candidate| self.evaluate_candidate(candidate))
            .unwrap_or_else(|| CandidateEvaluation {
                score: self.input.t * self.input.m,
                a: 0,
                expanded: 0,
                completed: false,
                slack: self.input.t as isize,
                safe: false,
            });
        let fixed_order_candidate_exists = fixed_order_candidate.is_some();
        let select_fixed_order = if !fixed_order_candidate_exists {
            false
        } else if fixed_order_eval.safe && existing_eval.safe {
            fixed_order_eval.score < existing_eval.score
        } else if fixed_order_eval.safe {
            true
        } else {
            false
        };

        let existing_after_fixed_order_eval = if select_fixed_order {
            fixed_order_eval
        } else {
            existing_eval
        };
        let macro_greedy_eval = macro_greedy_candidate
            .as_ref()
            .map(|candidate| self.evaluate_candidate(candidate))
            .unwrap_or_else(|| CandidateEvaluation {
                score: self.input.t * self.input.m,
                a: 0,
                expanded: 0,
                completed: false,
                slack: self.input.t as isize,
                safe: false,
            });
        let macro_greedy_candidate_exists = macro_greedy_candidate.is_some();
        let select_macro_greedy = macro_greedy_candidate_exists
            && macro_greedy_eval.safe
            && (!existing_after_fixed_order_eval.safe
                || macro_greedy_eval.score < existing_after_fixed_order_eval.score);

        self.macro_greedy_stats.selected = select_macro_greedy;
        self.macro_greedy_stats.gain =
            fixed_eval.score as isize - macro_greedy_eval.score as isize;
        if macro_greedy_candidate_exists {
            self.macro_greedy_stats.score = macro_greedy_eval.score;
            self.macro_greedy_stats.completed = macro_greedy_eval.completed;
            self.macro_greedy_stats.a = macro_greedy_eval.a;
            self.macro_greedy_stats.expanded = macro_greedy_eval.expanded;
            self.macro_greedy_stats.slack = macro_greedy_eval.slack;
        }

        let existing_after_macro_greedy_eval = if select_macro_greedy {
            macro_greedy_eval
        } else {
            existing_after_fixed_order_eval
        };
        let macro_greedy_search_eval = macro_greedy_search_candidate
            .as_ref()
            .map(|candidate| self.evaluate_candidate(candidate))
            .unwrap_or_else(|| CandidateEvaluation {
                score: self.input.t * self.input.m,
                a: 0,
                expanded: 0,
                completed: false,
                slack: self.input.t as isize,
                safe: false,
            });
        let macro_greedy_search_candidate_exists = macro_greedy_search_candidate.is_some();
        let select_macro_greedy_search = macro_greedy_search_candidate_exists
            && macro_greedy_search_eval.safe
            && (!existing_after_macro_greedy_eval.safe
                || macro_greedy_search_eval.score < existing_after_macro_greedy_eval.score);

        self.macro_greedy_search_stats.selected = select_macro_greedy_search;
        self.macro_greedy_search_stats.gain =
            macro_greedy_eval.score as isize - macro_greedy_search_eval.score as isize;
        if macro_greedy_search_candidate_exists {
            self.macro_greedy_search_stats.score = macro_greedy_search_eval.score;
            self.macro_greedy_search_stats.completed = macro_greedy_search_eval.completed;
            self.macro_greedy_search_stats.a = macro_greedy_search_eval.a;
            self.macro_greedy_search_stats.expanded = macro_greedy_search_eval.expanded;
            self.macro_greedy_search_stats.slack = macro_greedy_search_eval.slack;
        }

        let existing_after_macro_greedy_search_eval = if select_macro_greedy_search {
            macro_greedy_search_eval
        } else {
            existing_after_macro_greedy_eval
        };
        let true_order_dp_eval = true_order_dp_candidate
            .as_ref()
            .map(|candidate| self.evaluate_candidate(candidate))
            .unwrap_or_else(|| CandidateEvaluation {
                score: self.input.t * self.input.m,
                a: 0,
                expanded: 0,
                completed: false,
                slack: self.input.t as isize,
                safe: false,
            });
        let select_true_order_dp = true_order_dp_candidate.is_some()
            && true_order_dp_eval.safe
            && (!existing_after_macro_greedy_search_eval.safe
                || true_order_dp_eval.score < existing_after_macro_greedy_search_eval.score);
        self.true_order_dp_candidate_stats.selected = select_true_order_dp;
        let existing_after_true_order_dp_eval = if select_true_order_dp {
            true_order_dp_eval
        } else {
            existing_after_macro_greedy_search_eval
        };
        let macro_reselect_eval = macro_reselect_candidate
            .as_ref()
            .map(|candidate| self.evaluate_candidate(candidate))
            .unwrap_or_else(|| CandidateEvaluation {
                score: self.input.t * self.input.m,
                a: 0,
                expanded: 0,
                completed: false,
                slack: self.input.t as isize,
                safe: false,
            });
        let macro_reselect_candidate_exists = macro_reselect_candidate.is_some();
        let select_macro_reselect = macro_reselect_candidate_exists
            && macro_reselect_eval.safe
            && (!existing_after_true_order_dp_eval.safe
                || macro_reselect_eval.score < existing_after_true_order_dp_eval.score);
        self.macro_reselect_stats.selected = select_macro_reselect;
        if macro_reselect_candidate_exists {
            self.macro_reselect_stats.score = macro_reselect_eval.score;
            self.macro_reselect_stats.completed = macro_reselect_eval.completed;
            self.macro_reselect_stats.a = macro_reselect_eval.a;
            self.macro_reselect_stats.expanded = macro_reselect_eval.expanded;
            self.macro_reselect_stats.slack = macro_reselect_eval.slack;
        }

        let existing_after_macro_reselect_eval = if select_macro_reselect {
            macro_reselect_eval
        } else {
            existing_after_true_order_dp_eval
        };
        let true_dp_top6_eval = true_dp_top6_candidate
            .as_ref()
            .map(|candidate| self.evaluate_candidate(candidate))
            .unwrap_or_else(|| CandidateEvaluation {
                score: self.input.t * self.input.m,
                a: 0,
                expanded: 0,
                completed: false,
                slack: self.input.t as isize,
                safe: false,
            });
        let select_true_dp_top6 = true_dp_top6_candidate.is_some()
            && true_dp_top6_eval.safe
            && (!existing_after_macro_reselect_eval.safe
                || true_dp_top6_eval.score < existing_after_macro_reselect_eval.score);
        self.true_dp_top6_analysis_stats.normal_selected = select_true_dp_top6;
        self.true_dp_top6_analysis_stats.normal_gain = if select_true_dp_top6 {
            existing_after_macro_reselect_eval.score as isize - true_dp_top6_eval.score as isize
        } else {
            0
        };
        let existing_after_true_dp_top6_eval = if select_true_dp_top6 {
            true_dp_top6_eval
        } else {
            existing_after_macro_reselect_eval
        };
        self.macro_btop6_stats.selected = select_macro_greedy_search
            || select_true_order_dp
            || select_macro_reselect
            || select_true_dp_top6;
        self.macro_btop6_stats.reselect_selected = select_macro_reselect;
        let macro_union_eval = macro_union_candidate
            .as_ref()
            .map(|candidate| self.evaluate_candidate(candidate))
            .unwrap_or_else(|| CandidateEvaluation {
                score: self.input.t * self.input.m,
                a: 0,
                expanded: 0,
                completed: false,
                slack: self.input.t as isize,
                safe: false,
            });
        let select_macro_union = macro_union_candidate.is_some()
            && macro_union_eval.safe
            && (!existing_after_true_dp_top6_eval.safe
                || macro_union_eval.score < existing_after_true_dp_top6_eval.score);
        self.macro_union_stats.selected = select_macro_union;
        self.macro_union_stats.selected_b_only = select_macro_union && self.macro_union_stats.best_b_only;
        self.macro_union_stats.selected_fixed_only =
            select_macro_union && self.macro_union_stats.best_fixed_only;
        self.macro_union_stats.selected_both = select_macro_union && self.macro_union_stats.best_both;
        if select_macro_union {
            self.macro_greedy_stats.selected = false;
            self.macro_greedy_search_stats.selected = false;
            self.true_order_dp_candidate_stats.selected = false;
            self.true_dp_top6_analysis_stats.normal_selected = false;
            self.macro_reselect_stats.selected = false;
        }

        let selected_name = if select_fixed {
            self.fixed_macro_analysis.best_name.clone()
        } else {
            String::new()
        };
        let selected_def_len = if select_fixed {
            self.fixed_macro_analysis.best_def_len
        } else {
            0
        };
        let selected_use_count = if select_fixed {
            self.fixed_macro_analysis.best_use_count
        } else {
            0
        };

        self.fixed_macro_selection_stats = FixedMacroSelectionStats {
            selected: select_fixed,
            selected_gain: baseline_eval.score as isize - fixed_eval.score as isize,
            selected_name,
            baseline_score: baseline_eval.score,
            fixed_macro_score: fixed_eval.score,
            baseline_completed: baseline_eval.completed,
            fixed_macro_completed: fixed_eval.completed,
            baseline_a: baseline_eval.a,
            fixed_macro_a: fixed_eval.a,
            baseline_expanded: baseline_eval.expanded,
            fixed_macro_expanded: fixed_eval.expanded,
            baseline_slack: baseline_eval.slack,
            fixed_macro_slack: fixed_eval.slack,
            fixed_macro_new_candidate_selected: select_fixed && self.fixed_macro_analysis.best_is_new_candidate,
            fixed_macro_selected_def_len: selected_def_len,
            fixed_macro_selected_use_count: selected_use_count,
        };

        self.fixed_order_search_stats.selected = select_fixed_order;
        if fixed_order_candidate_exists {
            self.fixed_order_search_stats.gain = existing_eval.score as isize - fixed_order_eval.score as isize;
            self.fixed_order_search_stats.score = fixed_order_eval.score;
            self.fixed_order_search_stats.completed = fixed_order_eval.completed;
            self.fixed_order_search_stats.a = fixed_order_eval.a;
            self.fixed_order_search_stats.expanded = fixed_order_eval.expanded;
            self.fixed_order_search_stats.slack = fixed_order_eval.slack;
        } else {
            self.fixed_order_search_stats.gain = 0;
        }

        if select_macro_union {
            self.answer = macro_union_candidate
                .expect("selected macro union candidate must exist");
        } else if select_true_dp_top6 {
            self.answer = true_dp_top6_candidate
                .expect("selected true DP top6 candidate must exist");
        } else if select_macro_reselect {
            self.answer = macro_reselect_candidate
                .expect("selected macro reselect candidate must exist");
        } else if select_true_order_dp {
            self.answer = true_order_dp_candidate
                .expect("selected true order DP candidate must exist");
        } else if select_macro_greedy_search {
            self.answer = macro_greedy_search_candidate
                .expect("selected macro greedy search candidate must exist");
        } else if select_macro_greedy {
            self.answer = macro_greedy_candidate.expect("selected macro greedy candidate must exist");
        } else if select_fixed_order {
            self.answer = fixed_order_candidate.expect("selected fixed order candidate must exist");
        } else if select_fixed {
            self.answer = fixed_macro_candidate.expect("selected fixed macro candidate must exist");
        } else {
            self.answer = baseline_candidate;
        }
    }











    fn dynamic_macro_seed(name: &str) -> u64 {
        let mut hash = 0xcbf29ce484222325u64;
        for &byte in name.as_bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        DYNAMIC_MACRO_SEARCH_SEED ^ hash
    }






























    fn result(&self, _analysis_output_enabled: bool) {
        let simulation = self.simulate_ops(&self.answer);
        let completed_count = simulation.completed_count;
        let answer_len = self.answer.len();
        let expanded = simulation.expanded;
        let slack = self.input.t as isize - expanded as isize;
        let completed = completed_count == self.input.m;
        let score = self.score_from_values(completed_count, answer_len);

        let cache = self.fixed_macro_path_cache.borrow();
        let cache_stats = self.fixed_macro_cache_stats.borrow();
        let transition_stats = self.fixed_macro_transition_matrix_stats.borrow();
        let timing = self.stage_timing_stats.borrow();
        let cache_start_state_count: usize = cache.values().map(HashMap::len).sum();
        let time_a_total_us =
            timing.a_order_search_us + timing.a_normal_candidate_us + timing.a_route_bias_us;
        let time_b_total_us =
            timing.b_fixed_macro_45_us + timing.b_fixed_order_search_us;
        let time_c_total_us = timing.c_macro_greedy_build_us
            + timing.c_macro_greedy_search_us
            + timing.c_macro_reselect_us;
        let true_dp = &self.true_order_dp_candidate_stats;

        eprintln!(
            r#"{{"solver_version":"{}","optimization_version":"balanced45_rot3_top5_true_dp_v1","solver_seed":{},"macro_candidate_set_version":"{}","score":{},"V":{},"M":{},"A":{},"T":{},"input_N":{},"input_M":{},"input_T":{},"expanded":{},"slack":{},"completed":{},"macro_btop6_macros":"{}","macro_btop6_best_macro":"{}","macro_btop6_best_b_rank":{},"macro_btop6_best_score":{},"macro_greedy_search_best_macro":"{}","macro_greedy_search_score":{},"true_order_dp_candidate_score":{},"true_order_dp_candidate_gain":{},"true_order_dp_mismatch":{},"true_order_dp_fallback":{},"true_order_dp_parent_restore_failed":{},"true_order_dp_unreachable":{},"true_dp_top6_analysis_enabled":{},"true_dp_top6_candidate_count":{},"true_dp_top6_applied_count":{},"true_dp_top6_built_count":{},"true_dp_top6_safe_count":{},"true_dp_top6_fallback_count":{},"true_dp_top6_unreachable_count":{},"true_dp_top6_parent_failure_count":{},"true_dp_top6_mismatch_count":{},"true_dp_top6_output_mismatch_count":{},"true_dp_top6_expanded_mismatch_count":{},"true_dp_top6_completed_failure_count":{},"true_dp_top6_safe_failure_count":{},"true_dp_top6_baseline_score":{},"true_dp_top6_score":{},"true_dp_top6_gain":{},"true_dp_top6_selected":{},"true_dp_top6_reversal":{},"true_dp_top6_baseline_b_rank":{},"true_dp_top6_selected_b_rank":{},"true_dp_top6_macro_changed":{},"true_dp_top6_transition_time_us":{},"true_dp_top6_dp_time_us":{},"true_dp_top6_reconstruct_time_us":{},"true_dp_top6_validate_time_us":{},"true_dp_top6_total_time_us":{},"true_dp_top6_dijkstra_additional_runs":{},"true_dp_top6_cache_hit_count":{},"true_dp_top6_cache_miss_count":{},"true_dp_top6_transition_build_count":{},"true_dp_top6_transition_reuse_count":{},"true_dp_top6_enabled":{},"true_dp_top6_built":{},"true_dp_top6_safe":{},"true_dp_top6_final_selected":{},"true_dp_top6_final_gain":{},"rot3_macro_enabled":{},"rot3_candidate_count_raw":{},"rot3_candidate_count_unique":{},"rot3_candidate_count_after_filter":{},"rot3_duplicate_count":{},"rot3_existing_overlap_count":{},"rot3_best_macro":"{}","rot3_best_score":{},"rot3_best_rank_against_existing":{},"rot3_top1_macro":"{}","rot3_top2_macro":"{}","rot3_top3_macro":"{}","rot3_top4_macro":"{}","rot3_top5_macro":"{}","rot3_top6_macro":"{}","rot3_best_beats_existing_best":{},"rot3_best_enters_top6":{},"rot3_top6_count":{},"rot3_existing_top6_overlap":{},"rot3_balanced45_best_score":{},"rot3_best_gain_vs_balanced45_best":{},"rot3_top6_min_rank":{},"rot3_best_rotation_pattern":"{}","rot3_best_total_len":{},"rot3_best_f_total":{},"rot3_best_prefix_f":{},"rot3_best_suffix_f":{},"rot3_best_middle_f1":{},"rot3_best_middle_f2":{},"rot3_total_us":{},"rot3_enum_us":{},"rot3_eval_us":{},"rot3_dijkstra_run_add":{},"rot3_cache_hit_add":{},"rot3_cache_miss_add":{},"rot3_sa_enabled":{},"rot3_sa_eval_limit":{},"rot3_sa_restart_count":{},"rot3_sa_iter_per_restart":{},"rot3_sa_archive_limit":{},"rot3_sa_candidate_evaluated":{},"rot3_sa_archive_size":{},"rot3_sa_best_macro":"{}","rot3_sa_best_score":{},"rot3_sa_balanced45_best_score":{},"rot3_sa_best_gain_vs_balanced45_best":{},"rot3_sa_best_rank_against_existing":{},"rot3_sa_best_beats_existing_best":{},"rot3_sa_best_enters_top6":{},"rot3_sa_top6_count":{},"rot3_sa_top1_macro":"{}","rot3_sa_top2_macro":"{}","rot3_sa_top3_macro":"{}","rot3_sa_top4_macro":"{}","rot3_sa_top5_macro":"{}","rot3_sa_top6_macro":"{}","rot3_sa_best_rotation_pattern":"{}","rot3_sa_best_total_len":{},"rot3_sa_best_f_total":{},"rot3_sa_best_prefix_f":{},"rot3_sa_best_middle_f1":{},"rot3_sa_best_middle_f2":{},"rot3_sa_best_suffix_f":{},"rot3_sa_total_us":{},"rot3_sa_eval_us":{},"rot3_sa_dijkstra_run_add":{},"rot3_sa_cache_hit_add":{},"rot3_sa_cache_miss_add":{},"feature_wall_count":{},"feature_wall_density":{},"feature_corner_count":{},"feature_dead_end_count":{},"feature_straight_corridor_count":{},"feature_degree1_count":{},"feature_degree2_count":{},"feature_degree3_count":{},"feature_degree4_count":{},"feature_junction_count":{},"feature_open_cell_count":{},"feature_corridor_ratio":{},"feature_corner_density":{},"feature_dead_end_density":{},"balanced45_best_score":{},"balanced45_best_macro":"{}","balanced45_top_macros":"{}","balanced45_top_scores":"{}","rot3_sa_top_macros":"{}","rot3_sa_top_scores":"{}","rot3_sa_top_ranks":"{}","rot3_sa_top_gains_vs_balanced45_best":"{}","rot3_sa_top_rotation_patterns":"{}","rot3_sa_top_total_lens":"{}","rot3_sa_top_f_totals":"{}","rot3_sa_top_prefix_fs":"{}","rot3_sa_top_middle_f1s":"{}","rot3_sa_top_middle_f2s":"{}","rot3_sa_top_suffix_fs":"{}","rot3_sa_best_enters_top5":{},"rot3_sa_top5_count":{},"rot3_sa_top10_count":{},"current_macro_c_topk":{},"rot3_sa_best_margin_to_existing_best":{},"rot3_sa_best_margin_to_existing_5th":{},"rot3_sa_best_margin_to_existing_6th":{},"rot3_sa_accept_count":{},"rot3_sa_improve_count":{},"rot3_sa_best_update_count":{},"rot3_fixed_c_enabled":{},"rot3_fixed_candidate_count":{},"rot3_fixed_existing_overlap_count":{},"rot3_fixed_total_candidate_count":{},"rot3_fixed_b_topk":{},"rot3_fixed_baseline_score":{},"rot3_fixed_expanded_score":{},"rot3_fixed_union_score":{},"rot3_fixed_gain":{},"rot3_fixed_expanded_diff":{},"rot3_fixed_selected":{},"rot3_fixed_expanded_selected":{},"rot3_fixed_btop6_rot3_count":{},"rot3_fixed_btop6_existing_count":{},"rot3_fixed_btop6_rot3_best_rank":{},"rot3_fixed_btop6_best_is_rot3":{},"rot3_fixed_btop6_best_macro":"{}","rot3_fixed_btop6_macros":"{}","rot3_fixed_c_candidate_count":{},"rot3_fixed_c_best_is_rot3":{},"rot3_fixed_c_best_macro":"{}","rot3_fixed_c_best_b_rank":{},"rot3_fixed_c_score_before_true_dp":{},"rot3_fixed_true_dp_score":{},"rot3_fixed_true_dp_gain":{},"rot3_fixed_true_dp_selected":{},"rot3_fixed_mismatch":{},"rot3_fixed_fallback":{},"rot3_fixed_parent_failure":{},"rot3_fixed_unreachable":{},"rot3_fixed_completed_failure":{},"rot3_fixed_safe_failure":{},"rot3_fixed_total_us":{},"rot3_fixed_b_eval_us":{},"rot3_fixed_c_build_us":{},"rot3_fixed_c_search_us":{},"rot3_fixed_true_dp_us":{},"rot3_fixed_dijkstra_run_add":{},"rot3_fixed_cache_hit_add":{},"rot3_fixed_cache_miss_add":{},"rot3_fixed_transition_build_add":{},"rot3_fixed_transition_reuse_add":{},"rot3_compress45_enabled":{},"rot3_compress45_population_count":{},"rot3_compress45_rot3_count":{},"rot3_compress45_existing_overlap_count":{},"rot3_compress45_frequency_count":{},"rot3_compress45_gain_count":{},"rot3_compress45_balanced_count":{},"rot3_compress45_small_rot3_count":{},"rot3_compress45_medium_rot3_count":{},"rot3_compress45_large_rot3_count":{},"rot3_compress45_small_existing_count":{},"rot3_compress45_medium_existing_count":{},"rot3_compress45_large_existing_count":{},"rot3_compress45_baseline_score":{},"rot3_compress45_expanded75_score":{},"rot3_compress45_frequency_score":{},"rot3_compress45_gain_score":{},"rot3_compress45_balanced_score":{},"rot3_compress45_union_score":{},"rot3_compress45_expanded75_gain":{},"rot3_compress45_frequency_gain":{},"rot3_compress45_gain_gain":{},"rot3_compress45_balanced_gain":{},"rot3_compress45_union_gain":{},"rot3_compress45_best_series":"{}","rot3_compress45_frequency_selected":{},"rot3_compress45_gain_selected":{},"rot3_compress45_balanced_selected":{},"rot3_compress45_frequency_btop6_rot3_count":{},"rot3_compress45_frequency_btop6_best_is_rot3":{},"rot3_compress45_frequency_c_best_is_rot3":{},"rot3_compress45_frequency_c_best_macro":"{}","rot3_compress45_frequency_c_best_b_rank":{},"rot3_compress45_frequency_true_dp_gain":{},"rot3_compress45_frequency_true_dp_selected":{},"rot3_compress45_gain_btop6_rot3_count":{},"rot3_compress45_gain_btop6_best_is_rot3":{},"rot3_compress45_gain_c_best_is_rot3":{},"rot3_compress45_gain_c_best_macro":"{}","rot3_compress45_gain_c_best_b_rank":{},"rot3_compress45_gain_true_dp_gain":{},"rot3_compress45_gain_true_dp_selected":{},"rot3_compress45_balanced_btop6_rot3_count":{},"rot3_compress45_balanced_btop6_best_is_rot3":{},"rot3_compress45_balanced_c_best_is_rot3":{},"rot3_compress45_balanced_c_best_macro":"{}","rot3_compress45_balanced_c_best_b_rank":{},"rot3_compress45_balanced_true_dp_gain":{},"rot3_compress45_balanced_true_dp_selected":{},"rot3_compress45_mismatch":{},"rot3_compress45_fallback":{},"rot3_compress45_parent_failure":{},"rot3_compress45_unreachable":{},"rot3_compress45_completed_failure":{},"rot3_compress45_safe_failure":{},"rot3_compress45_total_us":{},"rot3_compress45_expanded75_us":{},"rot3_compress45_frequency_us":{},"rot3_compress45_gain_us":{},"rot3_compress45_balanced_us":{},"rot3_compress45_dijkstra_run_add":{},"rot3_compress45_cache_hit_add":{},"rot3_compress45_cache_miss_add":{},"rot3_compress45_transition_build_add":{},"rot3_compress45_transition_reuse_add":{},"rot3_speed_enabled":{},"rot3_speed_variant_count":{},"rot3_speed_baseline_score":{},"rot3_speed_baseline_time_us":{},"rot3_speed_iter20000_score":{},"rot3_speed_iter20000_gain_vs_current":{},"rot3_speed_iter20000_diff_vs_current":{},"rot3_speed_iter20000_selected":{},"rot3_speed_iter20000_time_us":{},"rot3_speed_iter20000_c_search_us":{},"rot3_speed_iter20000_mismatch":{},"rot3_speed_iter20000_fallback":{},"rot3_speed_iter20000_parent_failure":{},"rot3_speed_iter20000_unreachable":{},"rot3_speed_iter20000_completed_failure":{},"rot3_speed_iter20000_safe_failure":{},"rot3_speed_cond_iter_score":{},"rot3_speed_cond_iter_diff_vs_current":{},"rot3_speed_cond_iter_selected":{},"rot3_speed_cond_iter_time_us":{},"rot3_speed_cond_iter_c_search_us":{},"rot3_speed_cond_iter_mismatch":{},"rot3_speed_cond_iter_fallback":{},"rot3_speed_cond_iter_parent_failure":{},"rot3_speed_cond_iter_unreachable":{},"rot3_speed_cond_iter_completed_failure":{},"rot3_speed_cond_iter_safe_failure":{},"rot3_speed_iter15000_score":{},"rot3_speed_iter15000_diff_vs_current":{},"rot3_speed_iter15000_time_us":{},"rot3_speed_iter15000_c_search_us":{},"rot3_speed_top5_score":{},"rot3_speed_top5_diff_vs_current":{},"rot3_speed_top5_time_us":{},"rot3_speed_top5_c_search_us":{},"fixed_macro_cache_macro_count":{},"fixed_macro_cache_start_state_count":{},"fixed_macro_cache_dijkstra_run_count":{},"fixed_macro_cache_hit_count":{},"fixed_macro_cache_miss_count":{},"fixed_macro_cache_path_query_count":{},"fixed_macro_cache_reconstructed_path_count":{},"fixed_macro_cache_fallback_count":{},"fixed_macro_transition_matrix_build_count":{},"fixed_macro_transition_matrix_reuse_count":{},"fixed_macro_transition_matrix_entry_count":{},"fixed_macro_transition_matrix_lookup_count":{},"time_total_us":{},"time_precompute_us":{},"time_a_total_us":{},"time_b_total_us":{},"time_b_fixed_macro_45_us":{},"time_b_fixed_order_search_us":{},"time_c_total_us":{},"time_c_macro_greedy_build_us":{},"time_c_transition_matrix_us":{},"time_c_macro_greedy_search_us":{},"time_fixed_macro_dijkstra_us":{},"time_fixed_macro_path_reconstruct_us":{},"time_transition_matrix_build_us":{},"time_final_select_us":{}}}"#,
            SOLVER_VERSION,
            SOLVER_SEED,
            MACRO_CANDIDATE_SET_VERSION,
            score,
            completed_count,
            self.input.m,
            answer_len,
            self.input.t,
            self.input.n,
            self.input.m,
            self.input.t,
            expanded,
            slack,
            completed,
            self.macro_btop6_stats.macros.as_str(),
            self.macro_btop6_stats.best_macro.as_str(),
            self.macro_btop6_stats.best_b_rank,
            self.macro_btop6_stats.best_score,
            self.macro_greedy_search_stats.best_macro.as_str(),
            self.macro_greedy_search_stats.score,
            true_dp.score,
            true_dp.gain,
            true_dp.mismatch,
            true_dp.fallback,
            true_dp.parent_restore_failed,
            true_dp.unreachable,
            self.true_dp_top6_analysis_stats.enabled,
            self.true_dp_top6_analysis_stats.candidate_count,
            self.true_dp_top6_analysis_stats.applied_count,
            self.true_dp_top6_analysis_stats.built_count,
            self.true_dp_top6_analysis_stats.safe_count,
            self.true_dp_top6_analysis_stats.fallback_count,
            self.true_dp_top6_analysis_stats.unreachable_count,
            self.true_dp_top6_analysis_stats.parent_failure_count,
            self.true_dp_top6_analysis_stats.mismatch_count,
            self.true_dp_top6_analysis_stats.output_mismatch_count,
            self.true_dp_top6_analysis_stats.expanded_mismatch_count,
            self.true_dp_top6_analysis_stats.completed_failure_count,
            self.true_dp_top6_analysis_stats.safe_failure_count,
            self.true_dp_top6_analysis_stats.baseline_score,
            self.true_dp_top6_analysis_stats.top6_score,
            self.true_dp_top6_analysis_stats.gain,
            self.true_dp_top6_analysis_stats.selected,
            self.true_dp_top6_analysis_stats.reversal,
            self.true_dp_top6_analysis_stats.baseline_b_rank,
            self.true_dp_top6_analysis_stats.selected_b_rank,
            self.true_dp_top6_analysis_stats.macro_changed,
            self.true_dp_top6_analysis_stats.transition_time_us,
            self.true_dp_top6_analysis_stats.dp_time_us,
            self.true_dp_top6_analysis_stats.reconstruct_time_us,
            self.true_dp_top6_analysis_stats.validate_time_us,
            self.true_dp_top6_analysis_stats.total_time_us,
            self.true_dp_top6_analysis_stats.dijkstra_additional_runs,
            self.true_dp_top6_analysis_stats.cache_hit_count,
            self.true_dp_top6_analysis_stats.cache_miss_count,
            self.true_dp_top6_analysis_stats.transition_build_count,
            self.true_dp_top6_analysis_stats.transition_reuse_count,
            self.true_dp_top6_analysis_stats.normal_enabled,
            self.true_dp_top6_analysis_stats.normal_built,
            self.true_dp_top6_analysis_stats.normal_safe,
            self.true_dp_top6_analysis_stats.normal_selected,
            self.true_dp_top6_analysis_stats.normal_gain,
            self.rot3_macro_analysis_stats.enabled,
            self.rot3_macro_analysis_stats.candidate_count_raw,
            self.rot3_macro_analysis_stats.candidate_count_unique,
            self.rot3_macro_analysis_stats.candidate_count_after_filter,
            self.rot3_macro_analysis_stats.duplicate_count,
            self.rot3_macro_analysis_stats.existing_overlap_count,
            self.rot3_macro_analysis_stats.best_macro.as_str(),
            self.rot3_macro_analysis_stats.best_score,
            self.rot3_macro_analysis_stats.best_rank_against_existing,
            self.rot3_macro_analysis_stats.top1_macro.as_str(),
            self.rot3_macro_analysis_stats.top2_macro.as_str(),
            self.rot3_macro_analysis_stats.top3_macro.as_str(),
            self.rot3_macro_analysis_stats.top4_macro.as_str(),
            self.rot3_macro_analysis_stats.top5_macro.as_str(),
            self.rot3_macro_analysis_stats.top6_macro.as_str(),
            self.rot3_macro_analysis_stats.best_beats_existing_best,
            self.rot3_macro_analysis_stats.best_enters_top6,
            self.rot3_macro_analysis_stats.top6_count,
            self.rot3_macro_analysis_stats.existing_top6_overlap,
            self.rot3_macro_analysis_stats.balanced45_best_score,
            self.rot3_macro_analysis_stats.best_gain_vs_balanced45_best,
            self.rot3_macro_analysis_stats.top6_min_rank,
            self.rot3_macro_analysis_stats.best_rotation_pattern.as_str(),
            self.rot3_macro_analysis_stats.best_total_len,
            self.rot3_macro_analysis_stats.best_f_total,
            self.rot3_macro_analysis_stats.best_prefix_f,
            self.rot3_macro_analysis_stats.best_suffix_f,
            self.rot3_macro_analysis_stats.best_middle_f1,
            self.rot3_macro_analysis_stats.best_middle_f2,
            self.rot3_macro_analysis_stats.total_us,
            self.rot3_macro_analysis_stats.enum_us,
            self.rot3_macro_analysis_stats.eval_us,
            self.rot3_macro_analysis_stats.dijkstra_run_add,
            self.rot3_macro_analysis_stats.cache_hit_add,
            self.rot3_macro_analysis_stats.cache_miss_add,
            self.rot3_macro_sa_analysis_stats.enabled,
            self.rot3_macro_sa_analysis_stats.eval_limit,
            self.rot3_macro_sa_analysis_stats.restart_count,
            self.rot3_macro_sa_analysis_stats.iter_per_restart,
            self.rot3_macro_sa_analysis_stats.archive_limit,
            self.rot3_macro_sa_analysis_stats.candidate_evaluated,
            self.rot3_macro_sa_analysis_stats.archive_size,
            self.rot3_macro_sa_analysis_stats.best_macro.as_str(),
            self.rot3_macro_sa_analysis_stats.best_score,
            self.rot3_macro_sa_analysis_stats.balanced45_best_score,
            self.rot3_macro_sa_analysis_stats.best_gain_vs_balanced45_best,
            self.rot3_macro_sa_analysis_stats.best_rank_against_existing,
            self.rot3_macro_sa_analysis_stats.best_beats_existing_best,
            self.rot3_macro_sa_analysis_stats.best_enters_top6,
            self.rot3_macro_sa_analysis_stats.top6_count,
            self.rot3_macro_sa_analysis_stats.top1_macro.as_str(),
            self.rot3_macro_sa_analysis_stats.top2_macro.as_str(),
            self.rot3_macro_sa_analysis_stats.top3_macro.as_str(),
            self.rot3_macro_sa_analysis_stats.top4_macro.as_str(),
            self.rot3_macro_sa_analysis_stats.top5_macro.as_str(),
            self.rot3_macro_sa_analysis_stats.top6_macro.as_str(),
            self.rot3_macro_sa_analysis_stats.best_rotation_pattern.as_str(),
            self.rot3_macro_sa_analysis_stats.best_total_len,
            self.rot3_macro_sa_analysis_stats.best_f_total,
            self.rot3_macro_sa_analysis_stats.best_prefix_f,
            self.rot3_macro_sa_analysis_stats.best_middle_f1,
            self.rot3_macro_sa_analysis_stats.best_middle_f2,
            self.rot3_macro_sa_analysis_stats.best_suffix_f,
            self.rot3_macro_sa_analysis_stats.total_us,
            self.rot3_macro_sa_analysis_stats.eval_us,
            self.rot3_macro_sa_analysis_stats.dijkstra_run_add,
            self.rot3_macro_sa_analysis_stats.cache_hit_add,
            self.rot3_macro_sa_analysis_stats.cache_miss_add,
            self.rot3_macro_sa_analysis_stats.wall.wall_count,
            if self.rot3_macro_sa_analysis_stats.wall.possible_wall_count == 0 { 0.0 } else { self.rot3_macro_sa_analysis_stats.wall.wall_count as f64 / self.rot3_macro_sa_analysis_stats.wall.possible_wall_count as f64 },
            self.rot3_macro_sa_analysis_stats.wall.corner_cell_count,
            self.rot3_macro_sa_analysis_stats.wall.dead_end_count,
            self.rot3_macro_sa_analysis_stats.wall.straight_corridor_cell_count,
            self.rot3_macro_sa_analysis_stats.wall.degree1_cell_count,
            self.rot3_macro_sa_analysis_stats.wall.degree2_cell_count,
            self.rot3_macro_sa_analysis_stats.wall.degree3_cell_count,
            self.rot3_macro_sa_analysis_stats.wall.degree4_cell_count,
            self.rot3_macro_sa_analysis_stats.wall.degree3_cell_count + self.rot3_macro_sa_analysis_stats.wall.degree4_cell_count,
            self.rot3_macro_sa_analysis_stats.wall.degree4_cell_count,
            if self.rot3_macro_sa_analysis_stats.wall.degree2_cell_count == 0 { 0.0 } else { self.rot3_macro_sa_analysis_stats.wall.straight_corridor_cell_count as f64 / self.rot3_macro_sa_analysis_stats.wall.degree2_cell_count as f64 },
            if self.input.n == 0 { 0.0 } else { self.rot3_macro_sa_analysis_stats.wall.corner_cell_count as f64 / (self.input.n * self.input.n) as f64 },
            if self.input.n == 0 { 0.0 } else { self.rot3_macro_sa_analysis_stats.wall.dead_end_count as f64 / (self.input.n * self.input.n) as f64 },
            self.rot3_macro_sa_analysis_stats.balanced45_best_score,
            self.rot3_macro_sa_analysis_stats.balanced45_best_macro.as_str(),
            self.rot3_macro_sa_analysis_stats.balanced45_top_macros.as_str(),
            self.rot3_macro_sa_analysis_stats.balanced45_top_scores.as_str(),
            self.rot3_macro_sa_analysis_stats.top_macros.as_str(),
            self.rot3_macro_sa_analysis_stats.top_scores.as_str(),
            self.rot3_macro_sa_analysis_stats.top_ranks.as_str(),
            self.rot3_macro_sa_analysis_stats.top_gains_vs_balanced45_best.as_str(),
            self.rot3_macro_sa_analysis_stats.top_rotation_patterns.as_str(),
            self.rot3_macro_sa_analysis_stats.top_total_lens.as_str(),
            self.rot3_macro_sa_analysis_stats.top_f_totals.as_str(),
            self.rot3_macro_sa_analysis_stats.top_prefix_fs.as_str(),
            self.rot3_macro_sa_analysis_stats.top_middle_f1s.as_str(),
            self.rot3_macro_sa_analysis_stats.top_middle_f2s.as_str(),
            self.rot3_macro_sa_analysis_stats.top_suffix_fs.as_str(),
            self.rot3_macro_sa_analysis_stats.best_enters_top5,
            self.rot3_macro_sa_analysis_stats.top5_count,
            self.rot3_macro_sa_analysis_stats.top10_count,
            self.rot3_macro_sa_analysis_stats.current_macro_c_topk,
            self.rot3_macro_sa_analysis_stats.best_margin_to_existing_best,
            self.rot3_macro_sa_analysis_stats.best_margin_to_existing_5th,
            self.rot3_macro_sa_analysis_stats.best_margin_to_existing_6th,
            self.rot3_macro_sa_analysis_stats.accept_count,
            self.rot3_macro_sa_analysis_stats.improve_count,
            self.rot3_macro_sa_analysis_stats.best_update_count,
            self.rot3_fixed_c_analysis_stats.enabled,
            self.rot3_fixed_c_analysis_stats.fixed_candidate_count,
            self.rot3_fixed_c_analysis_stats.existing_overlap_count,
            self.rot3_fixed_c_analysis_stats.total_candidate_count,
            self.rot3_fixed_c_analysis_stats.b_topk,
            self.rot3_fixed_c_analysis_stats.baseline_score,
            self.rot3_fixed_c_analysis_stats.expanded_score,
            self.rot3_fixed_c_analysis_stats.union_score,
            self.rot3_fixed_c_analysis_stats.gain,
            self.rot3_fixed_c_analysis_stats.expanded_diff,
            self.rot3_fixed_c_analysis_stats.selected,
            self.rot3_fixed_c_analysis_stats.expanded_selected,
            self.rot3_fixed_c_analysis_stats.btop6_rot3_count,
            self.rot3_fixed_c_analysis_stats.btop6_existing_count,
            self.rot3_fixed_c_analysis_stats.btop6_rot3_best_rank,
            self.rot3_fixed_c_analysis_stats.btop6_best_is_rot3,
            self.rot3_fixed_c_analysis_stats.btop6_best_macro.as_str(),
            self.rot3_fixed_c_analysis_stats.btop6_macros.as_str(),
            self.rot3_fixed_c_analysis_stats.c_candidate_count,
            self.rot3_fixed_c_analysis_stats.c_best_is_rot3,
            self.rot3_fixed_c_analysis_stats.c_best_macro.as_str(),
            self.rot3_fixed_c_analysis_stats.c_best_b_rank,
            self.rot3_fixed_c_analysis_stats.c_score_before_true_dp,
            self.rot3_fixed_c_analysis_stats.true_dp_score,
            self.rot3_fixed_c_analysis_stats.true_dp_gain,
            self.rot3_fixed_c_analysis_stats.true_dp_selected,
            self.rot3_fixed_c_analysis_stats.mismatch,
            self.rot3_fixed_c_analysis_stats.fallback,
            self.rot3_fixed_c_analysis_stats.parent_failure,
            self.rot3_fixed_c_analysis_stats.unreachable,
            self.rot3_fixed_c_analysis_stats.completed_failure,
            self.rot3_fixed_c_analysis_stats.safe_failure,
            self.rot3_fixed_c_analysis_stats.total_us,
            self.rot3_fixed_c_analysis_stats.b_eval_us,
            self.rot3_fixed_c_analysis_stats.c_build_us,
            self.rot3_fixed_c_analysis_stats.c_search_us,
            self.rot3_fixed_c_analysis_stats.true_dp_us,
            self.rot3_fixed_c_analysis_stats.dijkstra_run_add,
            self.rot3_fixed_c_analysis_stats.cache_hit_add,
            self.rot3_fixed_c_analysis_stats.cache_miss_add,
            self.rot3_fixed_c_analysis_stats.transition_build_add,
            self.rot3_fixed_c_analysis_stats.transition_reuse_add,
            self.rot3_compress45_analysis_stats.enabled,
            self.rot3_compress45_analysis_stats.population_count,
            self.rot3_compress45_analysis_stats.rot3_count,
            self.rot3_compress45_analysis_stats.existing_overlap_count,
            self.rot3_compress45_analysis_stats.frequency_count,
            self.rot3_compress45_analysis_stats.gain_count,
            self.rot3_compress45_analysis_stats.balanced_count,
            self.rot3_compress45_analysis_stats.small_rot3_count,
            self.rot3_compress45_analysis_stats.medium_rot3_count,
            self.rot3_compress45_analysis_stats.large_rot3_count,
            self.rot3_compress45_analysis_stats.small_existing_count,
            self.rot3_compress45_analysis_stats.medium_existing_count,
            self.rot3_compress45_analysis_stats.large_existing_count,
            self.rot3_compress45_analysis_stats.baseline_score,
            self.rot3_compress45_analysis_stats.expanded75_score,
            self.rot3_compress45_analysis_stats.frequency_score,
            self.rot3_compress45_analysis_stats.gain_score,
            self.rot3_compress45_analysis_stats.balanced_score,
            self.rot3_compress45_analysis_stats.union_score,
            self.rot3_compress45_analysis_stats.expanded75_gain,
            self.rot3_compress45_analysis_stats.frequency_gain,
            self.rot3_compress45_analysis_stats.gain_gain,
            self.rot3_compress45_analysis_stats.balanced_gain,
            self.rot3_compress45_analysis_stats.union_gain,
            self.rot3_compress45_analysis_stats.best_series.as_str(),
            self.rot3_compress45_analysis_stats.frequency_selected,
            self.rot3_compress45_analysis_stats.gain_selected,
            self.rot3_compress45_analysis_stats.balanced_selected,
            self.rot3_compress45_analysis_stats.frequency.btop6_rot3_count,
            self.rot3_compress45_analysis_stats.frequency.btop6_best_is_rot3,
            self.rot3_compress45_analysis_stats.frequency.c_best_is_rot3,
            self.rot3_compress45_analysis_stats.frequency.c_best_macro.as_str(),
            self.rot3_compress45_analysis_stats.frequency.c_best_b_rank,
            self.rot3_compress45_analysis_stats.frequency.true_dp_gain,
            self.rot3_compress45_analysis_stats.frequency.true_dp_selected,
            self.rot3_compress45_analysis_stats.gain_series.btop6_rot3_count,
            self.rot3_compress45_analysis_stats.gain_series.btop6_best_is_rot3,
            self.rot3_compress45_analysis_stats.gain_series.c_best_is_rot3,
            self.rot3_compress45_analysis_stats.gain_series.c_best_macro.as_str(),
            self.rot3_compress45_analysis_stats.gain_series.c_best_b_rank,
            self.rot3_compress45_analysis_stats.gain_series.true_dp_gain,
            self.rot3_compress45_analysis_stats.gain_series.true_dp_selected,
            self.rot3_compress45_analysis_stats.balanced.btop6_rot3_count,
            self.rot3_compress45_analysis_stats.balanced.btop6_best_is_rot3,
            self.rot3_compress45_analysis_stats.balanced.c_best_is_rot3,
            self.rot3_compress45_analysis_stats.balanced.c_best_macro.as_str(),
            self.rot3_compress45_analysis_stats.balanced.c_best_b_rank,
            self.rot3_compress45_analysis_stats.balanced.true_dp_gain,
            self.rot3_compress45_analysis_stats.balanced.true_dp_selected,
            self.rot3_compress45_analysis_stats.mismatch,
            self.rot3_compress45_analysis_stats.fallback,
            self.rot3_compress45_analysis_stats.parent_failure,
            self.rot3_compress45_analysis_stats.unreachable,
            self.rot3_compress45_analysis_stats.completed_failure,
            self.rot3_compress45_analysis_stats.safe_failure,
            self.rot3_compress45_analysis_stats.total_us,
            self.rot3_compress45_analysis_stats.expanded75_us,
            self.rot3_compress45_analysis_stats.frequency_us,
            self.rot3_compress45_analysis_stats.gain_us,
            self.rot3_compress45_analysis_stats.balanced_us,
            self.rot3_compress45_analysis_stats.dijkstra_run_add,
            self.rot3_compress45_analysis_stats.cache_hit_add,
            self.rot3_compress45_analysis_stats.cache_miss_add,
            self.rot3_compress45_analysis_stats.transition_build_add,
            self.rot3_compress45_analysis_stats.transition_reuse_add,
            self.rot3_speed_analysis_stats.enabled,
            self.rot3_speed_analysis_stats.variant_count,
            self.rot3_speed_analysis_stats.baseline_score,
            self.rot3_speed_analysis_stats.baseline_time_us,
            self.rot3_speed_analysis_stats.iter20000.score,
            self.rot3_speed_analysis_stats.iter20000.gain_vs_current,
            self.rot3_speed_analysis_stats.iter20000.diff_vs_current,
            self.rot3_speed_analysis_stats.iter20000.selected,
            self.rot3_speed_analysis_stats.iter20000.total_us,
            self.rot3_speed_analysis_stats.iter20000.c_search_us,
            self.rot3_speed_analysis_stats.iter20000.mismatch,
            self.rot3_speed_analysis_stats.iter20000.fallback,
            self.rot3_speed_analysis_stats.iter20000.parent_failure,
            self.rot3_speed_analysis_stats.iter20000.unreachable,
            self.rot3_speed_analysis_stats.iter20000.completed_failure,
            self.rot3_speed_analysis_stats.iter20000.safe_failure,
            self.rot3_speed_analysis_stats.cond_iter.score,
            self.rot3_speed_analysis_stats.cond_iter.diff_vs_current,
            self.rot3_speed_analysis_stats.cond_iter.selected,
            self.rot3_speed_analysis_stats.cond_iter.total_us,
            self.rot3_speed_analysis_stats.cond_iter.c_search_us,
            self.rot3_speed_analysis_stats.cond_iter.mismatch,
            self.rot3_speed_analysis_stats.cond_iter.fallback,
            self.rot3_speed_analysis_stats.cond_iter.parent_failure,
            self.rot3_speed_analysis_stats.cond_iter.unreachable,
            self.rot3_speed_analysis_stats.cond_iter.completed_failure,
            self.rot3_speed_analysis_stats.cond_iter.safe_failure,
            self.rot3_speed_analysis_stats.iter15000.score,
            self.rot3_speed_analysis_stats.iter15000.diff_vs_current,
            self.rot3_speed_analysis_stats.iter15000.total_us,
            self.rot3_speed_analysis_stats.iter15000.c_search_us,
            self.rot3_speed_analysis_stats.top5.score,
            self.rot3_speed_analysis_stats.top5.diff_vs_current,
            self.rot3_speed_analysis_stats.top5.total_us,
            self.rot3_speed_analysis_stats.top5.c_search_us,
            cache.len(),
            cache_start_state_count,
            cache_stats.dijkstra_run_count,
            cache_stats.hit_count,
            cache_stats.miss_count,
            cache_stats.path_query_count,
            cache_stats.reconstructed_path_count,
            cache_stats.fallback_count,
            transition_stats.build_count,
            transition_stats.reuse_count,
            transition_stats.entry_count,
            transition_stats.lookup_count,
            timing.total_us,
            timing.precompute_us,
            time_a_total_us,
            time_b_total_us,
            timing.b_fixed_macro_45_us,
            timing.b_fixed_order_search_us,
            time_c_total_us,
            timing.c_macro_greedy_build_us,
            timing.c_transition_matrix_us,
            timing.c_macro_greedy_search_us,
            timing.fixed_macro_dijkstra_us,
            timing.fixed_macro_path_reconstruct_us,
            timing.transition_matrix_build_us,
            timing.final_select_us,
        );
    }

}

fn main() {
    let start = Instant::now();
    let input = read_input();
    let mut solver = Solver::new(SOLVER_SEED, start, input);
    solver.solve();
    solver.ans();
    solver.result(false);
}
