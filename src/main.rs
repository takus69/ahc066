use proconio::input;
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::Instant;

const SOLVER_SEED: u64 = 0;
const SOLVER_VERSION: &str = "v16_btop6_iter30000_analysis_observer_v2";
const MACRO_CANDIDATE_SET_VERSION: &str = "n_band_balanced45_rot2_v1";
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
const MACRO_UNION_TOP_K: usize = 6;
const ENABLE_MACRO_BTOP6: bool = true;
const FIXED_MACRO_ANALYSIS_ENV: &str = "AHC066_FIXED_MACRO_ANALYSIS";
const STRUCTURED_MACRO_ANALYSIS_ENV: &str = "AHC066_STRUCTURED_MACRO_ANALYSIS";
const STRUCTURED_MACRO_ANALYSIS_PREFIX: &str = "STRUCTURED_MACRO_ANALYSIS\t";
const TRUE_TRANSITION_ANALYSIS_ENV: &str = "AHC066_TRUE_TRANSITION_ANALYSIS";
const TRUE_TRANSITION_ANALYSIS_PREFIX: &str = "TRUE_TRANSITION_ANALYSIS\t";
const TRUE_ORDER_DP_ANALYSIS_ENV: &str = "AHC066_TRUE_ORDER_DP_ANALYSIS";
const DYNAMIC_MACRO_SEARCH_ENV: &str = "AHC066_DYNAMIC_MACRO_SEARCH";
const DYNAMIC_MACRO_SEARCH_SEED: u64 = 0xD1A6_066;
const DYNAMIC_MACRO_SEARCH_VERSION: &str = "dynamic_macro_exhaustive_v1_len2_16_rot0_1";
const DYNAMIC_MACRO_MIN_LEN: usize = 2;
const DYNAMIC_MACRO_MAX_LEN: usize = 16;
const DYNAMIC_MACRO_EXPECTED_CANDIDATE_COUNT: usize = 285;

const BAND_MACRO_ANALYSIS_ENV: &str = "AHC066_BAND_MACRO_ANALYSIS";
const TRUE_DP_BEST_INSERTION_ENV: &str = "AHC066_TRUE_DP_BEST_INSERTION";
const TRUE_DP_BEST_INSERTION_MAX_PASSES: usize = 32;
const TASK_LOCAL_PROXY_ENV: &str = "AHC066_TASK_LOCAL_PROXY_B";
const TASK_LOCAL_PROXY_VERSION: &str = "task_local_proxy_v1_len2_16_rot0_2_top30";
const TASK_LOCAL_PROXY_MIN_LEN: usize = 2;
const TASK_LOCAL_PROXY_MAX_LEN: usize = 16;
const TASK_LOCAL_PROXY_TOP_K: usize = 30;
const ROT2_FIXED_EXPANSION_ENV: &str = "AHC066_ROT2_FIXED_EXPANSION";
const ROT2_FIXED_EXPANSION_VERSION: &str = "rot2_fixed20_v1_from_task_local_20seed";

const ROT2_RESELECT_ENV: &str = "AHC066_ROT2_RESELECT_45";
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
    prev: Vec<Option<(usize, char)>>,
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
            .get_or_init(|| build_fixed_macro_entries(ROT2_RESELECT_SMALL_BALANCED))
            .as_slice(),
        NBand::Medium => MEDIUM
            .get_or_init(|| build_fixed_macro_entries(ROT2_RESELECT_MEDIUM_BALANCED))
            .as_slice(),
        NBand::Large => LARGE
            .get_or_init(|| build_fixed_macro_entries(ROT2_RESELECT_LARGE_BALANCED))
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

        // Structured macro analysis is observer-only. Preserve only the normal B input order,
        // and only when its dedicated environment variable is enabled.
        if std::env::var_os(STRUCTURED_MACRO_ANALYSIS_ENV).is_some() {
            self.structured_macro_analysis_order = Some(order.clone());
        }
        if std::env::var_os(TRUE_ORDER_DP_ANALYSIS_ENV).is_some() {
            self.true_order_dp_analysis_base_order = Some(order.clone());
        }
        if std::env::var_os(DYNAMIC_MACRO_SEARCH_ENV).is_some()
            || std::env::var_os(BAND_MACRO_ANALYSIS_ENV).is_some()
            || std::env::var_os(TASK_LOCAL_PROXY_ENV).is_some()
            || std::env::var_os(ROT2_FIXED_EXPANSION_ENV).is_some()
            || std::env::var_os(ROT2_RESELECT_ENV).is_some()
        {
            self.dynamic_macro_analysis_order = Some(order.clone());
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
        let macro_greedy_search_result =
            self.analyze_macro_greedy_search(&macro_greedy_seeds, &graph);
        if ENABLE_STAGE_TIMING_LOG {
            let elapsed = stage_start.elapsed().as_micros() as u64;
            let mut timing = self.stage_timing_stats.borrow_mut();
            timing.c_macro_greedy_search_us += elapsed;
            timing.c_btop6_search_us += elapsed;
            timing.c_transition_matrix_us +=
                timing.transition_matrix_build_us.saturating_sub(transition_before_c);
        }

        if std::env::var_os(TRUE_DP_BEST_INSERTION_ENV).is_some() {
            self.true_dp_best_insertion_source = macro_greedy_search_result.clone();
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
            macro_reselect_candidate,
            macro_union_candidate,
        );
        if ENABLE_STAGE_TIMING_LOG {
            let mut timing = self.stage_timing_stats.borrow_mut();
            timing.final_select_us += stage_start.elapsed().as_micros() as u64;
            timing.total_us = solve_start.elapsed().as_micros() as u64;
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

    fn append_move(&mut self, target: usize, parents: &[Vec<Option<usize>>]) {
        if self.pos == target {
            return;
        }

        let src = self.pos;
        let mut rev_path = Vec::new();
        let mut cur = target;
        while cur != src {
            rev_path.push(cur);
            cur = parents[src][cur].expect("all cells must be connected");
        }
        rev_path.reverse();

        for next in rev_path {
            let next_dir = self.direction_between(self.pos, next);
            self.append_turn(next_dir);
            self.answer.push('F');
            self.pos = next;
        }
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

    fn append_turn(&mut self, target_dir: usize) {
        match (target_dir + 4 - self.dir) % 4 {
            0 => {}
            1 => {
                self.answer.push('R');
                self.dir = (self.dir + 1) % 4;
            }
            2 => {
                self.answer.push('R');
                self.answer.push('R');
                self.dir = (self.dir + 2) % 4;
            }
            3 => {
                self.answer.push('L');
                self.dir = (self.dir + 3) % 4;
            }
            _ => unreachable!(),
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

    fn build_macro_greedy_seeds_for_names(
        &mut self,
        names: &[&'static str],
        graph: &[Vec<usize>],
    ) -> Vec<MacroGreedySeed> {
        let mut seeds = Vec::new();
        for &target_name in names {
            let Some(&(name, macro_ops, _)) = fixed_macro_candidates_for_n(self.input.n)
                .iter()
                .find(|&&(name, _, _)| name == target_name)
            else {
                continue;
            };
            let order = self.build_macro_greedy_order(macro_ops, graph);
            let candidate = self.build_fixed_macro_candidate(&order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            if eval.safe {
                seeds.push(MacroGreedySeed {
                    name,
                    macro_ops,
                    order,
                    candidate,
                    eval,
                });
            }
        }
        seeds
    }

    fn macro_union_origin(name: &str, b_top6: &[&str]) -> &'static str {
        let in_b = b_top6.iter().any(|&candidate| candidate == name);
        let in_fixed = MACRO_GREEDY_CANDIDATE_NAMES
            .iter()
            .any(|&candidate| candidate == name);
        match (in_b, in_fixed) {
            (true, true) => "both",
            (true, false) => "b_only",
            (false, true) => "fixed_only",
            (false, false) => "unknown",
        }
    }

    fn macro_union_rank(name: &str, search_macros: &[&str]) -> usize {
        search_macros
            .iter()
            .position(|&candidate| candidate == name)
            .unwrap_or(usize::MAX)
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
    ) -> Option<MacroGreedySearchResult> {
        self.macro_greedy_search_stats = MacroGreedySearchStats {
            enabled: ENABLE_MACRO_GREEDY_SEARCH,
            version: MACRO_GREEDY_SEARCH_VERSION.to_string(),
            iter: MACRO_GREEDY_SEARCH_ITER,
            ..MacroGreedySearchStats::default()
        };

        if !ENABLE_MACRO_GREEDY_SEARCH || seeds.is_empty() {
            return None;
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
                for _ in 0..MACRO_GREEDY_SEARCH_ITER {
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

            if std::env::var_os(TRUE_ORDER_DP_ANALYSIS_ENV).is_some() {
                self.true_order_dp_analysis_search_orders.push(TrueOrderDpAnalysisOrder {
                    macro_name: seed.name.to_string(),
                    order_kind: "macro_greedy_search",
                    order: current_order.clone(),
                });
            }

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

        match (best_candidate, best_order) {
            (Some(candidate), Some(order)) => Some(MacroGreedySearchResult {
                candidate,
                order,
                macro_name: best_name,
            }),
            _ => None,
        }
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

    fn build_current_fixed_macro_transition_matrix_for_analysis(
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
            for end_dir in 0..4 {
                let index = FixedMacroTransitionMatrix::initial_index(to_task, end_dir);
                initial[index] = Self::combine_fixed_macro_task_cost(
                    pickup_costs[pickup_dir],
                    delivery_costs[to_task * 4 + pickup_dir][end_dir],
                );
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
                    let pickup_dir = Self::best_fixed_macro_end_dir(&pickup_costs);
                    for end_dir in 0..4 {
                        let index = FixedMacroTransitionMatrix::between_index(
                            m,
                            from_task,
                            to_task,
                            start_dir,
                            end_dir,
                        );
                        between[index] = Self::combine_fixed_macro_task_cost(
                            pickup_costs[pickup_dir],
                            delivery_costs[to_task * 4 + pickup_dir][end_dir],
                        );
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

    fn analyze_true_fixed_macro_transitions(
        current_solver: &Solver,
        true_solver: &Solver,
        macro_names: &[String],
    ) -> TrueTransitionAnalysisStats {
        let current_graph = current_solver.build_graph();
        let true_graph = true_solver.build_graph();
        let mut stats = TrueTransitionAnalysisStats::default();
        stats.macro_count = macro_names.len();
        stats.matrix_count = macro_names.len();
        stats.task_count = macro_names.len() * current_solver.input.m;

        for macro_name in macro_names {
            let macro_ops = current_solver
                .find_fixed_macro_ops(macro_name)
                .unwrap_or_else(|| panic!("unknown fixed macro in B top6: {}", macro_name));

            let current_start = Instant::now();
            let current = current_solver
                .build_current_fixed_macro_transition_matrix_for_analysis(macro_ops, &current_graph);
            stats.current_build_us += current_start.elapsed().as_micros();

            let true_start = Instant::now();
            let truth = true_solver
                .build_true_fixed_macro_transition_matrix_for_analysis(macro_ops, &true_graph);
            stats.true_build_us += true_start.elapsed().as_micros();

            assert_eq!(current.matrix.initial.len(), truth.matrix.initial.len());
            assert_eq!(current.matrix.between.len(), truth.matrix.between.len());
            let mut matrix_improved = false;
            let mut improved_tasks = vec![false; current_solver.input.m];

            let mut compare_cell = |task: usize,
                                    current_cost: FixedMacroTransitionCost,
                                    true_cost: FixedMacroTransitionCost,
                                    current_pickup_dir: usize,
                                    true_pickup_dir: usize| {
                stats.cell_count += 1;
                match (current_cost.reachable, true_cost.reachable) {
                    (true, true) => {
                        stats.both_reachable_count += 1;
                        stats.true_pickup_dir_count[true_pickup_dir] += 1;
                        if current_pickup_dir != true_pickup_dir {
                            stats.pickup_dir_different_count += 1;
                        }
                        let current_key = (current_cost.output_cost, current_cost.expanded_cost);
                        let true_key = (true_cost.output_cost, true_cost.expanded_cost);
                        if true_key < current_key {
                            stats.true_better_count += 1;
                            let output_gain = current_cost.output_cost - true_cost.output_cost;
                            let expanded_gain = current_cost.expanded_cost.saturating_sub(true_cost.expanded_cost);
                            stats.output_improvement_sum += output_gain;
                            stats.output_improvement_max =
                                stats.output_improvement_max.max(output_gain);
                            stats.expanded_improvement_sum += expanded_gain;
                            stats.expanded_improvement_max =
                                stats.expanded_improvement_max.max(expanded_gain);
                            improved_tasks[task] = true;
                            matrix_improved = true;
                            if current_pickup_dir != true_pickup_dir {
                                stats.pickup_dir_change_improved_count += 1;
                            }
                        } else if true_key == current_key {
                            stats.equal_count += 1;
                        } else {
                            stats.true_worse_count += 1;
                        }
                    }
                    (true, false) => stats.current_only_reachable_count += 1,
                    (false, true) => stats.true_only_reachable_count += 1,
                    (false, false) => stats.both_unreachable_count += 1,
                }
            };

            for task in 0..current_solver.input.m {
                for end_dir in 0..4 {
                    let index = FixedMacroTransitionMatrix::initial_index(task, end_dir);
                    compare_cell(
                        task,
                        current.matrix.initial[index],
                        truth.matrix.initial[index],
                        current.initial_pickup_dir[index],
                        truth.initial_pickup_dir[index],
                    );
                }
            }
            for from_task in 0..current_solver.input.m {
                for to_task in 0..current_solver.input.m {
                    for start_dir in 0..4 {
                        for end_dir in 0..4 {
                            let index = FixedMacroTransitionMatrix::between_index(
                                current_solver.input.m,
                                from_task,
                                to_task,
                                start_dir,
                                end_dir,
                            );
                            compare_cell(
                                to_task,
                                current.matrix.between[index],
                                truth.matrix.between[index],
                                current.between_pickup_dir[index],
                                truth.between_pickup_dir[index],
                            );
                        }
                    }
                }
            }
            stats.improved_task_count += improved_tasks.into_iter().filter(|&x| x).count();
            if matrix_improved {
                stats.improved_matrix_count += 1;
            }
        }

        assert_eq!(stats.true_worse_count, 0, "true transition must never be worse");
        assert_eq!(
            stats.current_only_reachable_count, 0,
            "true transition must preserve every current reachable cell"
        );
        assert_eq!(
            stats.true_only_reachable_count, 0,
            "current and true transition reachability must match"
        );
        stats
    }

    fn true_transition_analysis_output(&self, stats: &TrueTransitionAnalysisStats) {
        let average_improvement = if stats.true_better_count == 0 {
            0.0
        } else {
            stats.output_improvement_sum as f64 / stats.true_better_count as f64
        };
        let time_ratio = if stats.current_build_us == 0 {
            0.0
        } else {
            stats.true_build_us as f64 / stats.current_build_us as f64
        };
        let current_per_matrix_us = if stats.matrix_count == 0 {
            0.0
        } else {
            stats.current_build_us as f64 / stats.matrix_count as f64
        };
        let true_per_matrix_us = if stats.matrix_count == 0 {
            0.0
        } else {
            stats.true_build_us as f64 / stats.matrix_count as f64
        };
        let current_per_task_us = if stats.task_count == 0 {
            0.0
        } else {
            stats.current_build_us as f64 / stats.task_count as f64
        };
        let true_per_task_us = if stats.task_count == 0 {
            0.0
        } else {
            stats.true_build_us as f64 / stats.task_count as f64
        };
        eprintln!(
            r#"{}{{"input_N":{},"input_M":{},"input_T":{},"analysis_target":"b_top6","macro_count":{},"compared_task_count":{},"compared_matrix_count":{},"compared_cell_count":{},"both_reachable_count":{},"current_only_reachable_count":{},"true_only_reachable_count":{},"both_unreachable_count":{},"true_better_count":{},"equal_count":{},"true_worse_count":{},"output_improvement_sum":{},"output_improvement_max":{},"output_improvement_average":{:.6},"expanded_improvement_sum":{},"expanded_improvement_max":{},"improved_task_count":{},"improved_matrix_count":{},"pickup_dir_different_count":{},"pickup_dir_change_improved_count":{},"true_pickup_up_count":{},"true_pickup_right_count":{},"true_pickup_down_count":{},"true_pickup_left_count":{},"current_build_us":{},"true_build_us":{},"true_to_current_time_ratio":{:.6},"current_per_matrix_us":{:.6},"true_per_matrix_us":{:.6},"current_per_task_us":{:.6},"true_per_task_us":{:.6}}}"#,
            TRUE_TRANSITION_ANALYSIS_PREFIX,
            self.input.n,
            self.input.m,
            self.input.t,
            stats.macro_count,
            stats.task_count,
            stats.matrix_count,
            stats.cell_count,
            stats.both_reachable_count,
            stats.current_only_reachable_count,
            stats.true_only_reachable_count,
            stats.both_unreachable_count,
            stats.true_better_count,
            stats.equal_count,
            stats.true_worse_count,
            stats.output_improvement_sum,
            stats.output_improvement_max,
            average_improvement,
            stats.expanded_improvement_sum,
            stats.expanded_improvement_max,
            stats.improved_task_count,
            stats.improved_matrix_count,
            stats.pickup_dir_different_count,
            stats.pickup_dir_change_improved_count,
            stats.true_pickup_dir_count[UP],
            stats.true_pickup_dir_count[RIGHT],
            stats.true_pickup_dir_count[DOWN],
            stats.true_pickup_dir_count[LEFT],
            stats.current_build_us,
            stats.true_build_us,
            time_ratio,
            current_per_matrix_us,
            true_per_matrix_us,
            current_per_task_us,
            true_per_task_us,
        );
    }

    fn evaluate_true_fixed_macro_order_dp_for_analysis(
        &self,
        order: &[usize],
        matrix: &FixedMacroTransitionMatrix,
    ) -> TrueOrderDpEvaluation {
        if order.is_empty() {
            return TrueOrderDpEvaluation {
                output_cost: matrix.macro_output_cost,
                expanded_cost: matrix.macro_expanded_cost,
                final_dir: RIGHT,
                reachable: matrix.macro_output_cost <= self.input.t
                    && matrix.macro_expanded_cost <= self.input.t,
                ..TrueOrderDpEvaluation::default()
            };
        }

        let mut states = [TrueOrderDpState::default(); 4];
        let mut parents = vec![[usize::MAX; 4]; order.len()];
        let mut reachable_state_sum = 0usize;
        let mut multiple_parent_task_count = 0usize;

        for end_dir in 0..4 {
            let cost = matrix.initial[FixedMacroTransitionMatrix::initial_index(order[0], end_dir)];
            if cost.reachable
                && matrix.macro_output_cost <= usize::MAX - cost.output_cost
                && matrix.macro_expanded_cost <= usize::MAX - cost.expanded_cost
            {
                states[end_dir] = TrueOrderDpState {
                    output_cost: matrix.macro_output_cost + cost.output_cost,
                    expanded_cost: matrix.macro_expanded_cost + cost.expanded_cost,
                    reachable: true,
                };
                parents[0][end_dir] = RIGHT;
            }
        }
        reachable_state_sum += states.iter().filter(|state| state.reachable).count();

        for index in 1..order.len() {
            let mut next = [TrueOrderDpState::default(); 4];
            let mut task_has_multiple_parent = false;
            for next_dir in 0..4 {
                let mut best_parent = usize::MAX;
                let mut best_key = (usize::MAX, usize::MAX);
                let mut equal_parent_count = 0usize;
                for dir in 0..4 {
                    if !states[dir].reachable {
                        continue;
                    }
                    let transition = matrix.between[FixedMacroTransitionMatrix::between_index(
                        self.input.m,
                        order[index - 1],
                        order[index],
                        dir,
                        next_dir,
                    )];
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
                        equal_parent_count = 1;
                    } else if key == best_key {
                        equal_parent_count += 1;
                    }
                }
                if best_parent != usize::MAX {
                    next[next_dir] = TrueOrderDpState {
                        output_cost: best_key.0,
                        expanded_cost: best_key.1,
                        reachable: true,
                    };
                    parents[index][next_dir] = best_parent;
                    if equal_parent_count >= 2 {
                        task_has_multiple_parent = true;
                    }
                }
            }
            if task_has_multiple_parent {
                multiple_parent_task_count += 1;
            }
            states = next;
            reachable_state_sum += states.iter().filter(|state| state.reachable).count();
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
            return TrueOrderDpEvaluation {
                reachable_state_sum,
                processed_task_count: order.len(),
                multiple_parent_task_count,
                ..TrueOrderDpEvaluation::default()
            };
        }

        let mut chosen_dirs = vec![0usize; order.len()];
        let mut dir = final_dir;
        for index in (0..order.len()).rev() {
            chosen_dirs[index] = dir;
            if index > 0 {
                dir = parents[index][dir];
                assert_ne!(dir, usize::MAX, "true order DP parent must exist");
            }
        }

        TrueOrderDpEvaluation {
            output_cost: best_key.0,
            expanded_cost: best_key.1,
            final_dir,
            reachable: true,
            reachable_state_sum,
            processed_task_count: order.len(),
            multiple_parent_task_count,
            chosen_dirs,
        }
    }

    fn analyze_true_fixed_macro_order_dp(
        current_solver: &Solver,
        true_solver: &Solver,
        analysis_orders: &[TrueOrderDpAnalysisOrder],
    ) -> TrueOrderDpAnalysisStats {
        let current_graph = current_solver.build_graph();
        let true_graph = true_solver.build_graph();
        let mut stats = TrueOrderDpAnalysisStats::default();
        let mut macro_names = std::collections::HashSet::new();

        for item in analysis_orders {
            macro_names.insert(item.macro_name.clone());
            stats.order_count += 1;
            stats.candidate_count += 1;
            stats.task_count += item.order.len();
            if item.order_kind == "normal_search" {
                stats.base_order_count += 1;
            } else {
                stats.search_order_count += 1;
            }

            let macro_ops = current_solver
                .find_fixed_macro_ops(&item.macro_name)
                .unwrap_or_else(|| panic!("unknown fixed macro in true order DP analysis: {}", item.macro_name));

            let current_transition_start = Instant::now();
            let current_matrix = current_solver
                .build_current_fixed_macro_transition_matrix_for_analysis(macro_ops, &current_graph)
                .matrix;
            stats.current_transition_build_us += current_transition_start.elapsed().as_micros();

            let true_transition_start = Instant::now();
            let true_matrix = true_solver
                .build_true_fixed_macro_transition_matrix_for_analysis(macro_ops, &true_graph)
                .matrix;
            stats.true_transition_build_us += true_transition_start.elapsed().as_micros();

            let current_dp_start = Instant::now();
            let current_eval = current_solver.evaluate_fixed_macro_order_dp(&item.order, &current_matrix);
            stats.current_dp_us += current_dp_start.elapsed().as_micros();

            let true_dp_start = Instant::now();
            let true_eval = true_solver
                .evaluate_true_fixed_macro_order_dp_for_analysis(&item.order, &true_matrix);
            stats.true_dp_us += true_dp_start.elapsed().as_micros();

            assert_eq!(current_eval.reachable, true_eval.reachable, "order DP reachability mismatch");
            if !current_eval.reachable {
                continue;
            }

            let current_key = (current_eval.output_cost, current_eval.expanded_cost);
            let true_key = (true_eval.output_cost, true_eval.expanded_cost);
            if true_key < current_key {
                stats.true_better_count += 1;
                stats.improved_order_count += 1;
                stats.improved_macro_names.insert(item.macro_name.clone());
                let output_gain = current_eval.output_cost - true_eval.output_cost;
                stats.output_improvement_sum += output_gain;
                stats.output_improvement_max = stats.output_improvement_max.max(output_gain);
                let expanded_gain = current_eval.expanded_cost.saturating_sub(true_eval.expanded_cost);
                stats.expanded_improvement_sum += expanded_gain;
                stats.expanded_improvement_max = stats.expanded_improvement_max.max(expanded_gain);
            } else if true_key == current_key {
                stats.equal_count += 1;
            } else {
                stats.true_worse_count += 1;
            }

            if current_eval.final_dir != true_eval.final_dir {
                stats.final_dir_different_count += 1;
            }
            let current_prefix = current_solver.build_fixed_macro_order_prefix(&item.order, &current_matrix);
            for index in 0..item.order.len() {
                if current_prefix[index + 1].reachable
                    && current_prefix[index + 1].final_dir != true_eval.chosen_dirs[index]
                {
                    stats.intermediate_dir_different_task_count += 1;
                }
            }
            stats.reachable_state_sum += true_eval.reachable_state_sum;
            stats.reachable_state_task_count += true_eval.processed_task_count;
            stats.multiple_parent_task_count += true_eval.multiple_parent_task_count;
        }

        stats.macro_count = macro_names.len();
        assert_eq!(stats.true_worse_count, 0, "true order DP must never be worse");
        stats
    }

    fn true_order_dp_analysis_output(&self, stats: &TrueOrderDpAnalysisStats) {
        let output_improvement_average = if stats.true_better_count == 0 {
            0.0
        } else {
            stats.output_improvement_sum as f64 / stats.true_better_count as f64
        };
        let reachable_state_average = if stats.reachable_state_task_count == 0 {
            0.0
        } else {
            stats.reachable_state_sum as f64 / stats.reachable_state_task_count as f64
        };
        let dp_time_ratio = if stats.current_dp_us == 0 {
            0.0
        } else {
            stats.true_dp_us as f64 / stats.current_dp_us as f64
        };
        let current_per_candidate_us = if stats.candidate_count == 0 { 0.0 } else {
            stats.current_dp_us as f64 / stats.candidate_count as f64
        };
        let true_per_candidate_us = if stats.candidate_count == 0 { 0.0 } else {
            stats.true_dp_us as f64 / stats.candidate_count as f64
        };
        let current_per_task_us = if stats.task_count == 0 { 0.0 } else {
            stats.current_dp_us as f64 / stats.task_count as f64
        };
        let true_per_task_us = if stats.task_count == 0 { 0.0 } else {
            stats.true_dp_us as f64 / stats.task_count as f64
        };
        let estimated_current_30000x6_us = current_per_candidate_us * 30000.0 * 6.0;
        let estimated_true_30000x6_us = true_per_candidate_us * 30000.0 * 6.0;
        eprintln!(
            r#"{}{{"input_N":{},"input_M":{},"input_T":{},"analysis_target":"b_top6_normal_and_macro_greedy_search_orders","macro_count":{},"order_count":{},"base_order_count":{},"search_order_count":{},"target_task_count":{},"candidate_count":{},"true_better_count":{},"equal_count":{},"true_worse_count":{},"output_improvement_sum":{},"output_improvement_max":{},"output_improvement_average":{:.6},"expanded_improvement_sum":{},"expanded_improvement_max":{},"improved_macro_count":{},"improved_order_count":{},"final_dir_different_count":{},"intermediate_dir_different_task_count":{},"reachable_state_average":{:.6},"multiple_parent_task_count":{},"current_transition_build_us":{},"true_transition_build_us":{},"current_dp_us":{},"true_dp_us":{},"dp_time_ratio":{:.6},"current_per_candidate_us":{:.6},"true_per_candidate_us":{:.6},"current_per_task_us":{:.6},"true_per_task_us":{:.6},"estimated_current_30000x6_us":{:.3},"estimated_true_30000x6_us":{:.3}}}"#,
            TRUE_ORDER_DP_ANALYSIS_PREFIX,
            self.input.n,
            self.input.m,
            self.input.t,
            stats.macro_count,
            stats.order_count,
            stats.base_order_count,
            stats.search_order_count,
            stats.task_count,
            stats.candidate_count,
            stats.true_better_count,
            stats.equal_count,
            stats.true_worse_count,
            stats.output_improvement_sum,
            stats.output_improvement_max,
            output_improvement_average,
            stats.expanded_improvement_sum,
            stats.expanded_improvement_max,
            stats.improved_macro_names.len(),
            stats.improved_order_count,
            stats.final_dir_different_count,
            stats.intermediate_dir_different_task_count,
            reachable_state_average,
            stats.multiple_parent_task_count,
            stats.current_transition_build_us,
            stats.true_transition_build_us,
            stats.current_dp_us,
            stats.true_dp_us,
            dp_time_ratio,
            current_per_candidate_us,
            true_per_candidate_us,
            current_per_task_us,
            true_per_task_us,
            estimated_current_30000x6_us,
            estimated_true_30000x6_us,
        );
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


    fn build_true_order_dp_candidate(
        &mut self,
        source: Option<&MacroGreedySearchResult>,
        graph: &[Vec<usize>],
        baseline_eval: Option<CandidateEvaluation>,
    ) -> Option<Vec<char>> {
        let total_start = Instant::now();
        self.true_order_dp_candidate_stats = TrueOrderDpCandidateStats {
            enabled: ENABLE_TRUE_ORDER_DP_CANDIDATE,
            baseline_score: baseline_eval.map_or(self.input.t * self.input.m, |eval| eval.score),
            ..TrueOrderDpCandidateStats::default()
        };
        let source = match source {
            Some(source) => source,
            None => {
                self.true_order_dp_candidate_stats.fallback = true;
                self.true_order_dp_candidate_stats.unreachable = true;
                return None;
            }
        };
        let macro_ops = match fixed_macro_candidates_for_n(self.input.n)
            .iter()
            .find(|&&(name, _, _)| name == source.macro_name)
            .map(|&(_, ops, _)| ops)
        {
            Some(ops) => ops,
            None => {
                self.true_order_dp_candidate_stats.fallback = true;
                self.true_order_dp_candidate_stats.parent_restore_failed = true;
                return None;
            }
        };

        let transition_start = Instant::now();
        let matrix = self.build_true_fixed_macro_transition_matrix_for_analysis(macro_ops, graph);
        self.true_order_dp_candidate_stats.transition_time_us =
            transition_start.elapsed().as_micros() as u64;

        let dp_start = Instant::now();
        let restored = self.restore_true_fixed_macro_order_dp(
            &source.order,
            &matrix,
        );
        self.true_order_dp_candidate_stats.dp_time_us =
            dp_start.elapsed().as_micros() as u64;
        let (predicted_output, predicted_expanded, pickup_dirs, end_dirs) = match restored {
            Some(value) => value,
            None => {
                self.true_order_dp_candidate_stats.fallback = true;
                self.true_order_dp_candidate_stats.unreachable = true;
                self.true_order_dp_candidate_stats.build_time_us =
                    total_start.elapsed().as_micros() as u64;
                return None;
            }
        };
        self.true_order_dp_candidate_stats.predicted_output = predicted_output;
        self.true_order_dp_candidate_stats.predicted_expanded = predicted_expanded;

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
                self.true_order_dp_candidate_stats.fallback = true;
                self.true_order_dp_candidate_stats.parent_restore_failed = true;
                self.true_order_dp_candidate_stats.reconstruct_time_us =
                    reconstruct_start.elapsed().as_micros() as u64;
                self.true_order_dp_candidate_stats.build_time_us =
                    total_start.elapsed().as_micros() as u64;
                return None;
            }
        };
        self.true_order_dp_candidate_stats.reconstruct_time_us =
            reconstruct_start.elapsed().as_micros() as u64;

        let validate_start = Instant::now();
        let eval = self.evaluate_candidate(&candidate);
        self.true_order_dp_candidate_stats.validate_time_us =
            validate_start.elapsed().as_micros() as u64;
        self.true_order_dp_candidate_stats.actual_output = candidate.len();
        self.true_order_dp_candidate_stats.actual_expanded = eval.expanded;
        self.true_order_dp_candidate_stats.score = eval.score;
        self.true_order_dp_candidate_stats.safe = eval.safe;
        self.true_order_dp_candidate_stats.gain =
            self.true_order_dp_candidate_stats.baseline_score as isize - eval.score as isize;
        self.true_order_dp_candidate_stats.mismatch =
            predicted_output != candidate.len() || predicted_expanded != eval.expanded;
        self.true_order_dp_candidate_stats.built = true;
        self.true_order_dp_candidate_stats.build_time_us =
            total_start.elapsed().as_micros() as u64;

        if self.true_order_dp_candidate_stats.mismatch || !eval.safe {
            self.true_order_dp_candidate_stats.fallback = true;
            return None;
        }
        Some(candidate)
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
                .entry(macro_key.clone())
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
            let (previous, op) = result.prev[cur]?;
            ops.push(op);
            cur = previous;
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
                    .entry(macro_key.clone())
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
        let mut prev: Vec<Option<(usize, char)>> = vec![None; state_count];
        let mut heap = BinaryHeap::new();

        dist[start_state] = (0, 0);
        heap.push(Reverse((0usize, 0usize, start_state)));

        while let Some(Reverse((out_cost, expanded_cost, state))) = heap.pop() {
            if dist[state] != (out_cost, expanded_cost) {
                continue;
            }

            let pos = state / 4;
            let dir = state % 4;

            let mut transitions = Vec::with_capacity(4);
            let next_pos = self.step_forward(pos, dir, graph);
            transitions.push(('F', next_pos, dir, 1usize));
            transitions.push(('R', pos, (dir + 1) % 4, 1usize));
            transitions.push(('L', pos, (dir + 3) % 4, 1usize));
            let (macro_pos, macro_dir) =
                self.apply_fixed_macro_to_state(pos, dir, macro_ops, graph);
            transitions.push(('P', macro_pos, macro_dir, macro_ops.len()));

            for (op, next_pos, next_dir, expanded_add) in transitions {
                let next_state = next_pos * 4 + next_dir;
                let next_cost = (out_cost + 1, expanded_cost + expanded_add);
                if next_cost < dist[next_state] {
                    dist[next_state] = next_cost;
                    prev[next_state] = Some((state, op));
                    heap.push(Reverse((next_cost.0, next_cost.1, next_state)));
                }
            }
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
            let (p, op) = result.prev[cur].expect("fixed macro path must be reachable");
            ops.push(op);
            cur = p;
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
        self.macro_btop6_stats.selected =
            select_macro_greedy_search || select_true_order_dp || select_macro_reselect;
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
            && (!existing_after_macro_reselect_eval.safe
                || macro_union_eval.score < existing_after_macro_reselect_eval.score);
        self.macro_union_stats.selected = select_macro_union;
        self.macro_union_stats.selected_b_only = select_macro_union && self.macro_union_stats.best_b_only;
        self.macro_union_stats.selected_fixed_only =
            select_macro_union && self.macro_union_stats.best_fixed_only;
        self.macro_union_stats.selected_both = select_macro_union && self.macro_union_stats.best_both;
        if select_macro_union {
            self.macro_greedy_stats.selected = false;
            self.macro_greedy_search_stats.selected = false;
            self.true_order_dp_candidate_stats.selected = false;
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

    fn generate_structured_macro_candidates() -> Vec<StructuredMacroCandidate> {
        let families: [(&str, &str, usize); 7] = [
            ("F^k", "", 0),
            ("F^kR", "R", 0),
            ("F^kL", "L", 0),
            ("F^kRF", "R", 1),
            ("F^kLF", "L", 1),
            ("F^kRFF", "R", 2),
            ("F^kLFF", "L", 2),
        ];
        let mut seen = HashSet::new();
        let mut candidates = Vec::new();
        for &(family, rotation_type, trailing_f_count) in &families {
            for k in STRUCTURED_MACRO_K_MIN..=STRUCTURED_MACRO_K_MAX {
                let mut macro_ops = vec!['F'; k];
                if !rotation_type.is_empty() {
                    macro_ops.push(rotation_type.chars().next().unwrap());
                }
                macro_ops.extend(std::iter::repeat('F').take(trailing_f_count));
                let macro_name: String = macro_ops.iter().collect();
                if !seen.insert(macro_name.clone()) {
                    continue;
                }
                let overlaps_existing_45 = FIXED_MACRO_CANDIDATES
                    .iter()
                    .any(|&(name, _, _)| name == macro_name);
                let candidate_index = candidates.len();
                candidates.push(StructuredMacroCandidate {
                    candidate_index,
                    macro_name,
                    macro_ops,
                    family,
                    k,
                    total_length: k + usize::from(!rotation_type.is_empty()) + trailing_f_count,
                    max_f_run: k.max(trailing_f_count),
                    rotation_count: usize::from(!rotation_type.is_empty()),
                    rotation_type: if rotation_type.is_empty() { "none" } else { rotation_type },
                    trailing_f_count,
                    overlaps_existing_45,
                });
            }
        }
        candidates
    }

    fn analyze_structured_macro_candidates(
        &mut self,
        order: &[usize],
        existing_records: &[FixedMacroCandidateAnalysisRecord],
    ) -> Vec<StructuredMacroAnalysisRecord> {
        let graph = self.build_graph();
        let candidates = Self::generate_structured_macro_candidates();
        let mut records = Vec::with_capacity(candidates.len());

        let mut existing_safe: Vec<(usize, usize, &str)> = existing_records
            .iter()
            .filter(|record| record.safe)
            .map(|record| (record.score, record.macro_index, record.macro_name))
            .collect();
        existing_safe.sort_by_key(|&(score, index, _)| (score, index));
        let existing_best_score = existing_safe.first().map_or(0, |row| row.0);
        let existing_sixth_score = existing_safe.get(5).map_or(0, |row| row.0);
        let existing_top6: Vec<&str> = existing_safe.iter().take(6).map(|row| row.2).collect();
        let existing_rank_by_name: HashMap<&str, usize> = existing_safe
            .iter()
            .enumerate()
            .map(|(rank, row)| (row.2, rank + 1))
            .collect();

        for candidate in candidates {
            let answer = self.build_fixed_macro_candidate(order, &candidate.macro_ops, &graph);
            let simulation = self.simulate_ops(&answer);
            let completed = simulation.completed_count == self.input.m;
            let slack = self.input.t as isize - simulation.expanded as isize;
            let safe = answer.len() <= self.input.t && simulation.expanded <= self.input.t && completed;
            let score = self.score_from_values(simulation.completed_count, answer.len());

            let mut single_union = existing_safe.clone();
            if !candidate.overlaps_existing_45 && safe {
                single_union.push((score, fixed_macro_candidates_for_n(self.input.n).len() + candidate.candidate_index, ""));
                single_union.sort_by_key(|&(row_score, index, _)| (row_score, index));
            }
            let single_enters_top6 = !candidate.overlaps_existing_45
                && safe
                && single_union.iter().take(6).any(|row| row.1 == fixed_macro_candidates_for_n(self.input.n).len() + candidate.candidate_index);
            let displaced_existing_macro = if single_enters_top6 {
                existing_top6
                    .iter()
                    .find(|&&name| !single_union.iter().take(6).any(|row| row.2 == name))
                    .copied()
                    .unwrap_or("")
                    .to_string()
            } else {
                String::new()
            };

            records.push(StructuredMacroAnalysisRecord {
                existing_45_rank: existing_rank_by_name
                    .get(candidate.macro_name.as_str())
                    .copied()
                    .unwrap_or(0),
                updates_existing_best: !candidate.overlaps_existing_45
                    && safe
                    && score < existing_best_score,
                enters_existing_top6: single_enters_top6,
                existing_45_best_score: existing_best_score,
                existing_45_sixth_score: existing_sixth_score,
                score_delta_vs_existing_45_sixth: score as isize - existing_sixth_score as isize,
                displaced_existing_macro,
                candidate,
                safe,
                score,
                completed,
                v: simulation.completed_count,
                a: answer.len(),
                expanded: simulation.expanded,
                slack,
                structured_rank: 0,
                union_rank: 0,
            });
        }

        let mut structured_ranked: Vec<(usize, usize)> = records
            .iter()
            .filter(|record| record.safe)
            .map(|record| (record.score, record.candidate.candidate_index))
            .collect();
        structured_ranked.sort_by_key(|&(score, index)| (score, index));
        for (rank, &(_, index)) in structured_ranked.iter().enumerate() {
            records[index].structured_rank = rank + 1;
        }

        let mut union_ranked: Vec<(usize, usize, String)> = existing_safe
            .iter()
            .map(|&(score, index, name)| (score, index, name.to_string()))
            .collect();
        for record in &records {
            if record.safe && !record.candidate.overlaps_existing_45 {
                union_ranked.push((
                    record.score,
                    fixed_macro_candidates_for_n(self.input.n).len() + record.candidate.candidate_index,
                    record.candidate.macro_name.clone(),
                ));
            }
        }
        union_ranked.sort_by_key(|row| (row.0, row.1));
        let union_rank_by_name: HashMap<String, usize> = union_ranked
            .iter()
            .enumerate()
            .map(|(rank, row)| (row.2.clone(), rank + 1))
            .collect();
        for record in &mut records {
            record.union_rank = union_rank_by_name
                .get(record.candidate.macro_name.as_str())
                .copied()
                .unwrap_or(0);
        }

        records
    }

    fn structured_macro_analysis_output(
        &self,
        records: &[StructuredMacroAnalysisRecord],
    ) {
        for record in records {
            eprintln!(
                r#"{}{{"input_N":{},"input_M":{},"input_T":{},"candidate_index":{},"macro":"{}","family":"{}","k":{},"total_length":{},"max_f_run":{},"rotation_count":{},"rotation_type":"{}","trailing_f_count":{},"overlaps_existing_45":{},"safe":{},"score":{},"completed":{},"V":{},"M":{},"A":{},"expanded":{},"slack":{},"structured_rank":{},"structured_is_best":{},"structured_is_top6":{},"union_rank":{},"union_is_best":{},"union_is_top6":{},"existing_45_rank":{},"updates_existing_45_best":{},"enters_existing_45_top6":{},"existing_45_best_score":{},"existing_45_sixth_score":{},"score_delta_vs_existing_45_sixth":{},"displaced_existing_macro":"{}"}}"#,
                STRUCTURED_MACRO_ANALYSIS_PREFIX,
                self.input.n,
                self.input.m,
                self.input.t,
                record.candidate.candidate_index,
                record.candidate.macro_name,
                record.candidate.family,
                record.candidate.k,
                record.candidate.total_length,
                record.candidate.max_f_run,
                record.candidate.rotation_count,
                record.candidate.rotation_type,
                record.candidate.trailing_f_count,
                record.candidate.overlaps_existing_45,
                record.safe,
                record.score,
                record.completed,
                record.v,
                self.input.m,
                record.a,
                record.expanded,
                record.slack,
                record.structured_rank,
                record.structured_rank == 1,
                record.structured_rank > 0 && record.structured_rank <= 6,
                record.union_rank,
                record.union_rank == 1,
                record.union_rank > 0 && record.union_rank <= 6,
                record.existing_45_rank,
                record.updates_existing_best,
                record.enters_existing_top6,
                record.existing_45_best_score,
                record.existing_45_sixth_score,
                record.score_delta_vs_existing_45_sixth,
                record.displaced_existing_macro,
            );
        }
    }

    fn fixed_macro_candidate_analysis_output(&self) {
        for record in &self.fixed_macro_candidate_analysis_records {
            let macro_length = record.macro_name.len();
            let macro_f_count = record.macro_name.chars().filter(|&c| c == 'F').count();
            let macro_r_count = record.macro_name.chars().filter(|&c| c == 'R').count();
            let macro_l_count = record.macro_name.chars().filter(|&c| c == 'L').count();
            let mut macro_longest_f_run = 0usize;
            let mut current_f_run = 0usize;
            for c in record.macro_name.chars() {
                if c == 'F' {
                    current_f_run += 1;
                    macro_longest_f_run = macro_longest_f_run.max(current_f_run);
                } else {
                    current_f_run = 0;
                }
            }
            eprintln!(
                r#"FIXED_MACRO_ANALYSIS	{{"input_N":{},"input_M":{},"input_T":{},"macro_index":{},"macro":"{}","macro_length":{},"macro_f_count":{},"macro_longest_f_run":{},"macro_r_count":{},"macro_l_count":{},"safe":{},"score":{},"rank":{},"is_top6":{},"is_best":{},"completed":{},"A":{},"expanded":{},"slack":{}}}"#,
                self.input.n,
                self.input.m,
                self.input.t,
                record.macro_index,
                record.macro_name,
                macro_length,
                macro_f_count,
                macro_longest_f_run,
                macro_r_count,
                macro_l_count,
                record.safe,
                record.score,
                record.rank,
                record.rank > 0 && record.rank <= 6,
                record.rank == 1,
                record.completed,
                record.a,
                record.expanded,
                record.slack,
            );
        }
    }


    fn enumerate_dynamic_macro_shapes() -> Vec<DynamicMacroShape> {
        let mut result = Vec::new();
        for len in DYNAMIC_MACRO_MIN_LEN..=DYNAMIC_MACRO_MAX_LEN {
            result.push(DynamicMacroShape {
                prefix_f: len,
                rotation: None,
                suffix_f: 0,
            });
            for &rotation in &['R', 'L'] {
                for rotation_pos in 0..len {
                    result.push(DynamicMacroShape {
                        prefix_f: rotation_pos,
                        rotation: Some(rotation),
                        suffix_f: len - rotation_pos - 1,
                    });
                }
            }
        }
        let unique: HashSet<String> = result.iter().map(DynamicMacroShape::to_name).collect();
        assert_eq!(result.len(), DYNAMIC_MACRO_EXPECTED_CANDIDATE_COUNT);
        assert_eq!(unique.len(), result.len());
        result
    }

    fn evaluate_dynamic_macro_for_b(
        &self,
        order: &[usize],
        shape: &DynamicMacroShape,
        graph: &[Vec<usize>],
    ) -> CandidateEvaluation {
        let ops = shape.to_ops();
        let candidate = self.build_fixed_macro_candidate(order, &ops, graph);
        self.evaluate_candidate(&candidate)
    }

    fn enumerate_and_evaluate_dynamic_macros(
        &self,
        order: &[usize],
        graph: &[Vec<usize>],
        stats: &mut DynamicMacroSearchStats,
    ) -> Vec<DynamicMacroEvaluatedEntry> {
        let enum_start = Instant::now();
        let shapes = Self::enumerate_dynamic_macro_shapes();
        stats.enum_time_us = enum_start.elapsed().as_micros() as u64;
        stats.candidate_count = shapes.len();

        let eval_start = Instant::now();
        let mut entries = Vec::with_capacity(shapes.len());
        for shape in shapes {
            let eval = self.evaluate_dynamic_macro_for_b(order, &shape, graph);
            if eval.safe {
                stats.safe_count += 1;
                entries.push(DynamicMacroEvaluatedEntry { shape, eval });
            } else {
                stats.unsafe_count += 1;
            }
        }
        stats.evaluation_time_us = eval_start.elapsed().as_micros() as u64;
        entries.sort_by(|a, b| {
            (
                a.eval.score,
                a.eval.a,
                a.eval.expanded,
                a.shape.to_name(),
            )
                .cmp(&(
                    b.eval.score,
                    b.eval.a,
                    b.eval.expanded,
                    b.shape.to_name(),
                ))
        });
        entries
    }

    fn build_dynamic_macro_seeds(
        &self,
        shapes: &[DynamicMacroShape],
        graph: &[Vec<usize>],
    ) -> Vec<MacroGreedySeed> {
        let mut seeds = Vec::new();
        for shape in shapes {
            let ops_owned = shape.to_ops();
            let name_owned = shape.to_name();
            let macro_ops: &'static [char] = Box::leak(ops_owned.into_boxed_slice());
            let name: &'static str = Box::leak(name_owned.into_boxed_str());
            let order = self.build_macro_greedy_order(macro_ops, graph);
            let candidate = self.build_fixed_macro_candidate(&order, macro_ops, graph);
            let eval = self.evaluate_candidate(&candidate);
            if eval.safe {
                seeds.push(MacroGreedySeed {
                    name,
                    macro_ops,
                    order,
                    candidate,
                    eval,
                });
            }
        }
        seeds
    }

    fn build_true_order_dp_candidate_for_dynamic(
        &mut self,
        source: &MacroGreedySearchResult,
        macro_ops: &[char],
        graph: &[Vec<usize>],
    ) -> Option<Vec<char>> {
        let matrix = self.build_true_fixed_macro_transition_matrix_for_analysis(macro_ops, graph);
        let (predicted_output, predicted_expanded, pickup_dirs, end_dirs) =
            self.restore_true_fixed_macro_order_dp(&source.order, &matrix)?;
        let candidate = self.reconstruct_true_fixed_macro_candidate(
            &source.order,
            macro_ops,
            graph,
            &pickup_dirs,
            &end_dirs,
        )?;
        let eval = self.evaluate_candidate(&candidate);
        if eval.safe
            && candidate.len() == predicted_output
            && eval.expanded == predicted_expanded
        {
            Some(candidate)
        } else {
            None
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

    fn run_dynamic_single_c_series(
        input: &Input,
        start: Instant,
        shape: &DynamicMacroShape,
    ) -> DynamicCSeriesResult {
        let series_start = Instant::now();
        let name = shape.to_name();
        let mut solver = Solver::new(Self::dynamic_macro_seed(&name), start, input.clone());
        let graph = solver.build_graph();

        let build_start = Instant::now();
        let seeds = solver.build_dynamic_macro_seeds(std::slice::from_ref(shape), &graph);
        let build_time_us = build_start.elapsed().as_micros() as u64;
        let Some(seed) = seeds.first() else {
            return DynamicCSeriesResult {
                score: input.t * input.m,
                best_macro: name,
                candidate_count: 0,
                true_dp_selected: false,
                elapsed_us: series_start.elapsed().as_micros() as u64,
                build_time_us,
                search_time_us: 0,
                true_dp_time_us: 0,
                safe: false,
                completed: false,
                a: 0,
                expanded: 0,
                slack: input.t as isize,
            };
        };

        let search_start = Instant::now();
        let search_result = solver.analyze_macro_greedy_search(&seeds, &graph);
        let search_time_us = search_start.elapsed().as_micros() as u64;
        let Some(search_result) = search_result else {
            let eval = seed.eval;
            return DynamicCSeriesResult {
                score: eval.score,
                best_macro: name,
                candidate_count: 1,
                true_dp_selected: false,
                elapsed_us: series_start.elapsed().as_micros() as u64,
                build_time_us,
                search_time_us,
                true_dp_time_us: 0,
                safe: eval.safe,
                completed: eval.completed,
                a: eval.a,
                expanded: eval.expanded,
                slack: eval.slack,
            };
        };

        let search_eval = solver.evaluate_candidate(&search_result.candidate);
        let true_start = Instant::now();
        let true_candidate =
            solver.build_true_order_dp_candidate_for_dynamic(&search_result, seed.macro_ops, &graph);
        let true_eval = true_candidate
            .as_ref()
            .map(|candidate| solver.evaluate_candidate(candidate));
        let true_dp_time_us = true_start.elapsed().as_micros() as u64;
        let true_selected = true_eval
            .map(|eval| eval.safe && eval.score < search_eval.score)
            .unwrap_or(false);
        let final_eval = if true_selected {
            true_eval.expect("selected true eval must exist")
        } else {
            search_eval
        };
        DynamicCSeriesResult {
            score: final_eval.score,
            best_macro: name,
            candidate_count: 1,
            true_dp_selected: true_selected,
            elapsed_us: series_start.elapsed().as_micros() as u64,
            build_time_us,
            search_time_us,
            true_dp_time_us,
            safe: final_eval.safe,
            completed: final_eval.completed,
            a: final_eval.a,
            expanded: final_eval.expanded,
            slack: final_eval.slack,
        }
    }


    fn suffix_f_run(name: &str) -> usize {
        name.as_bytes().iter().rev().take_while(|&&c| c == b'F').count()
    }

    fn band_macro_names(band: NBand, limit: usize, insurance: bool) -> Vec<String> {
        let mut result = Vec::new();
        let mut seen = HashSet::new();
        for &name in band.macros().iter().take(limit) {
            if seen.insert(name) { result.push(name.to_string()); }
        }
        if insurance {
            for &name in BAND_FIXED_INSURANCE_MACROS {
                if seen.insert(name) { result.push(name.to_string()); }
            }
        }
        result
    }

    fn run_band_macro_series(
        input: &Input,
        start: Instant,
        base_order: &[usize],
        series_name: &str,
        names: &[String],
    ) -> BandMacroSeriesResult {
        let mut solver = Solver::new(DYNAMIC_MACRO_SEARCH_SEED, start, input.clone());
        let graph = solver.build_graph();
        let fixed45: HashSet<&str> = fixed_macro_candidates_for_n(input.n)
            .iter()
            .map(|&(n, _, _)| n)
            .collect();
        let b_start = Instant::now();
        let mut ranked = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let ops: Vec<char> = name.chars().collect();
            let Some(shape) = DynamicMacroShape::from_ops(&ops) else { continue; };
            let eval = solver.evaluate_dynamic_macro_for_b(base_order, &shape, &graph);
            if eval.safe { ranked.push((eval.score, index, shape)); }
        }
        ranked.sort_by_key(|x| (x.0, x.1));
        let b_eval_time_us = b_start.elapsed().as_micros() as u64;
        let timing = solver.stage_timing_stats.borrow();
        let b_dijkstra_time_us = timing.fixed_macro_dijkstra_us;
        let b_transition_time_us = timing.transition_matrix_build_us;
        drop(timing);
        let top6: Vec<DynamicMacroShape> = ranked.iter().take(6).map(|x| x.2.clone()).collect();
        let top6_names: Vec<String> = top6.iter().map(DynamicMacroShape::to_name).collect();
        let mut result = BandMacroSeriesResult {
            name: series_name.to_string(), candidate_count: names.len(),
            top6_macros: top6_names.join("|"),
            fixed45_overlap_count: top6_names.iter().filter(|n| fixed45.contains(n.as_str())).count(),
            suffix_ge3_count: top6_names.iter().filter(|n| Self::suffix_f_run(n) >= 3).count(),
            score: input.t * input.m, best_b_rank: -1, min_slack: input.t as isize,
            b_eval_time_us, b_dijkstra_time_us, b_transition_time_us, ..BandMacroSeriesResult::default()
        };
        let mut c_results = Vec::new();
        for shape in &top6 {
            let c = Self::run_dynamic_single_c_series(input, start, shape);
            result.c_build_time_us += c.build_time_us;
            result.c_search_time_us += c.search_time_us;
            result.true_dp_time_us += c.true_dp_time_us;
            c_results.push(c);
        }
        c_results.sort_by_key(|c| (c.score, top6_names.iter().position(|n| n == &c.best_macro).unwrap_or(usize::MAX)));
        if let Some(best) = c_results.iter().find(|c| c.safe) {
            result.score = best.score;
            result.best_macro = best.best_macro.clone();
            result.best_b_rank = top6_names.iter().position(|n| n == &best.best_macro).map(|x| x as isize + 1).unwrap_or(-1);
            result.best_outside_fixed45 = !fixed45.contains(best.best_macro.as_str());
            result.completed = best.completed;
            result.v_eq_m = best.completed;
            result.a_le_t = best.a <= input.t;
            result.expanded_le_t = best.expanded <= input.t;
            result.min_slack = best.slack;
        } else { result.fallback = true; }
        result
    }

    fn run_band_macro_analysis(
        &self,
        base_order: &[usize],
        baseline_score: usize,
        baseline_best_macro: &str,
    ) -> BandMacroAnalysisStats {
        let experiment_start = Instant::now();
        let band = NBand::from_n(self.input.n);
        let compact_names = Self::band_macro_names(band, BAND_COMPACT_COUNT, false);
        let medium_names = Self::band_macro_names(band, BAND_MEDIUM_COUNT, false);
        let full_names = Self::band_macro_names(band, BAND_FULL_COUNT, false);
        let insured_names = Self::band_macro_names(band, BAND_MEDIUM_COUNT, true);
        let baseline_eval = self.evaluate_candidate(&self.answer);
        let baseline_top6: Vec<&str> = self
            .macro_btop6_stats
            .macros
            .split('|')
            .filter(|name| !name.is_empty())
            .collect();
        let fixed45: HashSet<&str> = fixed_macro_candidates_for_n(self.input.n)
            .iter()
            .map(|&(name, _, _)| name)
            .collect();
        let baseline_timing = self.stage_timing_stats.borrow();
        let baseline = BandMacroSeriesResult {
            name: "baseline".to_string(),
            candidate_count: fixed_macro_candidates_for_n(self.input.n).len(),
            top6_macros: self.macro_btop6_stats.macros.clone(),
            fixed45_overlap_count: baseline_top6
                .iter()
                .filter(|name| fixed45.contains(**name))
                .count(),
            suffix_ge3_count: baseline_top6
                .iter()
                .filter(|name| Self::suffix_f_run(name) >= 3)
                .count(),
            score: baseline_score,
            best_macro: baseline_best_macro.to_string(),
            best_b_rank: self.macro_btop6_stats.best_b_rank as isize,
            best_outside_fixed45: false,
            b_eval_time_us: baseline_timing.b_fixed_macro_45_us,
            b_dijkstra_time_us: baseline_timing.fixed_macro_dijkstra_us,
            b_transition_time_us: baseline_timing.transition_matrix_build_us,
            c_build_time_us: baseline_timing.c_btop6_build_us,
            c_search_time_us: baseline_timing.c_btop6_search_us,
            true_dp_time_us: 0,
            completed: baseline_eval.completed,
            v_eq_m: baseline_eval.completed,
            a_le_t: baseline_eval.a <= self.input.t,
            expanded_le_t: baseline_eval.expanded <= self.input.t,
            min_slack: baseline_eval.slack,
            ..BandMacroSeriesResult::default()
        };
        drop(baseline_timing);
        let compact = Self::run_band_macro_series(&self.input, self.start, base_order, "compact", &compact_names);
        let medium = Self::run_band_macro_series(&self.input, self.start, base_order, "medium", &medium_names);
        let full = Self::run_band_macro_series(&self.input, self.start, base_order, "full", &full_names);
        let insured = Self::run_band_macro_series(&self.input, self.start, base_order, "insured", &insured_names);
        let mut best = &baseline;
        for candidate in [&compact, &medium, &full, &insured] {
            if candidate.completed && candidate.score < best.score { best = candidate; }
        }
        let best_series = best.name.clone();
        let best_macro = best.best_macro.clone();
        let best_b_rank = best.best_b_rank;
        let best_outside_fixed45 = best.best_outside_fixed45;
        BandMacroAnalysisStats {
            enabled: true, version: BAND_MACRO_VERSION.to_string(), n_band: band.name().to_string(),
            compact_count: compact_names.len(), medium_count: medium_names.len(), full_count: full_names.len(),
            insurance_count: BAND_FIXED_INSURANCE_MACROS.len(), recommended_count: insured_names.len(),
            baseline, compact, medium, full, insured,
            best_series, best_macro, best_b_rank, best_outside_fixed45,
            experiment_total_time_us: experiment_start.elapsed().as_micros() as u64,
        }
    }

    fn band_macro_result_output(&self, stats: &BandMacroAnalysisStats) {
        fn json_string(value: &str) -> String {
            let mut escaped = String::with_capacity(value.len() + 2);
            escaped.push('"');
            for c in value.chars() {
                match c {
                    '"' => escaped.push_str("\\\""),
                    '\\' => escaped.push_str("\\\\"),
                    '\n' => escaped.push_str("\\n"),
                    '\r' => escaped.push_str("\\r"),
                    '\t' => escaped.push_str("\\t"),
                    c if c.is_control() => {
                        use std::fmt::Write;
                        let _ = write!(escaped, "\\u{:04x}", c as u32);
                    }
                    c => escaped.push(c),
                }
            }
            escaped.push('"');
            escaped
        }

        fn push_series_fields(
            fields: &mut Vec<String>,
            prefix: &str,
            series: &BandMacroSeriesResult,
            baseline_score: usize,
        ) {
            let gain = baseline_score as isize - series.score as isize;
            fields.push(format!("\"{prefix}_score\":{}", series.score));
            fields.push(format!("\"{prefix}_gain\":{gain}"));
            fields.push(format!(
                "\"{prefix}_candidate_count\":{}",
                series.candidate_count
            ));
            fields.push(format!(
                "\"{prefix}_fixed45_overlap_count\":{}",
                series.fixed45_overlap_count
            ));
            fields.push(format!(
                "\"{prefix}_suffix_ge3_count\":{}",
                series.suffix_ge3_count
            ));
            fields.push(format!(
                "\"{prefix}_top6_macros\":{}",
                json_string(&series.top6_macros)
            ));
            fields.push(format!(
                "\"{prefix}_best_macro\":{}",
                json_string(&series.best_macro)
            ));
            fields.push(format!(
                "\"{prefix}_best_b_rank\":{}",
                series.best_b_rank
            ));
            fields.push(format!(
                "\"{prefix}_best_outside_fixed45\":{}",
                series.best_outside_fixed45
            ));
            fields.push(format!(
                "\"{prefix}_b_eval_time_us\":{}",
                series.b_eval_time_us
            ));
            fields.push(format!(
                "\"{prefix}_b_dijkstra_time_us\":{}",
                series.b_dijkstra_time_us
            ));
            fields.push(format!(
                "\"{prefix}_b_transition_time_us\":{}",
                series.b_transition_time_us
            ));
            fields.push(format!(
                "\"{prefix}_c_build_time_us\":{}",
                series.c_build_time_us
            ));
            fields.push(format!(
                "\"{prefix}_c_search_time_us\":{}",
                series.c_search_time_us
            ));
            fields.push(format!(
                "\"{prefix}_true_dp_time_us\":{}",
                series.true_dp_time_us
            ));
            fields.push(format!(
                "\"{prefix}_completed\":{}",
                series.completed
            ));
            fields.push(format!("\"{prefix}_v_eq_m\":{}", series.v_eq_m));
            fields.push(format!("\"{prefix}_a_le_t\":{}", series.a_le_t));
            fields.push(format!(
                "\"{prefix}_expanded_le_t\":{}",
                series.expanded_le_t
            ));
            fields.push(format!(
                "\"{prefix}_min_slack\":{}",
                series.min_slack
            ));
            fields.push(format!(
                "\"{prefix}_mismatch\":{}",
                series.mismatch
            ));
            fields.push(format!(
                "\"{prefix}_fallback\":{}",
                series.fallback
            ));
        }

        let baseline_score = stats.baseline.score;
        let mut fields = vec![
            format!("\"score\":{baseline_score}"),
            format!("\"input_N\":{}", self.input.n),
            format!("\"input_M\":{}", self.input.m),
            format!("\"input_T\":{}", self.input.t),
            format!("\"band_macro_enabled\":{}", stats.enabled),
            format!(
                "\"band_macro_version\":{}",
                json_string(&stats.version)
            ),
            format!(
                "\"band_macro_n_band\":{}",
                json_string(&stats.n_band)
            ),
            format!(
                "\"band_macro_compact_count\":{}",
                stats.compact_count
            ),
            format!(
                "\"band_macro_medium_count\":{}",
                stats.medium_count
            ),
            format!("\"band_macro_full_count\":{}", stats.full_count),
            format!(
                "\"band_macro_insurance_count\":{}",
                stats.insurance_count
            ),
            format!(
                "\"band_macro_recommended_count\":{}",
                stats.recommended_count
            ),
            format!(
                "\"band_macro_best_series\":{}",
                json_string(&stats.best_series)
            ),
            format!(
                "\"band_macro_best_macro\":{}",
                json_string(&stats.best_macro)
            ),
            format!(
                "\"band_macro_best_b_rank\":{}",
                stats.best_b_rank
            ),
            format!(
                "\"band_macro_best_outside_fixed45\":{}",
                stats.best_outside_fixed45
            ),
            format!(
                "\"band_macro_experiment_total_time_us\":{}",
                stats.experiment_total_time_us
            ),
        ];

        push_series_fields(
            &mut fields,
            "band_macro_baseline",
            &stats.baseline,
            baseline_score,
        );
        push_series_fields(
            &mut fields,
            "band_macro_compact",
            &stats.compact,
            baseline_score,
        );
        push_series_fields(
            &mut fields,
            "band_macro_medium",
            &stats.medium,
            baseline_score,
        );
        push_series_fields(
            &mut fields,
            "band_macro_full",
            &stats.full,
            baseline_score,
        );
        push_series_fields(
            &mut fields,
            "band_macro_insured",
            &stats.insured,
            baseline_score,
        );

        eprintln!("{{{}}}", fields.join(","));
    }

    fn run_dynamic_macro_experiment(
        &self,
        base_order: &[usize],
        fixed_btop6: &[String],
        baseline_score: usize,
        baseline_best_macro: &str,
    ) -> DynamicMacroSearchStats {
        let experiment_start = Instant::now();
        let mut stats = DynamicMacroSearchStats {
            enabled: true,
            version: DYNAMIC_MACRO_SEARCH_VERSION.to_string(),
            min_len: DYNAMIC_MACRO_MIN_LEN,
            max_len: DYNAMIC_MACRO_MAX_LEN,
            fixed_only_score: baseline_score,
            fixed_only_best_macro: baseline_best_macro.to_string(),
            dynamic_only_score: baseline_score,
            union_score: baseline_score,
            min_slack: self.input.t as isize,
            union_invariant_ok: true,
            ..DynamicMacroSearchStats::default()
        };

        let graph = self.build_graph();
        let entries =
            self.enumerate_and_evaluate_dynamic_macros(base_order, &graph, &mut stats);
        {
            let timing = self.stage_timing_stats.borrow();
            stats.b_dijkstra_time_us = timing.fixed_macro_dijkstra_us;
            stats.b_transition_time_us = timing.transition_matrix_build_us;
        }

        let dynamic_entries: Vec<_> = entries.iter().take(6).cloned().collect();
        let dynamic_shapes: Vec<_> = dynamic_entries
            .iter()
            .map(|entry| entry.shape.clone())
            .collect();

        stats.top6_count = dynamic_entries.len();
        stats.top6_macros = dynamic_entries
            .iter()
            .map(|entry| entry.shape.to_name())
            .collect::<Vec<_>>()
            .join("|");
        stats.top6_scores = dynamic_entries
            .iter()
            .map(|entry| entry.eval.score.to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top6_lengths = dynamic_entries
            .iter()
            .map(|entry| entry.shape.len().to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top6_rotations = dynamic_entries
            .iter()
            .map(|entry| entry.shape.rotation.unwrap_or('-').to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top6_prefix_f = dynamic_entries
            .iter()
            .map(|entry| entry.shape.prefix_f.to_string())
            .collect::<Vec<_>>()
            .join("|");
        stats.top6_suffix_f = dynamic_entries
            .iter()
            .map(|entry| entry.shape.suffix_f.to_string())
            .collect::<Vec<_>>()
            .join("|");

        let fixed45: HashSet<String> = fixed_macro_candidates_for_n(self.input.n)
            .iter()
            .map(|&(name, _, _)| name.to_string())
            .collect();
        let fixed_top6_set: HashSet<String> = fixed_btop6.iter().cloned().collect();
        stats.fixed45_overlap_count = dynamic_entries
            .iter()
            .filter(|entry| fixed45.contains(&entry.shape.to_name()))
            .count();
        stats.fixed_btop6_overlap_count = dynamic_entries
            .iter()
            .filter(|entry| fixed_top6_set.contains(&entry.shape.to_name()))
            .count();
        stats.top6_suffix_ge3_count = dynamic_entries
            .iter()
            .filter(|entry| entry.shape.suffix_f >= 3)
            .count();
        stats.top6_suffix_max = dynamic_entries
            .iter()
            .map(|entry| entry.shape.suffix_f)
            .max()
            .unwrap_or(0);
        if !dynamic_entries.is_empty() {
            stats.top6_prefix_mean_x1000 =
                dynamic_entries.iter().map(|entry| entry.shape.prefix_f).sum::<usize>()
                    * 1000
                    / dynamic_entries.len();
            stats.top6_suffix_mean_x1000 =
                dynamic_entries.iter().map(|entry| entry.shape.suffix_f).sum::<usize>()
                    * 1000
                    / dynamic_entries.len();
        }

        let mut dynamic_results = Vec::new();
        for shape in &dynamic_shapes {
            let result = Self::run_dynamic_single_c_series(&self.input, self.start, shape);
            stats.dynamic_only_c_build_time_us += result.build_time_us;
            stats.dynamic_only_c_search_time_us += result.search_time_us;
            stats.dynamic_only_c_true_dp_time_us += result.true_dp_time_us;
            dynamic_results.push(result);
        }
        dynamic_results.sort_by(|a, b| {
            (
                a.score,
                a.best_macro.as_str(),
            )
                .cmp(&(b.score, b.best_macro.as_str()))
        });

        if let Some(best) = dynamic_results.iter().find(|result| result.safe) {
            stats.dynamic_only_score = best.score;
            stats.dynamic_only_best_macro = best.best_macro.clone();
            stats.dynamic_only_true_dp_selected = best.true_dp_selected;
            stats.dynamic_only_best_b_rank = dynamic_entries
                .iter()
                .position(|entry| entry.shape.to_name() == best.best_macro)
                .map(|index| index as isize + 1)
                .unwrap_or(-1);
            stats.dynamic_only_best_outside_fixed45 =
                !fixed45.contains(&best.best_macro);
            stats.dynamic_only_gain_vs_fixed =
                baseline_score as isize - best.score as isize;
            stats.completed = best.completed;
            stats.v_eq_m = best.completed;
            stats.a_le_t = best.a <= self.input.t;
            stats.expanded_le_t = best.expanded <= self.input.t;
            stats.min_slack = best.slack;
        } else {
            stats.fallback = true;
        }

        let merge_start = Instant::now();
        let dynamic_best = dynamic_results.iter().find(|result| result.safe);
        let fixed_wins = dynamic_best
            .map(|result| baseline_score <= result.score)
            .unwrap_or(true);
        if fixed_wins {
            stats.union_score = baseline_score;
            stats.union_best_macro = baseline_best_macro.to_string();
            stats.union_best_source = if dynamic_best
                .map(|result| result.score == baseline_score
                    && result.best_macro == baseline_best_macro)
                .unwrap_or(false)
            {
                "duplicate".to_string()
            } else {
                "fixed".to_string()
            };
        } else if let Some(best) = dynamic_best {
            stats.union_score = best.score;
            stats.union_best_macro = best.best_macro.clone();
            stats.union_best_source = if fixed_top6_set.contains(&best.best_macro) {
                "duplicate".to_string()
            } else {
                "dynamic".to_string()
            };
        }
        stats.union_candidate_count =
            1 + dynamic_results.iter().filter(|result| result.safe).count();
        stats.union_gain_vs_fixed =
            baseline_score as isize - stats.union_score as isize;
        stats.union_gain_vs_dynamic =
            stats.dynamic_only_score as isize - stats.union_score as isize;
        stats.union_invariant_ok =
            stats.union_score <= baseline_score
                && stats.union_score <= stats.dynamic_only_score;
        assert!(stats.union_invariant_ok);
        stats.union_merge_time_us = merge_start.elapsed().as_micros() as u64;

        stats.mismatch = false;
        stats.experiment_total_time_us = experiment_start.elapsed().as_micros() as u64;
        stats
    }


    fn enumerate_task_local_macro_candidates() -> Vec<TaskLocalMacroCandidate> {
        let mut candidates = Vec::new();
        let mut seen = HashSet::new();
        let mut push_candidate = |ops: Vec<char>,
                                  rotation_count: usize,
                                  prefix_f: usize,
                                  middle_f: usize,
                                  suffix_f: usize,
                                  rotation_sequence: String| {
            let name: String = ops.iter().collect();
            if seen.insert(name.clone()) {
                candidates.push(TaskLocalMacroCandidate {
                    name,
                    ops,
                    rotation_count,
                    prefix_f,
                    middle_f,
                    suffix_f,
                    rotation_sequence,
                });
            }
        };

        for len in TASK_LOCAL_PROXY_MIN_LEN..=TASK_LOCAL_PROXY_MAX_LEN {
            push_candidate(vec!['F'; len], 0, len, 0, 0, String::new());

            for &rotation in &['R', 'L'] {
                for prefix_f in 0..len {
                    let suffix_f = len - prefix_f - 1;
                    if prefix_f + suffix_f == 0 {
                        continue;
                    }
                    let mut ops = vec!['F'; prefix_f];
                    ops.push(rotation);
                    ops.extend(std::iter::repeat('F').take(suffix_f));
                    push_candidate(
                        ops,
                        1,
                        prefix_f,
                        0,
                        suffix_f,
                        rotation.to_string(),
                    );
                }
            }

            if len >= 3 {
                for &first_rotation in &['R', 'L'] {
                    for &second_rotation in &['R', 'L'] {
                        for prefix_f in 0..=len - 2 {
                            for middle_f in 0..=len - 2 - prefix_f {
                                let suffix_f = len - 2 - prefix_f - middle_f;
                                if prefix_f + middle_f + suffix_f == 0 {
                                    continue;
                                }
                                let mut ops = vec!['F'; prefix_f];
                                ops.push(first_rotation);
                                ops.extend(std::iter::repeat('F').take(middle_f));
                                ops.push(second_rotation);
                                ops.extend(std::iter::repeat('F').take(suffix_f));
                                push_candidate(
                                    ops,
                                    2,
                                    prefix_f,
                                    middle_f,
                                    suffix_f,
                                    format!("{}{}", first_rotation, second_rotation),
                                );
                            }
                        }
                    }
                }
            }
        }

        candidates
    }

    fn floor_sqrt(value: usize) -> usize {
        let mut result = 0usize;
        while (result + 1) <= value / (result + 1) {
            result += 1;
        }
        result.max(1)
    }

    fn evaluate_task_local_proxy_entries(
        &self,
        candidates: &[TaskLocalMacroCandidate],
        base_order: &[usize],
        graph: &[Vec<usize>],
        stats: &mut TaskLocalProxyStats,
    ) -> Vec<TaskLocalProxyEntry> {
        let evaluation_start = Instant::now();
        let dijkstra_before = self.stage_timing_stats.borrow().fixed_macro_dijkstra_us;
        let mut entries = Vec::with_capacity(candidates.len());

        for (candidate_index, candidate) in candidates.iter().enumerate() {
            let mut entry = TaskLocalProxyEntry {
                candidate_index,
                name: candidate.name.clone(),
                rotation_count: candidate.rotation_count,
                ..TaskLocalProxyEntry::default()
            };

            let local_start = Instant::now();
            for task in &self.input.tasks {
                for start_dir in 0..4 {
                    let costs = self.fixed_macro_costs_to_target_by_dir(
                        task.ball,
                        start_dir,
                        task.basket,
                        &candidate.ops,
                        graph,
                    );
                    for end_dir in 0..4 {
                        let (output_cost, expanded_cost) = costs[end_dir];
                        if output_cost == usize::MAX || expanded_cost == usize::MAX {
                            continue;
                        }
                        // The robot already holds the ball at pickup. Only the delivery S
                        // belongs to this task-local pickup-to-delivery interval.
                        entry.local_output_sum += (output_cost + 1) as u128;
                        entry.local_expanded_sum += (expanded_cost + 1) as u128;
                        entry.reachable_direction_pairs += 1;
                    }
                }
            }
            stats.local_time_us += local_start.elapsed().as_micros() as u64;

            let connection_start = Instant::now();
            for pair in base_order.windows(2) {
                let from = self.input.tasks[pair[0]].basket;
                let to = self.input.tasks[pair[1]].ball;
                for start_dir in 0..4 {
                    let costs = self.fixed_macro_costs_to_target_by_dir(
                        from,
                        start_dir,
                        to,
                        &candidate.ops,
                        graph,
                    );
                    for end_dir in 0..4 {
                        let (output_cost, expanded_cost) = costs[end_dir];
                        if output_cost == usize::MAX || expanded_cost == usize::MAX {
                            continue;
                        }
                        entry.connection_output_sum += output_cost as u128;
                        entry.connection_expanded_sum += expanded_cost as u128;
                    }
                }
            }
            stats.connection_time_us += connection_start.elapsed().as_micros() as u64;
            entries.push(entry);
        }

        let dijkstra_after = self.stage_timing_stats.borrow().fixed_macro_dijkstra_us;
        stats.dijkstra_time_us = dijkstra_after.saturating_sub(dijkstra_before);
        stats.eval_time_us = evaluation_start.elapsed().as_micros() as u64;
        entries
    }

    fn task_local_proxy_top_names(
        entries: &[TaskLocalProxyEntry],
        lambda_kind: usize,
        m: usize,
    ) -> Vec<String> {
        let factor = match lambda_kind {
            0 => 0usize,
            1 => m.max(1),
            2 => Self::floor_sqrt(m),
            3 => 1usize,
            _ => unreachable!(),
        };
        let mut indices: Vec<usize> = (0..entries.len()).collect();
        indices.sort_by(|&left, &right| {
            let a = &entries[left];
            let b = &entries[right];
            let weighted = |entry: &TaskLocalProxyEntry| -> (u128, u128) {
                match lambda_kind {
                    0 => (entry.local_output_sum, entry.local_expanded_sum),
                    1 | 2 => (
                        entry.local_output_sum * factor as u128
                            + entry.connection_output_sum,
                        entry.local_expanded_sum * factor as u128
                            + entry.connection_expanded_sum,
                    ),
                    3 => (
                        entry.local_output_sum + entry.connection_output_sum,
                        entry.local_expanded_sum + entry.connection_expanded_sum,
                    ),
                    _ => unreachable!(),
                }
            };
            weighted(a)
                .cmp(&weighted(b))
                .then_with(|| a.candidate_index.cmp(&b.candidate_index))
                .then_with(|| a.name.cmp(&b.name))
        });
        indices
            .into_iter()
            .take(TASK_LOCAL_PROXY_TOP_K)
            .map(|index| entries[index].name.clone())
            .collect()
    }

    fn macro_rotation_count(name: &str) -> usize {
        name.bytes().filter(|&byte| byte == b'R' || byte == b'L').count()
    }

    fn run_named_macro_c_series(
        input: &Input,
        start: Instant,
        name: &str,
    ) -> DynamicCSeriesResult {
        let series_start = Instant::now();
        let mut solver = Solver::new(Self::dynamic_macro_seed(name), start, input.clone());
        let graph = solver.build_graph();
        let macro_ops_owned: Vec<char> = name.chars().collect();
        let macro_ops: &'static [char] = Box::leak(macro_ops_owned.into_boxed_slice());
        let macro_name: &'static str = Box::leak(name.to_string().into_boxed_str());

        let build_start = Instant::now();
        let order = solver.build_macro_greedy_order(macro_ops, &graph);
        let candidate = solver.build_fixed_macro_candidate(&order, macro_ops, &graph);
        let eval = solver.evaluate_candidate(&candidate);
        let build_time_us = build_start.elapsed().as_micros() as u64;
        if !eval.safe {
            return DynamicCSeriesResult {
                score: input.t * input.m,
                best_macro: name.to_string(),
                candidate_count: 0,
                true_dp_selected: false,
                elapsed_us: series_start.elapsed().as_micros() as u64,
                build_time_us,
                search_time_us: 0,
                true_dp_time_us: 0,
                safe: false,
                completed: false,
                a: 0,
                expanded: 0,
                slack: input.t as isize,
            };
        }
        let seed = MacroGreedySeed {
            name: macro_name,
            macro_ops,
            order,
            candidate,
            eval,
        };

        let search_start = Instant::now();
        let search_result = solver.analyze_macro_greedy_search(std::slice::from_ref(&seed), &graph);
        let search_time_us = search_start.elapsed().as_micros() as u64;
        let Some(search_result) = search_result else {
            return DynamicCSeriesResult {
                score: eval.score,
                best_macro: name.to_string(),
                candidate_count: 1,
                true_dp_selected: false,
                elapsed_us: series_start.elapsed().as_micros() as u64,
                build_time_us,
                search_time_us,
                true_dp_time_us: 0,
                safe: eval.safe,
                completed: eval.completed,
                a: eval.a,
                expanded: eval.expanded,
                slack: eval.slack,
            };
        };

        let search_eval = solver.evaluate_candidate(&search_result.candidate);
        let true_start = Instant::now();
        let true_candidate =
            solver.build_true_order_dp_candidate_for_dynamic(&search_result, macro_ops, &graph);
        let true_eval = true_candidate
            .as_ref()
            .map(|candidate| solver.evaluate_candidate(candidate));
        let true_dp_time_us = true_start.elapsed().as_micros() as u64;
        let true_selected = true_eval
            .map(|candidate_eval| candidate_eval.safe && candidate_eval.score < search_eval.score)
            .unwrap_or(false);
        let final_eval = if true_selected {
            true_eval.expect("selected true DP evaluation must exist")
        } else {
            search_eval
        };
        DynamicCSeriesResult {
            score: final_eval.score,
            best_macro: name.to_string(),
            candidate_count: 1,
            true_dp_selected: true_selected,
            elapsed_us: series_start.elapsed().as_micros() as u64,
            build_time_us,
            search_time_us,
            true_dp_time_us,
            safe: final_eval.safe,
            completed: final_eval.completed,
            a: final_eval.a,
            expanded: final_eval.expanded,
            slack: final_eval.slack,
        }
    }

    fn run_task_local_stage2_series(
        input: &Input,
        start: Instant,
        base_order: &[usize],
        series_name: &str,
        names: &[String],
    ) -> TaskLocalSeriesResult {
        let mut solver = Solver::new(DYNAMIC_MACRO_SEARCH_SEED, start, input.clone());
        let graph = solver.build_graph();
        let current45: HashSet<&str> = fixed_macro_candidates_for_n(input.n)
            .iter()
            .map(|&(name, _, _)| name)
            .collect();

        let mut ranked = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let ops: Vec<char> = name.chars().collect();
            let candidate = solver.build_fixed_macro_candidate(base_order, &ops, &graph);
            let eval = solver.evaluate_candidate(&candidate);
            if eval.safe {
                ranked.push((eval.score, eval.a, eval.expanded, index, name.clone()));
            }
        }
        ranked.sort_by(|a, b| (a.0, a.1, a.2, a.3).cmp(&(b.0, b.1, b.2, b.3)));
        let top6_names: Vec<String> = ranked
            .iter()
            .take(6)
            .map(|entry| entry.4.clone())
            .collect();

        let mut result = TaskLocalSeriesResult {
            name: series_name.to_string(),
            topk_count: names.len(),
            topk_macros: names.join("|"),
            topk_rotation2_count: names
                .iter()
                .filter(|name| Self::macro_rotation_count(name) == 2)
                .count(),
            b_candidate_count: ranked.len(),
            b_top6_macros: top6_names.join("|"),
            b_top6_rotation2_count: top6_names
                .iter()
                .filter(|name| Self::macro_rotation_count(name) == 2)
                .count(),
            b_score: ranked.first().map(|entry| entry.0).unwrap_or(input.t * input.m),
            c_score: input.t * input.m,
            best_b_rank: -1,
            slack: input.t as isize,
            ..TaskLocalSeriesResult::default()
        };

        let mut c_results = Vec::new();
        for name in &top6_names {
            let c_result = Self::run_named_macro_c_series(input, start, name);
            result.c_build_time_us += c_result.build_time_us;
            result.c_search_time_us += c_result.search_time_us;
            result.true_dp_time_us += c_result.true_dp_time_us;
            c_results.push(c_result);
        }
        c_results.sort_by_key(|candidate| {
            (
                candidate.score,
                top6_names
                    .iter()
                    .position(|name| name == &candidate.best_macro)
                    .unwrap_or(usize::MAX),
            )
        });

        if let Some(best) = c_results.iter().find(|candidate| candidate.safe) {
            result.c_score = best.score;
            result.best_macro = best.best_macro.clone();
            result.best_b_rank = top6_names
                .iter()
                .position(|name| name == &best.best_macro)
                .map(|index| index as isize + 1)
                .unwrap_or(-1);
            result.best_rotation_count = Self::macro_rotation_count(&best.best_macro);
            result.best_outside_current45 = !current45.contains(best.best_macro.as_str());
            result.true_dp_selected = best.true_dp_selected;
            result.safe = best.safe;
            result.completed = best.completed;
            result.a = best.a;
            result.expanded = best.expanded;
            result.slack = best.slack;
        } else {
            result.fallback = true;
        }
        result
    }

    fn wall_feature_stats(input: &Input) -> WallFeatureStats {
        let horizontal_wall_count = input
            .v
            .iter()
            .map(|row| row.bytes().filter(|&byte| byte == b'1').count())
            .sum::<usize>();
        let vertical_wall_count = input
            .h
            .iter()
            .map(|row| row.bytes().filter(|&byte| byte == b'1').count())
            .sum::<usize>();
        let wall_count = horizontal_wall_count + vertical_wall_count;
        let possible_wall_count = 2 * input.n * (input.n - 1);
        let open_edge_count = possible_wall_count.saturating_sub(wall_count);

        let mut degree_counts = [0usize; 5];
        let mut straight_corridor_cell_count = 0usize;
        let mut corner_cell_count = 0usize;
        for i in 0..input.n {
            for j in 0..input.n {
                let up = i > 0 && input.h[i - 1].as_bytes()[j] == b'0';
                let down = i + 1 < input.n && input.h[i].as_bytes()[j] == b'0';
                let left = j > 0 && input.v[i].as_bytes()[j - 1] == b'0';
                let right = j + 1 < input.n && input.v[i].as_bytes()[j] == b'0';
                let degree = [up, down, left, right]
                    .iter()
                    .filter(|&&open| open)
                    .count();
                degree_counts[degree] += 1;
                if degree == 2 {
                    if (up && down) || (left && right) {
                        straight_corridor_cell_count += 1;
                    } else {
                        corner_cell_count += 1;
                    }
                }
            }
        }

        WallFeatureStats {
            horizontal_wall_count,
            vertical_wall_count,
            wall_count,
            possible_wall_count,
            wall_density_x10000: if possible_wall_count == 0 {
                0
            } else {
                wall_count * 10000 / possible_wall_count
            },
            degree0_cell_count: degree_counts[0],
            degree1_cell_count: degree_counts[1],
            degree2_cell_count: degree_counts[2],
            degree3_cell_count: degree_counts[3],
            degree4_cell_count: degree_counts[4],
            open_edge_count,
            dead_end_count: degree_counts[1],
            corridor_cell_count: degree_counts[2],
            straight_corridor_cell_count,
            corner_cell_count,
        }
    }

    fn run_rot2_fixed_expansion_analysis(
        input: &Input,
        start: Instant,
        base_order: &[usize],
        baseline_score: usize,
        baseline_best_macro: &str,
    ) -> Rot2FixedExpansionStats {
        let total_start = Instant::now();
        let current45: Vec<String> = fixed_macro_candidates_for_n(input.n)
            .iter()
            .map(|&(name, _, _)| name.to_string())
            .collect();
        let current45_set: HashSet<&str> = current45.iter().map(String::as_str).collect();

        let mut names = current45.clone();
        let mut seen: HashSet<String> = current45.iter().cloned().collect();
        let mut duplicate_count = 0usize;
        for &name in ROT2_FIXED_CANDIDATES {
            if seen.insert(name.to_string()) {
                names.push(name.to_string());
            } else {
                duplicate_count += 1;
            }
        }
        let added_set: HashSet<&str> = ROT2_FIXED_CANDIDATES.iter().copied().collect();

        let mut solver = Solver::new(DYNAMIC_MACRO_SEARCH_SEED, start, input.clone());
        let graph = solver.build_graph();
        let dijkstra_before = solver.stage_timing_stats.borrow().fixed_macro_dijkstra_us;
        let transition_before = solver.stage_timing_stats.borrow().transition_matrix_build_us;
        let b_start = Instant::now();
        let mut ranked = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let ops: Vec<char> = name.chars().collect();
            let candidate = solver.build_fixed_macro_candidate(base_order, &ops, &graph);
            let eval = solver.evaluate_candidate(&candidate);
            if eval.safe {
                ranked.push((eval.score, eval.a, eval.expanded, index, name.clone()));
            }
        }
        let b_eval_time_us = b_start.elapsed().as_micros() as u64;
        let timing = solver.stage_timing_stats.borrow().clone();
        let dijkstra_time_us = timing
            .fixed_macro_dijkstra_us
            .saturating_sub(dijkstra_before);
        let transition_time_us = timing
            .transition_matrix_build_us
            .saturating_sub(transition_before);
        ranked.sort_by(|a, b| (a.0, a.1, a.2, a.3).cmp(&(b.0, b.1, b.2, b.3)));
        let top6_names: Vec<String> = ranked
            .iter()
            .take(6)
            .map(|entry| entry.4.clone())
            .collect();

        let mut c_results = Vec::new();
        let mut c_build_time_us = 0u64;
        let mut c_search_time_us = 0u64;
        let mut true_dp_time_us = 0u64;
        for name in &top6_names {
            let result = Self::run_named_macro_c_series(input, start, name);
            c_build_time_us += result.build_time_us;
            c_search_time_us += result.search_time_us;
            true_dp_time_us += result.true_dp_time_us;
            c_results.push(result);
        }
        c_results.sort_by_key(|candidate| {
            (
                candidate.score,
                top6_names
                    .iter()
                    .position(|name| name == &candidate.best_macro)
                    .unwrap_or(usize::MAX),
            )
        });

        let mut stats = Rot2FixedExpansionStats {
            enabled: true,
            version: ROT2_FIXED_EXPANSION_VERSION.to_string(),
            added_count: ROT2_FIXED_CANDIDATES.len(),
            total_candidate_count: names.len(),
            duplicate_count,
            candidates: ROT2_FIXED_CANDIDATES.join("|"),
            candidate_lengths: ROT2_FIXED_CANDIDATES
                .iter()
                .map(|name| name.len().to_string())
                .collect::<Vec<_>>()
                .join("|"),
            candidate_rotation_sequences: ROT2_FIXED_CANDIDATES
                .iter()
                .map(|name| {
                    name.chars()
                        .filter(|&ch| ch == 'R' || ch == 'L')
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("|"),
            b_top6_macros: top6_names.join("|"),
            b_top6_rot2_count: top6_names
                .iter()
                .filter(|name| Self::macro_rotation_count(name) == 2)
                .count(),
            b_top6_added_count: top6_names
                .iter()
                .filter(|name| added_set.contains(name.as_str()))
                .count(),
            added_b_top6_count: top6_names
                .iter()
                .filter(|name| added_set.contains(name.as_str()))
                .count(),
            b_best_score: ranked.first().map(|entry| entry.0).unwrap_or(input.t * input.m),
            baseline_score,
            expanded_score: baseline_score,
            expanded_gain_vs_baseline: 0,
            expanded_best_b_rank: -1,
            union_score: baseline_score,
            union_gain_vs_baseline: 0,
            union_gain_vs_expanded: 0,
            union_best_source: "baseline".to_string(),
            union_best_macro: baseline_best_macro.to_string(),
            union_invariant_ok: true,
            b_eval_time_us,
            dijkstra_time_us,
            transition_time_us,
            c_build_time_us,
            c_search_time_us,
            true_dp_time_us,
            min_slack: input.t as isize,
            wall: Self::wall_feature_stats(input),
            ..Rot2FixedExpansionStats::default()
        };

        if let Some(best) = c_results.iter().find(|candidate| candidate.safe) {
            stats.expanded_score = best.score;
            stats.expanded_gain_vs_baseline =
                baseline_score as isize - best.score as isize;
            stats.expanded_best_macro = best.best_macro.clone();
            stats.expanded_best_b_rank = top6_names
                .iter()
                .position(|name| name == &best.best_macro)
                .map(|index| index as isize + 1)
                .unwrap_or(-1);
            stats.expanded_best_from_added =
                added_set.contains(best.best_macro.as_str());
            stats.true_dp_selected = best.true_dp_selected;
            stats.added_c_best_macro = if stats.expanded_best_from_added {
                best.best_macro.clone()
            } else {
                String::new()
            };
            stats.added_final_best = stats.expanded_best_from_added;
            stats.current45_final_best =
                current45_set.contains(best.best_macro.as_str());
            stats.safe = best.safe;
            stats.completed = best.completed;
            stats.v_eq_m = best.completed;
            stats.a_le_t = best.a <= input.t;
            stats.expanded_le_t = best.expanded <= input.t;
            stats.min_slack = best.slack;
            stats.built = true;

            if best.score < baseline_score {
                stats.union_score = best.score;
                stats.union_best_source = "expanded".to_string();
                stats.union_best_macro = best.best_macro.clone();
            } else {
                stats.union_score = baseline_score;
                stats.union_best_source = if best.score == baseline_score {
                    "baseline_tie".to_string()
                } else {
                    "baseline".to_string()
                };
            }
        } else {
            stats.fallback = true;
        }

        stats.union_gain_vs_baseline =
            baseline_score as isize - stats.union_score as isize;
        stats.union_gain_vs_expanded =
            stats.expanded_score as isize - stats.union_score as isize;
        stats.union_invariant_ok = stats.union_score <= baseline_score
            && stats.union_score <= stats.expanded_score;
        assert!(stats.union_invariant_ok);
        stats.total_time_us = total_start.elapsed().as_micros() as u64;
        stats
    }


    fn rot2_reselect_sets_for_n(n: usize) -> (&'static [&'static str], &'static [&'static str], &'static [&'static str], &'static str) {
        if n <= BAND_SMALL_MAX_N {
            (ROT2_RESELECT_SMALL_FREQUENCY, ROT2_RESELECT_SMALL_GAIN, ROT2_RESELECT_SMALL_BALANCED, "small")
        } else if n <= BAND_MEDIUM_MAX_N {
            (ROT2_RESELECT_MEDIUM_FREQUENCY, ROT2_RESELECT_MEDIUM_GAIN, ROT2_RESELECT_MEDIUM_BALANCED, "medium")
        } else {
            (ROT2_RESELECT_LARGE_FREQUENCY, ROT2_RESELECT_LARGE_GAIN, ROT2_RESELECT_LARGE_BALANCED, "large")
        }
    }

    fn rot2_reselect_candidate_counts(input: &Input, names: &[String]) -> (usize, usize, usize, usize, usize) {
        let current: HashSet<&str> = fixed_macro_candidates_for_n(input.n).iter().map(|&(name, _, _)| name).collect();
        let added: HashSet<&str> = ROT2_FIXED_CANDIDATES.iter().copied().collect();
        let mut rotations = [0usize; 3];
        for name in names {
            let r = Self::macro_rotation_count(name).min(2);
            rotations[r] += 1;
        }
        (
            rotations[0], rotations[1], rotations[2],
            names.iter().filter(|name| current.contains(name.as_str())).count(),
            names.iter().filter(|name| added.contains(name.as_str())).count(),
        )
    }

    fn run_rot2_reselect_analysis(
        input: &Input,
        start: Instant,
        base_order: &[usize],
        baseline_score: usize,
        baseline_best_macro: &str,
    ) -> Rot2ReselectStats {
        let total_start = Instant::now();
        let (frequency_raw, gain_raw, balanced_raw, band) = Self::rot2_reselect_sets_for_n(input.n);
        let frequency_names: Vec<String> = frequency_raw.iter().map(|name| (*name).to_string()).collect();
        let gain_names: Vec<String> = gain_raw.iter().map(|name| (*name).to_string()).collect();
        let balanced_names: Vec<String> = balanced_raw.iter().map(|name| (*name).to_string()).collect();
        assert_eq!(frequency_names.len(), 45);
        assert_eq!(gain_names.len(), 45);
        assert_eq!(balanced_names.len(), 45);

        let mut expanded_names: Vec<String> = fixed_macro_candidates_for_n(input.n)
            .iter().map(|&(name, _, _)| name.to_string()).collect();
        let mut seen: HashSet<String> = expanded_names.iter().cloned().collect();
        for &name in ROT2_FIXED_CANDIDATES {
            if seen.insert(name.to_string()) { expanded_names.push(name.to_string()); }
        }

        let frequency = Self::run_task_local_stage2_series(input, start, base_order, "frequency", &frequency_names);
        let gain = Self::run_task_local_stage2_series(input, start, base_order, "gain", &gain_names);
        let balanced = Self::run_task_local_stage2_series(input, start, base_order, "balanced", &balanced_names);
        let expanded65 = Self::run_task_local_stage2_series(input, start, base_order, "expanded65", &expanded_names);

        let (f0,f1,f2,fc,fa)=Self::rot2_reselect_candidate_counts(input,&frequency_names);
        let (g0,g1,g2,gc,ga)=Self::rot2_reselect_candidate_counts(input,&gain_names);
        let (b0,b1,b2,bc,ba)=Self::rot2_reselect_candidate_counts(input,&balanced_names);

        let baseline_frequency_union_score = baseline_score.min(frequency.c_score);
        let baseline_gain_union_score = baseline_score.min(gain.c_score);
        let baseline_balanced_union_score = baseline_score.min(balanced.c_score);
        let three_set_union_score = frequency.c_score.min(gain.c_score).min(balanced.c_score);
        let all_union_score = baseline_score.min(three_set_union_score).min(expanded65.c_score);
        let all_union_best_source = if all_union_score == baseline_score { "baseline" }
            else if all_union_score == frequency.c_score { "frequency" }
            else if all_union_score == gain.c_score { "gain" }
            else if all_union_score == balanced.c_score { "balanced" }
            else { "expanded65" }.to_string();
        let invariant_ok = all_union_score <= baseline_score
            && all_union_score <= frequency.c_score
            && all_union_score <= gain.c_score
            && all_union_score <= balanced.c_score
            && all_union_score <= expanded65.c_score;
        assert!(invariant_ok);

        Rot2ReselectStats {
            enabled: true,
            version: ROT2_RESELECT_VERSION.to_string(),
            n_band: band.to_string(),
            baseline_score,
            baseline_best_macro: baseline_best_macro.to_string(),
            frequency, gain, balanced, expanded65,
            frequency_candidate_count: frequency_names.len(),
            frequency_rotation0_count: f0, frequency_rotation1_count: f1, frequency_rotation2_count: f2,
            frequency_current45_retained_count: fc, frequency_added20_retained_count: fa,
            gain_candidate_count: gain_names.len(),
            gain_rotation0_count: g0, gain_rotation1_count: g1, gain_rotation2_count: g2,
            gain_current45_retained_count: gc, gain_added20_retained_count: ga,
            balanced_candidate_count: balanced_names.len(),
            balanced_rotation0_count: b0, balanced_rotation1_count: b1, balanced_rotation2_count: b2,
            balanced_current45_retained_count: bc, balanced_added20_retained_count: ba,
            frequency_candidates: frequency_names.join("|"),
            gain_candidates: gain_names.join("|"),
            balanced_candidates: balanced_names.join("|"),
            baseline_frequency_union_score,
            baseline_gain_union_score,
            baseline_balanced_union_score,
            three_set_union_score,
            all_union_score,
            all_union_gain: baseline_score as isize - all_union_score as isize,
            all_union_best_source,
            invariant_ok,
            total_time_us: total_start.elapsed().as_micros() as u64,
        }
    }

    fn rot2_reselect_result_output(&self, stats: &Rot2ReselectStats) {
        fn js(v: &str) -> String { format!("{:?}", v) }
        fn push_series(fields: &mut Vec<String>, prefix: &str, s: &TaskLocalSeriesResult, baseline: usize, t: usize) {
            fields.push(format!("\"{}_score\":{}", prefix, s.c_score));
            fields.push(format!("\"{}_gain\":{}", prefix, baseline as isize - s.c_score as isize));
            fields.push(format!("\"{}_b_top6_macros\":{}", prefix, js(&s.b_top6_macros)));
            fields.push(format!("\"{}_best_macro\":{}", prefix, js(&s.best_macro)));
            fields.push(format!("\"{}_best_b_rank\":{}", prefix, s.best_b_rank));
            fields.push(format!("\"{}_best_rotation_count\":{}", prefix, s.best_rotation_count));
            fields.push(format!("\"{}_best_outside_current45\":{}", prefix, s.best_outside_current45));
            fields.push(format!("\"{}_true_dp_selected\":{}", prefix, s.true_dp_selected));
            fields.push(format!("\"{}_built\":{}", prefix, !s.fallback));
            fields.push(format!("\"{}_safe\":{}", prefix, s.safe));
            fields.push(format!("\"{}_fallback\":{}", prefix, s.fallback));
            fields.push(format!("\"{}_completed\":{}", prefix, s.completed));
            fields.push(format!("\"{}_v_eq_m\":{}", prefix, s.completed));
            fields.push(format!("\"{}_a_le_t\":{}", prefix, s.a <= t));
            fields.push(format!("\"{}_expanded_le_t\":{}", prefix, s.slack >= 0));
            fields.push(format!("\"{}_min_slack\":{}", prefix, s.slack));
            fields.push(format!("\"{}_c_build_time_us\":{}", prefix, s.c_build_time_us));
            fields.push(format!("\"{}_c_search_time_us\":{}", prefix, s.c_search_time_us));
            fields.push(format!("\"{}_true_dp_time_us\":{}", prefix, s.true_dp_time_us));
        }
        let mut fields = vec![
            format!("\"score\":{}", stats.all_union_score),
            format!("\"input_N\":{}", self.input.n),
            format!("\"input_M\":{}", self.input.m),
            format!("\"input_T\":{}", self.input.t),
            format!("\"rot2_reselect_enabled\":{}", stats.enabled),
            format!("\"rot2_reselect_version\":{}", js(&stats.version)),
            format!("\"rot2_reselect_n_band\":{}", js(&stats.n_band)),
            format!("\"rot2_reselect_baseline_score\":{}", stats.baseline_score),
            format!("\"rot2_reselect_baseline_best_macro\":{}", js(&stats.baseline_best_macro)),
            format!("\"rot2_reselect_frequency_candidate_count\":{}", stats.frequency_candidate_count),
            format!("\"rot2_reselect_frequency_rotation0_count\":{}", stats.frequency_rotation0_count),
            format!("\"rot2_reselect_frequency_rotation1_count\":{}", stats.frequency_rotation1_count),
            format!("\"rot2_reselect_frequency_rotation2_count\":{}", stats.frequency_rotation2_count),
            format!("\"rot2_reselect_frequency_current45_retained_count\":{}", stats.frequency_current45_retained_count),
            format!("\"rot2_reselect_frequency_added20_retained_count\":{}", stats.frequency_added20_retained_count),
            format!("\"rot2_reselect_gain_candidate_count\":{}", stats.gain_candidate_count),
            format!("\"rot2_reselect_gain_rotation0_count\":{}", stats.gain_rotation0_count),
            format!("\"rot2_reselect_gain_rotation1_count\":{}", stats.gain_rotation1_count),
            format!("\"rot2_reselect_gain_rotation2_count\":{}", stats.gain_rotation2_count),
            format!("\"rot2_reselect_gain_current45_retained_count\":{}", stats.gain_current45_retained_count),
            format!("\"rot2_reselect_gain_added20_retained_count\":{}", stats.gain_added20_retained_count),
            format!("\"rot2_reselect_balanced_candidate_count\":{}", stats.balanced_candidate_count),
            format!("\"rot2_reselect_balanced_rotation0_count\":{}", stats.balanced_rotation0_count),
            format!("\"rot2_reselect_balanced_rotation1_count\":{}", stats.balanced_rotation1_count),
            format!("\"rot2_reselect_balanced_rotation2_count\":{}", stats.balanced_rotation2_count),
            format!("\"rot2_reselect_balanced_current45_retained_count\":{}", stats.balanced_current45_retained_count),
            format!("\"rot2_reselect_balanced_added20_retained_count\":{}", stats.balanced_added20_retained_count),
            format!("\"rot2_reselect_frequency_candidates\":{}", js(&stats.frequency_candidates)),
            format!("\"rot2_reselect_gain_candidates\":{}", js(&stats.gain_candidates)),
            format!("\"rot2_reselect_balanced_candidates\":{}", js(&stats.balanced_candidates)),
            format!("\"rot2_reselect_expanded65_reference_score\":{}", stats.expanded65.c_score),
            format!("\"rot2_reselect_baseline_frequency_union_score\":{}", stats.baseline_frequency_union_score),
            format!("\"rot2_reselect_baseline_gain_union_score\":{}", stats.baseline_gain_union_score),
            format!("\"rot2_reselect_baseline_balanced_union_score\":{}", stats.baseline_balanced_union_score),
            format!("\"rot2_reselect_three_set_union_score\":{}", stats.three_set_union_score),
            format!("\"rot2_reselect_all_union_score\":{}", stats.all_union_score),
            format!("\"rot2_reselect_all_union_gain\":{}", stats.all_union_gain),
            format!("\"rot2_reselect_all_union_best_source\":{}", js(&stats.all_union_best_source)),
            format!("\"rot2_reselect_invariant_ok\":{}", stats.invariant_ok),
            format!("\"rot2_reselect_total_time_us\":{}", stats.total_time_us),
        ];
        push_series(&mut fields, "rot2_reselect_frequency", &stats.frequency, stats.baseline_score, self.input.t);
        push_series(&mut fields, "rot2_reselect_gain", &stats.gain, stats.baseline_score, self.input.t);
        push_series(&mut fields, "rot2_reselect_balanced", &stats.balanced, stats.baseline_score, self.input.t);
        push_series(&mut fields, "rot2_reselect_expanded65", &stats.expanded65, stats.baseline_score, self.input.t);
        eprintln!("{{{}}}", fields.join(","));
    }

    fn rot2_fixed_result_output(&self, stats: &Rot2FixedExpansionStats) {
        fn json_string(value: &str) -> String {
            format!("{:?}", value)
        }
        let wall = &stats.wall;
        let fields = vec![
            format!("\"score\":{}", stats.union_score),
            format!("\"input_N\":{}", self.input.n),
            format!("\"input_M\":{}", self.input.m),
            format!("\"input_T\":{}", self.input.t),
            format!("\"rot2_fixed_enabled\":{}", stats.enabled),
            format!("\"rot2_fixed_version\":{}", json_string(&stats.version)),
            format!("\"rot2_fixed_added_count\":{}", stats.added_count),
            format!("\"rot2_fixed_total_candidate_count\":{}", stats.total_candidate_count),
            format!("\"rot2_fixed_duplicate_count\":{}", stats.duplicate_count),
            format!("\"rot2_fixed_candidates\":{}", json_string(&stats.candidates)),
            format!("\"rot2_fixed_candidate_lengths\":{}", json_string(&stats.candidate_lengths)),
            format!("\"rot2_fixed_candidate_rotation_sequences\":{}", json_string(&stats.candidate_rotation_sequences)),
            format!("\"rot2_fixed_b_top6_macros\":{}", json_string(&stats.b_top6_macros)),
            format!("\"rot2_fixed_b_top6_rot2_count\":{}", stats.b_top6_rot2_count),
            format!("\"rot2_fixed_b_top6_added_count\":{}", stats.b_top6_added_count),
            format!("\"rot2_fixed_b_best_score\":{}", stats.b_best_score),
            format!("\"rot2_fixed_baseline_score\":{}", stats.baseline_score),
            format!("\"rot2_fixed_expanded_score\":{}", stats.expanded_score),
            format!("\"rot2_fixed_expanded_gain_vs_baseline\":{}", stats.expanded_gain_vs_baseline),
            format!("\"rot2_fixed_expanded_best_macro\":{}", json_string(&stats.expanded_best_macro)),
            format!("\"rot2_fixed_expanded_best_b_rank\":{}", stats.expanded_best_b_rank),
            format!("\"rot2_fixed_expanded_best_from_added\":{}", stats.expanded_best_from_added),
            format!("\"rot2_fixed_true_dp_selected\":{}", stats.true_dp_selected),
            format!("\"rot2_fixed_union_score\":{}", stats.union_score),
            format!("\"rot2_fixed_union_gain_vs_baseline\":{}", stats.union_gain_vs_baseline),
            format!("\"rot2_fixed_union_gain_vs_expanded\":{}", stats.union_gain_vs_expanded),
            format!("\"rot2_fixed_union_best_source\":{}", json_string(&stats.union_best_source)),
            format!("\"rot2_fixed_union_best_macro\":{}", json_string(&stats.union_best_macro)),
            format!("\"rot2_fixed_union_invariant_ok\":{}", stats.union_invariant_ok),
            format!("\"rot2_fixed_added_b_top6_count\":{}", stats.added_b_top6_count),
            format!("\"rot2_fixed_added_c_best_macro\":{}", json_string(&stats.added_c_best_macro)),
            format!("\"rot2_fixed_added_final_best\":{}", stats.added_final_best),
            format!("\"rot2_fixed_current45_final_best\":{}", stats.current45_final_best),
            format!("\"rot2_fixed_b_eval_time_us\":{}", stats.b_eval_time_us),
            format!("\"rot2_fixed_dijkstra_time_us\":{}", stats.dijkstra_time_us),
            format!("\"rot2_fixed_transition_time_us\":{}", stats.transition_time_us),
            format!("\"rot2_fixed_c_build_time_us\":{}", stats.c_build_time_us),
            format!("\"rot2_fixed_c_search_time_us\":{}", stats.c_search_time_us),
            format!("\"rot2_fixed_true_dp_time_us\":{}", stats.true_dp_time_us),
            format!("\"rot2_fixed_total_time_us\":{}", stats.total_time_us),
            format!("\"rot2_fixed_built\":{}", stats.built),
            format!("\"rot2_fixed_safe\":{}", stats.safe),
            format!("\"rot2_fixed_mismatch\":{}", stats.mismatch),
            format!("\"rot2_fixed_fallback\":{}", stats.fallback),
            format!("\"rot2_fixed_completed\":{}", stats.completed),
            format!("\"rot2_fixed_v_eq_m\":{}", stats.v_eq_m),
            format!("\"rot2_fixed_a_le_t\":{}", stats.a_le_t),
            format!("\"rot2_fixed_expanded_le_t\":{}", stats.expanded_le_t),
            format!("\"rot2_fixed_min_slack\":{}", stats.min_slack),
            format!("\"input_horizontal_wall_count\":{}", wall.horizontal_wall_count),
            format!("\"input_vertical_wall_count\":{}", wall.vertical_wall_count),
            format!("\"input_wall_count\":{}", wall.wall_count),
            format!("\"input_possible_wall_count\":{}", wall.possible_wall_count),
            format!("\"input_wall_density_x10000\":{}", wall.wall_density_x10000),
            format!("\"input_degree0_cell_count\":{}", wall.degree0_cell_count),
            format!("\"input_degree1_cell_count\":{}", wall.degree1_cell_count),
            format!("\"input_degree2_cell_count\":{}", wall.degree2_cell_count),
            format!("\"input_degree3_cell_count\":{}", wall.degree3_cell_count),
            format!("\"input_degree4_cell_count\":{}", wall.degree4_cell_count),
            format!("\"input_open_edge_count\":{}", wall.open_edge_count),
            format!("\"input_dead_end_count\":{}", wall.dead_end_count),
            format!("\"input_corridor_cell_count\":{}", wall.corridor_cell_count),
            format!("\"input_straight_corridor_cell_count\":{}", wall.straight_corridor_cell_count),
            format!("\"input_corner_cell_count\":{}", wall.corner_cell_count),
        ];
        eprintln!("{{{}}}", fields.join(","));
    }

    fn task_local_best_candidate_stats(
        &self,
        name: &str,
        base_order: &[usize],
        graph: &[Vec<usize>],
    ) -> (isize, usize, usize, usize, usize) {
        let ops: Vec<char> = name.chars().collect();
        let empty: Vec<char> = Vec::new();
        let mut local_gain = 0isize;
        let mut improved_tasks = 0usize;
        let mut improved_pairs = 0usize;
        let mut reachable_pairs = 0usize;

        for task in &self.input.tasks {
            let mut task_improved = false;
            for start_dir in 0..4 {
                let baseline = self.fixed_macro_costs_to_target_by_dir(
                    task.ball,
                    start_dir,
                    task.basket,
                    &empty,
                    graph,
                );
                let selected = self.fixed_macro_costs_to_target_by_dir(
                    task.ball,
                    start_dir,
                    task.basket,
                    &ops,
                    graph,
                );
                for end_dir in 0..4 {
                    if selected[end_dir].0 == usize::MAX {
                        continue;
                    }
                    reachable_pairs += 1;
                    if baseline[end_dir].0 != usize::MAX
                        && selected[end_dir] < baseline[end_dir]
                    {
                        improved_pairs += 1;
                        task_improved = true;
                        local_gain += baseline[end_dir].0 as isize
                            - selected[end_dir].0 as isize;
                    }
                }
            }
            if task_improved {
                improved_tasks += 1;
            }
        }

        let mut connection_cost = 0usize;
        for pair in base_order.windows(2) {
            let from = self.input.tasks[pair[0]].basket;
            let to = self.input.tasks[pair[1]].ball;
            for start_dir in 0..4 {
                let costs =
                    self.fixed_macro_costs_to_target_by_dir(from, start_dir, to, &ops, graph);
                for end_dir in 0..4 {
                    if costs[end_dir].0 != usize::MAX {
                        connection_cost = connection_cost.saturating_add(costs[end_dir].0);
                    }
                }
            }
        }
        (
            local_gain,
            improved_tasks,
            improved_pairs,
            reachable_pairs,
            connection_cost,
        )
    }

    fn run_task_local_proxy_analysis(
        &mut self,
        base_order: &[usize],
        baseline_score: usize,
    ) -> TaskLocalProxyStats {
        let total_start = Instant::now();
        let candidates = Self::enumerate_task_local_macro_candidates();
        let mut stats = TaskLocalProxyStats {
            enabled: true,
            version: TASK_LOCAL_PROXY_VERSION.to_string(),
            candidate_count: candidates.len(),
            rotation0_count: candidates.iter().filter(|candidate| candidate.rotation_count == 0).count(),
            rotation1_count: candidates.iter().filter(|candidate| candidate.rotation_count == 1).count(),
            rotation2_count: candidates.iter().filter(|candidate| candidate.rotation_count == 2).count(),
            baseline_score,
            best_score: baseline_score,
            union_with_baseline_score: baseline_score,
            union_invariant_ok: true,
            min_slack: self.input.t as isize,
            ..TaskLocalProxyStats::default()
        };
        let graph = self.build_graph();
        let entries =
            self.evaluate_task_local_proxy_entries(&candidates, base_order, &graph, &mut stats);

        let lambda0_names = Self::task_local_proxy_top_names(&entries, 0, self.input.m);
        let lambda_inv_m_names = Self::task_local_proxy_top_names(&entries, 1, self.input.m);
        let lambda_inv_sqrt_m_names =
            Self::task_local_proxy_top_names(&entries, 2, self.input.m);
        let lambda1_names = Self::task_local_proxy_top_names(&entries, 3, self.input.m);

        let mut union_names = Vec::new();
        let mut seen = HashSet::new();
        for names in [
            &lambda0_names,
            &lambda_inv_m_names,
            &lambda_inv_sqrt_m_names,
            &lambda1_names,
        ] {
            for name in names {
                if seen.insert(name.clone()) {
                    union_names.push(name.clone());
                }
            }
        }
        stats.union_stage1_count = union_names.len();

        stats.lambda0 = Self::run_task_local_stage2_series(
            &self.input,
            self.start,
            base_order,
            "lambda0",
            &lambda0_names,
        );
        stats.lambda_inv_m = Self::run_task_local_stage2_series(
            &self.input,
            self.start,
            base_order,
            "lambda_inv_m",
            &lambda_inv_m_names,
        );
        stats.lambda_inv_sqrt_m = Self::run_task_local_stage2_series(
            &self.input,
            self.start,
            base_order,
            "lambda_inv_sqrt_m",
            &lambda_inv_sqrt_m_names,
        );
        stats.lambda1 = Self::run_task_local_stage2_series(
            &self.input,
            self.start,
            base_order,
            "lambda1",
            &lambda1_names,
        );
        stats.union = Self::run_task_local_stage2_series(
            &self.input,
            self.start,
            base_order,
            "proxy_union",
            &union_names,
        );

        let series = [
            &stats.lambda0,
            &stats.lambda_inv_m,
            &stats.lambda_inv_sqrt_m,
            &stats.lambda1,
            &stats.union,
        ];
        let mut best_series: Option<&TaskLocalSeriesResult> = None;
        for candidate in series {
            if candidate.safe
                && best_series
                    .map(|current| candidate.c_score < current.c_score)
                    .unwrap_or(true)
            {
                best_series = Some(candidate);
            }
        }

        if let Some(best) = best_series {
            stats.best_score = best.c_score;
            stats.gain = baseline_score as isize - best.c_score as isize;
            stats.best_series = best.name.clone();
            stats.best_macro = best.best_macro.clone();
            stats.best_rotation_count = best.best_rotation_count;
            stats.best_outside_current45 = best.best_outside_current45;
            stats.safe = best.safe;
            stats.completed = best.completed;
            stats.v_eq_m = best.completed;
            stats.a_le_t = best.a <= self.input.t;
            stats.expanded_le_t = best.expanded <= self.input.t;
            stats.min_slack = best.slack;
            stats.built = true;

            let source_sets = [
                ("lambda0", &lambda0_names),
                ("lambda_inv_m", &lambda_inv_m_names),
                ("lambda_inv_sqrt_m", &lambda_inv_sqrt_m_names),
                ("lambda1", &lambda1_names),
            ];
            stats.union_best_proxy_source = source_sets
                .iter()
                .filter(|(_, names)| names.iter().any(|name| name == &stats.union.best_macro))
                .map(|(name, _)| *name)
                .collect::<Vec<_>>()
                .join("|");

            if let Some(candidate) = candidates.iter().find(|candidate| candidate.name == best.best_macro) {
                stats.best_macro_length = candidate.ops.len();
                stats.best_prefix_f = candidate.prefix_f;
                stats.best_middle_f = candidate.middle_f;
                stats.best_suffix_f = candidate.suffix_f;
                stats.best_rotation_sequence = candidate.rotation_sequence.clone();
            }
            let (local_gain, improved_tasks, improved_pairs, reachable_pairs, connection_cost) =
                self.task_local_best_candidate_stats(&best.best_macro, base_order, &graph);
            stats.best_local_gain_sum = local_gain;
            stats.best_improved_task_count = improved_tasks;
            stats.best_improved_direction_pair_count = improved_pairs;
            stats.best_reachable_direction_pair_count = reachable_pairs;
            stats.best_connection_cost = connection_cost;
        } else {
            stats.fallback = true;
        }

        stats.union_with_baseline_score = baseline_score.min(stats.union.c_score);
        stats.union_with_baseline_gain =
            baseline_score as isize - stats.union_with_baseline_score as isize;
        stats.union_invariant_ok = stats.union_with_baseline_score <= baseline_score
            && stats.union_with_baseline_score <= stats.union.c_score;
        assert!(stats.union_invariant_ok);
        stats.total_time_us = total_start.elapsed().as_micros() as u64;
        stats
    }

    fn task_local_proxy_result_output(&self, stats: &TaskLocalProxyStats) {
        fn json_string(value: &str) -> String {
            format!("{:?}", value)
        }
        fn append_series(fields: &mut Vec<String>, prefix: &str, series: &TaskLocalSeriesResult) {
            fields.push(format!("\"{}_topk_count\":{}", prefix, series.topk_count));
            fields.push(format!(
                "\"{}_topk_macros\":{}",
                prefix,
                json_string(&series.topk_macros)
            ));
            fields.push(format!(
                "\"{}_topk_rotation2_count\":{}",
                prefix, series.topk_rotation2_count
            ));
            fields.push(format!(
                "\"{}_b_candidate_count\":{}",
                prefix, series.b_candidate_count
            ));
            fields.push(format!(
                "\"{}_b_top6_macros\":{}",
                prefix,
                json_string(&series.b_top6_macros)
            ));
            fields.push(format!(
                "\"{}_b_top6_rotation2_count\":{}",
                prefix, series.b_top6_rotation2_count
            ));
            fields.push(format!("\"{}_b_score\":{}", prefix, series.b_score));
            fields.push(format!("\"{}_c_score\":{}", prefix, series.c_score));
            fields.push(format!(
                "\"{}_c_best_macro\":{}",
                prefix,
                json_string(&series.best_macro)
            ));
            fields.push(format!(
                "\"{}_c_best_b_rank\":{}",
                prefix, series.best_b_rank
            ));
            fields.push(format!(
                "\"{}_c_best_rotation_count\":{}",
                prefix, series.best_rotation_count
            ));
            fields.push(format!(
                "\"{}_c_best_outside_current45\":{}",
                prefix, series.best_outside_current45
            ));
            fields.push(format!(
                "\"{}_true_dp_selected\":{}",
                prefix, series.true_dp_selected
            ));
            fields.push(format!(
                "\"{}_c_build_time_us\":{}",
                prefix, series.c_build_time_us
            ));
            fields.push(format!(
                "\"{}_c_search_time_us\":{}",
                prefix, series.c_search_time_us
            ));
            fields.push(format!("\"{}_safe\":{}", prefix, series.safe));
        }

        let mut fields = vec![
            format!("\"score\":{}", stats.union_with_baseline_score),
            format!("\"input_N\":{}", self.input.n),
            format!("\"input_M\":{}", self.input.m),
            format!("\"input_T\":{}", self.input.t),
            format!("\"task_local_proxy_enabled\":{}", stats.enabled),
            format!(
                "\"task_local_proxy_version\":{}",
                json_string(&stats.version)
            ),
            format!(
                "\"task_local_proxy_candidate_count\":{}",
                stats.candidate_count
            ),
            format!(
                "\"task_local_proxy_rotation0_count\":{}",
                stats.rotation0_count
            ),
            format!(
                "\"task_local_proxy_rotation1_count\":{}",
                stats.rotation1_count
            ),
            format!(
                "\"task_local_proxy_rotation2_count\":{}",
                stats.rotation2_count
            ),
            format!(
                "\"task_local_proxy_eval_time_us\":{}",
                stats.eval_time_us
            ),
            format!(
                "\"task_local_proxy_local_time_us\":{}",
                stats.local_time_us
            ),
            format!(
                "\"task_local_proxy_connection_time_us\":{}",
                stats.connection_time_us
            ),
            format!(
                "\"task_local_proxy_dijkstra_time_us\":{}",
                stats.dijkstra_time_us
            ),
            format!(
                "\"task_local_proxy_transition_time_us\":{}",
                stats.transition_time_us
            ),
        ];
        append_series(&mut fields, "task_local_lambda0", &stats.lambda0);
        append_series(
            &mut fields,
            "task_local_lambda_inv_m",
            &stats.lambda_inv_m,
        );
        append_series(
            &mut fields,
            "task_local_lambda_inv_sqrt_m",
            &stats.lambda_inv_sqrt_m,
        );
        append_series(&mut fields, "task_local_lambda1", &stats.lambda1);
        append_series(&mut fields, "task_local_union", &stats.union);
        fields.extend([
            format!(
                "\"task_local_union_stage1_count\":{}",
                stats.union_stage1_count
            ),
            format!(
                "\"task_local_union_best_proxy_source\":{}",
                json_string(&stats.union_best_proxy_source)
            ),
            format!(
                "\"task_local_baseline_score\":{}",
                stats.baseline_score
            ),
            format!("\"task_local_best_score\":{}", stats.best_score),
            format!("\"task_local_gain\":{}", stats.gain),
            format!(
                "\"task_local_best_series\":{}",
                json_string(&stats.best_series)
            ),
            format!(
                "\"task_local_best_macro\":{}",
                json_string(&stats.best_macro)
            ),
            format!(
                "\"task_local_best_rotation_count\":{}",
                stats.best_rotation_count
            ),
            format!(
                "\"task_local_best_outside_current45\":{}",
                stats.best_outside_current45
            ),
            format!(
                "\"task_local_union_with_baseline_score\":{}",
                stats.union_with_baseline_score
            ),
            format!(
                "\"task_local_union_with_baseline_gain\":{}",
                stats.union_with_baseline_gain
            ),
            format!(
                "\"task_local_union_invariant_ok\":{}",
                stats.union_invariant_ok
            ),
            format!(
                "\"task_local_best_local_gain_sum\":{}",
                stats.best_local_gain_sum
            ),
            format!(
                "\"task_local_best_improved_task_count\":{}",
                stats.best_improved_task_count
            ),
            format!(
                "\"task_local_best_improved_direction_pair_count\":{}",
                stats.best_improved_direction_pair_count
            ),
            format!(
                "\"task_local_best_reachable_direction_pair_count\":{}",
                stats.best_reachable_direction_pair_count
            ),
            format!(
                "\"task_local_best_connection_cost\":{}",
                stats.best_connection_cost
            ),
            format!(
                "\"task_local_best_macro_length\":{}",
                stats.best_macro_length
            ),
            format!(
                "\"task_local_best_prefix_f\":{}",
                stats.best_prefix_f
            ),
            format!(
                "\"task_local_best_middle_f\":{}",
                stats.best_middle_f
            ),
            format!(
                "\"task_local_best_suffix_f\":{}",
                stats.best_suffix_f
            ),
            format!(
                "\"task_local_best_rotation_sequence\":{}",
                json_string(&stats.best_rotation_sequence)
            ),
            format!("\"task_local_built\":{}", stats.built),
            format!("\"task_local_safe\":{}", stats.safe),
            format!("\"task_local_mismatch\":{}", stats.mismatch),
            format!("\"task_local_fallback\":{}", stats.fallback),
            format!("\"task_local_completed\":{}", stats.completed),
            format!("\"task_local_v_eq_m\":{}", stats.v_eq_m),
            format!("\"task_local_a_le_t\":{}", stats.a_le_t),
            format!(
                "\"task_local_expanded_le_t\":{}",
                stats.expanded_le_t
            ),
            format!("\"task_local_min_slack\":{}", stats.min_slack),
            format!(
                "\"task_local_total_time_us\":{}",
                stats.total_time_us
            ),
        ]);
        eprintln!("{{{}}}", fields.join(","));
    }

    fn run_true_dp_best_insertion_analysis(
        &mut self,
        source: &MacroGreedySearchResult,
        baseline_score: usize,
    ) -> TrueDpBestInsertionStats {
        let total_start = Instant::now();
        let mut stats = TrueDpBestInsertionStats {
            enabled: true,
            baseline_score,
            score: baseline_score,
            last_from: -1,
            last_to: -1,
            ..TrueDpBestInsertionStats::default()
        };
        let graph = self.build_graph();
        let macro_ops = match fixed_macro_candidates_for_n(self.input.n)
            .iter()
            .find(|&&(name, _, _)| name == source.macro_name)
            .map(|&(_, ops, _)| ops)
        {
            Some(ops) => ops,
            None => {
                stats.fallback = true;
                stats.parent_failure = true;
                stats.total_time_us = total_start.elapsed().as_micros() as u64;
                return stats;
            }
        };

        let transition_start = Instant::now();
        let matrix = self.build_true_fixed_macro_transition_matrix_for_analysis(macro_ops, &graph);
        stats.transition_time_us = transition_start.elapsed().as_micros() as u64;

        let dp_start = Instant::now();
        let initial = self.evaluate_true_fixed_macro_order_dp_for_analysis(
            &source.order,
            &matrix.matrix,
        );
        stats.dp_eval_time_us += dp_start.elapsed().as_micros() as u64;
        if !initial.reachable {
            stats.fallback = true;
            stats.unreachable = true;
            stats.total_time_us = total_start.elapsed().as_micros() as u64;
            return stats;
        }
        stats.initial_true_dp_score = initial.output_cost;
        let mut current_order = source.order.clone();
        let mut current_key = (initial.output_cost, initial.expanded_cost);

        let search_start = Instant::now();
        for _ in 0..TRUE_DP_BEST_INSERTION_MAX_PASSES {
            stats.passes += 1;
            let mut best: Option<((usize, usize, usize, usize), Vec<usize>)> = None;
            let m = current_order.len();
            for from in 0..m {
                let task = current_order[from];
                let mut reduced = current_order.clone();
                reduced.remove(from);
                for to in 0..=reduced.len() {
                    if to == from {
                        continue;
                    }
                    stats.trials += 1;
                    let mut candidate_order = reduced.clone();
                    candidate_order.insert(to, task);
                    let dp_start = Instant::now();
                    let eval = self.evaluate_true_fixed_macro_order_dp_for_analysis(
                        &candidate_order,
                        &matrix.matrix,
                    );
                    stats.dp_eval_time_us += dp_start.elapsed().as_micros() as u64;
                    if !eval.reachable {
                        continue;
                    }
                    let key = (eval.output_cost, eval.expanded_cost, from, to);
                    if (eval.output_cost, eval.expanded_cost) >= current_key {
                        continue;
                    }
                    if best.as_ref().map_or(true, |(best_key, _)| key < *best_key) {
                        best = Some((key, candidate_order));
                    }
                }
            }
            let Some((best_key, best_order)) = best else {
                break;
            };
            let gain = current_key.0.saturating_sub(best_key.0);
            if stats.accepted == 0 {
                stats.first_pass_gain = gain;
            }
            stats.last_pass_gain = gain;
            stats.max_single_gain = stats.max_single_gain.max(gain);
            stats.gain_sum += gain;
            stats.accepted += 1;
            stats.last_from = best_key.2 as isize;
            stats.last_to = best_key.3 as isize;
            current_key = (best_key.0, best_key.1);
            current_order = best_order;
        }
        stats.search_time_us = search_start.elapsed().as_micros() as u64;
        stats.final_true_dp_score = current_key.0;
        stats.predicted_output = current_key.0;
        stats.predicted_expanded = current_key.1;

        let reconstruct_start = Instant::now();
        let restored = self.restore_true_fixed_macro_order_dp(&current_order, &matrix);
        let (predicted_output, predicted_expanded, pickup_dirs, end_dirs) = match restored {
            Some(value) => value,
            None => {
                stats.fallback = true;
                stats.parent_failure = true;
                stats.reconstruct_time_us = reconstruct_start.elapsed().as_micros() as u64;
                stats.total_time_us = total_start.elapsed().as_micros() as u64;
                return stats;
            }
        };
        let candidate = match self.reconstruct_true_fixed_macro_candidate(
            &current_order,
            macro_ops,
            &graph,
            &pickup_dirs,
            &end_dirs,
        ) {
            Some(candidate) => candidate,
            None => {
                stats.fallback = true;
                stats.parent_failure = true;
                stats.reconstruct_time_us = reconstruct_start.elapsed().as_micros() as u64;
                stats.total_time_us = total_start.elapsed().as_micros() as u64;
                return stats;
            }
        };
        stats.reconstruct_time_us = reconstruct_start.elapsed().as_micros() as u64;
        stats.predicted_output = predicted_output;
        stats.predicted_expanded = predicted_expanded;

        let validate_start = Instant::now();
        let eval = self.evaluate_candidate(&candidate);
        stats.validate_time_us = validate_start.elapsed().as_micros() as u64;
        stats.actual_output = candidate.len();
        stats.actual_expanded = eval.expanded;
        stats.safe = eval.safe;
        stats.min_slack = eval.slack;
        stats.mismatch = predicted_output != candidate.len()
            || predicted_expanded != eval.expanded;
        stats.built = true;
        stats.selected = eval.safe && !stats.mismatch && eval.score < baseline_score;
        stats.score = if stats.selected { eval.score } else { baseline_score };
        stats.gain = baseline_score as isize - stats.score as isize;
        if stats.mismatch || !eval.safe || eval.score > stats.initial_true_dp_score {
            stats.fallback = true;
            stats.selected = false;
            stats.score = baseline_score;
            stats.gain = 0;
        }
        stats.total_time_us = total_start.elapsed().as_micros() as u64;
        stats
    }

    fn true_dp_best_insertion_result_output(&self, stats: &TrueDpBestInsertionStats) {
        eprintln!(
            r#"{{"score":{},"input_N":{},"input_M":{},"input_T":{},"true_dp_best_insertion_enabled":{},"true_dp_best_insertion_built":{},"true_dp_best_insertion_safe":{},"true_dp_best_insertion_selected":{},"true_dp_best_insertion_baseline_score":{},"true_dp_best_insertion_score":{},"true_dp_best_insertion_gain":{},"true_dp_best_insertion_initial_true_dp_score":{},"true_dp_best_insertion_final_true_dp_score":{},"true_dp_best_insertion_passes":{},"true_dp_best_insertion_trials":{},"true_dp_best_insertion_accepted":{},"true_dp_best_insertion_gain_sum":{},"true_dp_best_insertion_max_single_gain":{},"true_dp_best_insertion_first_pass_gain":{},"true_dp_best_insertion_last_pass_gain":{},"true_dp_best_insertion_last_from":{},"true_dp_best_insertion_last_to":{},"true_dp_best_insertion_predicted_output":{},"true_dp_best_insertion_actual_output":{},"true_dp_best_insertion_predicted_expanded":{},"true_dp_best_insertion_actual_expanded":{},"true_dp_best_insertion_mismatch":{},"true_dp_best_insertion_fallback":{},"true_dp_best_insertion_parent_failure":{},"true_dp_best_insertion_unreachable":{},"true_dp_best_insertion_transition_time_us":{},"true_dp_best_insertion_search_time_us":{},"true_dp_best_insertion_dp_eval_time_us":{},"true_dp_best_insertion_reconstruct_time_us":{},"true_dp_best_insertion_validate_time_us":{},"true_dp_best_insertion_total_time_us":{},"true_dp_best_insertion_min_slack":{}}}"#,
            stats.score,
            self.input.n,
            self.input.m,
            self.input.t,
            stats.enabled,
            stats.built,
            stats.safe,
            stats.selected,
            stats.baseline_score,
            stats.score,
            stats.gain,
            stats.initial_true_dp_score,
            stats.final_true_dp_score,
            stats.passes,
            stats.trials,
            stats.accepted,
            stats.gain_sum,
            stats.max_single_gain,
            stats.first_pass_gain,
            stats.last_pass_gain,
            stats.last_from,
            stats.last_to,
            stats.predicted_output,
            stats.actual_output,
            stats.predicted_expanded,
            stats.actual_expanded,
            stats.mismatch,
            stats.fallback,
            stats.parent_failure,
            stats.unreachable,
            stats.transition_time_us,
            stats.search_time_us,
            stats.dp_eval_time_us,
            stats.reconstruct_time_us,
            stats.validate_time_us,
            stats.total_time_us,
            stats.min_slack,
        );
    }

    fn result(&self, analysis_output_enabled: bool) {
        // stderrにはローカル評価用のresult JSONを出す。
        // score は必須。補助指標は simulator.py が追加列として拾う。
        let simulation = self.simulate_ops(&self.answer);
        let completed_count = simulation.completed_count;
        let answer_len = self.answer.len();
        let expanded = simulation.expanded;
        let slack = self.input.t as isize - expanded as isize;
        let completed = completed_count == self.input.m;
        let score = self.score_from_values(completed_count, answer_len);

        let fixed_macro_selection = &self.fixed_macro_selection_stats;
        let fixed_order_search = &self.fixed_order_search_stats;
        let macro_greedy = &self.macro_greedy_stats;
        let macro_greedy_search = &self.macro_greedy_search_stats;
        let macro_reselect = &self.macro_reselect_stats;
        let macro_btop6 = &self.macro_btop6_stats;
        let macro_union = &self.macro_union_stats;
        let fixed_macro_cache = self.fixed_macro_path_cache.borrow();
        let fixed_macro_cache_stats = self.fixed_macro_cache_stats.borrow();
        let fixed_macro_order_dp_stats = self.fixed_macro_order_dp_stats.borrow();
        let fixed_macro_transition_matrix_stats =
            self.fixed_macro_transition_matrix_stats.borrow();
        let fixed_macro_swap_delta_stats = self.fixed_macro_swap_delta_stats.borrow();
        let fixed_macro_insert_delta_stats = self.fixed_macro_insert_delta_stats.borrow();
        let fixed_macro_segment_relocate_stats = self.fixed_macro_segment_relocate_stats.borrow();
        let stage_timing = self.stage_timing_stats.borrow();
        let time_a_total_us = stage_timing.a_order_search_us
            + stage_timing.a_normal_candidate_us
            + stage_timing.a_route_bias_us;
        let time_b_total_us =
            stage_timing.b_fixed_macro_45_us + stage_timing.b_fixed_order_search_us;
        // c_transition_matrix_us is a diagnostic subset of C build/search stage times.
        let time_c_total_us = stage_timing.c_macro_greedy_build_us
            + stage_timing.c_macro_greedy_search_us
            + stage_timing.c_macro_reselect_us;
        let fixed_macro_cache_macro_count = fixed_macro_cache.len();
        let fixed_macro_cache_start_state_count: usize =
            fixed_macro_cache.values().map(HashMap::len).sum();
        let fixed_macro_cache_total_state_count =
            fixed_macro_cache_start_state_count * self.input.n * self.input.n * 4;
        let route_bias_selection = self.route_bias_selection_stats;
        let fixed_order_last_improve_neighbor = if fixed_order_search.last_improve_neighbor.is_empty() {
            "none"
        } else {
            fixed_order_search.last_improve_neighbor.as_str()
        };

        eprintln!(
            r#"{{"solver_version":"{}","solver_seed":{},"macro_candidate_set_version":"{}","macro_btop6_version_config":"{}","macro_greedy_search_iter_config":{},"analysis_output_enabled":{},"score":{},"V":{},"M":{},"A":{},"T":{},"input_N":{},"input_M":{},"input_T":{},"expanded":{},"slack":{},"completed":{},"sa_iter_limit":{},"local_search_pass_limit":{},"route_bias_selected":{},"fixed_macro_selected":{},"fixed_macro_selected_gain":{},"fixed_macro_selected_name":"{}","candidate_baseline_score":{},"candidate_fixed_macro_score":{},"candidate_baseline_completed":{},"candidate_fixed_macro_completed":{},"candidate_baseline_A":{},"candidate_fixed_macro_A":{},"candidate_baseline_expanded":{},"candidate_fixed_macro_expanded":{},"candidate_baseline_slack":{},"candidate_fixed_macro_slack":{},"candidate_current_score":{},"candidate_route_bias_score":{},"candidate_current_completed":{},"candidate_route_bias_completed":{},"fixed_macro_candidate_count":{},"fixed_macro_new_candidate_selected":{},"fixed_macro_selected_def_len":{},"fixed_macro_selected_use_count":{},"fixed_order_search_enabled":{},"fixed_order_search_selected":{},"fixed_order_search_score":{},"fixed_order_search_gain":{},"fixed_order_search_eval_macro":"{}","fixed_order_search_iter":{},"fixed_order_search_improve_count":{},"fixed_order_search_skipped":{},"fixed_order_search_skip_reason":"{}","fixed_order_search_condition_fixed_score":{},"fixed_order_search_condition_fixed_gain":{},"fixed_order_search_run_count_flag":{},"fixed_order_search_condition_passed":{},"fixed_order_search_gate_version":"{}","fixed_order_swap_try_count":{},"fixed_order_insert_try_count":{},"fixed_order_swap_improve_count":{},"fixed_order_insert_improve_count":{},"fixed_order_swap_accept_count":{},"fixed_order_insert_accept_count":{},"fixed_order_swap_gain":{},"fixed_order_insert_gain":{},"fixed_order_swap_max_gain":{},"fixed_order_insert_max_gain":{},"fixed_order_last_improve_neighbor":"{}","candidate_fixed_order_score":{},"candidate_fixed_order_completed":{},"candidate_fixed_order_A":{},"candidate_fixed_order_expanded":{},"candidate_fixed_order_slack":{},"macro_greedy_enabled":{},"macro_greedy_candidate_count":{},"macro_greedy_candidate_set_version":"{}","macro_greedy_selected":{},"macro_greedy_best_macro":"{}","macro_greedy_score":{},"macro_greedy_gain":{},"candidate_macro_greedy_score":{},"candidate_macro_greedy_completed":{},"candidate_macro_greedy_A":{},"candidate_macro_greedy_expanded":{},"candidate_macro_greedy_slack":{},"macro_greedy_order_diff_count":{},"macro_greedy_order_same_position_count":{},"macro_greedy_best_macro_use_count":{},"macro_greedy_best_macro_def_len":{},"macro_greedy_best_expanded":{},"macro_greedy_best_slack":{},"macro_greedy_search_enabled":{},"macro_greedy_search_version":"{}","macro_greedy_search_iter":{},"macro_greedy_search_selected":{},"macro_greedy_search_best_macro":"{}","macro_greedy_search_score":{},"macro_greedy_search_gain":{},"macro_greedy_search_improve_count":{},"candidate_macro_greedy_search_score":{},"candidate_macro_greedy_search_completed":{},"candidate_macro_greedy_search_A":{},"candidate_macro_greedy_search_expanded":{},"candidate_macro_greedy_search_slack":{},"macro_greedy_search_swap_try_count":{},"macro_greedy_search_insert_try_count":{},"macro_greedy_search_swap_improve_count":{},"macro_greedy_search_insert_improve_count":{},"macro_greedy_search_swap_gain":{},"macro_greedy_search_insert_gain":{},"macro_greedy_search_swap_max_gain":{},"macro_greedy_search_insert_max_gain":{},"macro_greedy_search_improved_macro_count":{},"macro_greedy_search_best_initial_score":{},"macro_greedy_search_best_final_score":{},"macro_greedy_search_best_order_diff_count":{},"macro_greedy_search_best_macro_use_count":{},"macro_reselect_enabled":{},"macro_reselect_source":"{}","macro_reselect_initial_macro":"{}","macro_reselect_best_macro":"{}","macro_reselect_macro_changed":{},"macro_reselect_score":{},"macro_reselect_gain":{},"macro_reselect_selected":{},"macro_reselect_candidate_count":{},"candidate_macro_reselect_score":{},"candidate_macro_reselect_completed":{},"candidate_macro_reselect_A":{},"candidate_macro_reselect_expanded":{},"candidate_macro_reselect_slack":{},"macro_btop6_enabled":{},"macro_btop6_version":"{}","macro_btop6_candidate_count":{},"macro_btop6_macros":"{}","macro_btop6_best_macro":"{}","macro_btop6_best_b_rank":{},"macro_btop6_best_score":{},"macro_btop6_selected":{},"candidate_macro_btop6_score":{},"candidate_macro_btop6_completed":{},"candidate_macro_btop6_A":{},"candidate_macro_btop6_expanded":{},"candidate_macro_btop6_slack":{},"macro_btop6_reselect_initial_macro":"{}","macro_btop6_reselect_best_macro":"{}","macro_btop6_reselect_gain":{},"macro_btop6_reselect_selected":{},"macro_union_enabled":{},"macro_union_version":"{}","macro_union_candidate_count":{},"macro_union_b_top6_count":{},"macro_union_fixed6_count":{},"macro_union_overlap_count":{},"macro_union_b_only_count":{},"macro_union_fixed_only_count":{},"macro_union_b_top6_macros":"{}","macro_union_search_macros":"{}","macro_union_best_macro":"{}","macro_union_best_origin":"{}","macro_union_best_b_rank":{},"macro_union_best_score":{},"macro_union_selected":{},"macro_union_b_only_best_count":{},"macro_union_fixed_only_best_count":{},"macro_union_both_best_count":{},"macro_union_b_only_selected":{},"macro_union_fixed_only_selected":{},"macro_union_both_selected":{},"candidate_macro_union_score":{},"candidate_macro_union_completed":{},"candidate_macro_union_A":{},"candidate_macro_union_expanded":{},"candidate_macro_union_slack":{},"macro_union_gain_vs_fixed6":{},"macro_union_reselect_best_macro":"{}","macro_union_reselect_score":{},"fixed_macro_order_dp_enabled":{},"fixed_macro_order_dp_version":"{}","fixed_macro_order_dp_eval_count":{},"fixed_macro_order_dp_match_count":{},"fixed_macro_order_dp_mismatch_count":{},"fixed_macro_order_dp_fallback_count":{},"fixed_macro_order_dp_transition_query_count":{},"fixed_macro_transition_matrix_enabled":{},"fixed_macro_transition_matrix_version":"{}","fixed_macro_transition_matrix_build_count":{},"fixed_macro_transition_matrix_reuse_count":{},"fixed_macro_transition_matrix_entry_count":{},"fixed_macro_transition_matrix_lookup_count":{},"fixed_macro_transition_matrix_build_path_query_count":{},"fixed_macro_swap_delta_enabled":{},"fixed_macro_swap_delta_version":"{}","fixed_macro_swap_delta_eval_count":{},"fixed_macro_swap_delta_recomputed_task_count":{},"fixed_macro_swap_delta_full_task_count":{},"fixed_macro_swap_delta_match_count":{},"fixed_macro_swap_delta_mismatch_count":{},"fixed_macro_swap_delta_fallback_count":{},"fixed_macro_swap_delta_accept_count":{},"fixed_macro_insert_delta_enabled":{},"fixed_macro_insert_delta_version":"{}","fixed_macro_insert_delta_eval_count":{},"fixed_macro_insert_delta_recomputed_task_count":{},"fixed_macro_insert_delta_full_task_count":{},"fixed_macro_insert_delta_match_count":{},"fixed_macro_insert_delta_mismatch_count":{},"fixed_macro_insert_delta_fallback_count":{},"fixed_macro_insert_delta_accept_count":{},"fixed_macro_segment_relocate_enabled":{},"fixed_macro_segment_relocate_version":"{}","fixed_macro_segment_relocate_min_len":{},"fixed_macro_segment_relocate_max_len":{},"fixed_macro_segment_relocate_try_count":{},"fixed_macro_segment_relocate_improve_count":{},"fixed_macro_segment_relocate_accept_count":{},"fixed_macro_segment_relocate_gain":{},"fixed_macro_segment_relocate_max_gain":{},"fixed_macro_segment_relocate_eval_count":{},"fixed_macro_segment_relocate_recomputed_task_count":{},"fixed_macro_segment_relocate_full_task_count":{},"fixed_macro_segment_relocate_match_count":{},"fixed_macro_segment_relocate_mismatch_count":{},"fixed_macro_segment_relocate_fallback_count":{},"fixed_macro_segment_relocate_len2_try_count":{},"fixed_macro_segment_relocate_len3_try_count":{},"fixed_macro_segment_relocate_len4_try_count":{},"fixed_macro_segment_relocate_len2_improve_count":{},"fixed_macro_segment_relocate_len3_improve_count":{},"fixed_macro_segment_relocate_len4_improve_count":{},"fixed_macro_segment_relocate_len2_gain":{},"fixed_macro_segment_relocate_len3_gain":{},"fixed_macro_segment_relocate_len4_gain":{},"fixed_macro_cache_enabled":{},"fixed_macro_cache_version":"{}","fixed_macro_cache_macro_count":{},"fixed_macro_cache_dijkstra_run_count":{},"fixed_macro_cache_hit_count":{},"fixed_macro_cache_miss_count":{},"fixed_macro_cache_start_state_count":{},"fixed_macro_cache_path_query_count":{},"fixed_macro_cache_reconstructed_path_count":{},"fixed_macro_cache_fallback_count":{},"fixed_macro_cache_total_state_count":{},"fixed_macro_cache_peak_entries":{},"time_total_us":{},"time_precompute_us":{},"time_a_order_search_us":{},"time_a_normal_candidate_us":{},"time_a_route_bias_us":{},"time_a_total_us":{},"time_b_fixed_macro_45_us":{},"time_b_fixed_order_search_us":{},"time_b_total_us":{},"time_c_macro_greedy_build_us":{},"time_c_transition_matrix_us":{},"time_c_macro_greedy_search_us":{},"time_c_macro_reselect_us":{},"time_c_total_us":{},"time_c_macro_union_build_us":{},"time_c_macro_union_search_us":{},"time_c_macro_union_total_us":{},"time_c_btop6_build_us":{},"time_c_btop6_search_us":{},"time_c_btop6_reselect_us":{},"time_c_btop6_total_us":{},"time_fixed_macro_dijkstra_us":{},"time_fixed_macro_path_reconstruct_us":{},"time_transition_matrix_build_us":{},"time_final_select_us":{},"true_order_dp_candidate_enabled":{},"true_order_dp_candidate_built":{},"true_order_dp_candidate_safe":{},"true_order_dp_candidate_selected":{},"true_order_dp_candidate_score":{},"true_order_dp_candidate_baseline_score":{},"true_order_dp_candidate_gain":{},"true_order_dp_predicted_output":{},"true_order_dp_actual_output":{},"true_order_dp_predicted_expanded":{},"true_order_dp_actual_expanded":{},"true_order_dp_mismatch":{},"true_order_dp_fallback":{},"true_order_dp_parent_restore_failed":{},"true_order_dp_unreachable":{},"true_order_dp_build_time_us":{},"true_order_dp_transition_time_us":{},"true_order_dp_dp_time_us":{},"true_order_dp_reconstruct_time_us":{},"true_order_dp_validate_time_us":{},"dynamic_macro_enabled":{},"dynamic_macro_mode":"{}","dynamic_macro_candidate_count":{},"dynamic_macro_safe_count":{},"dynamic_macro_unsafe_count":{},"dynamic_macro_top6_count":{},"dynamic_macro_top6_macros":"{}","dynamic_macro_top6_scores":"{}","dynamic_macro_top6_fixed45_overlap":{},"dynamic_macro_top6_fixed_btop6_overlap":{},"dynamic_macro_top6_suffix_ge3_count":{},"dynamic_macro_top6_suffix_max":{},"dynamic_macro_top6_prefix_mean_x1000":{},"dynamic_macro_top6_suffix_mean_x1000":{},"dynamic_fixed_only_score":{},"dynamic_fixed_only_best_macro":"{}","dynamic_only_score":{},"dynamic_only_gain_vs_fixed":{},"dynamic_only_best_macro":"{}","dynamic_only_best_b_rank":{},"dynamic_only_best_outside_fixed45":{},"dynamic_only_true_dp_selected":{},"dynamic_union_score":{},"dynamic_union_gain_vs_fixed":{},"dynamic_union_gain_vs_dynamic":{},"dynamic_union_best_macro":"{}","dynamic_union_best_source":"{}","dynamic_union_candidate_count":{},"dynamic_union_invariant_ok":{},"dynamic_macro_enum_time_us":{},"dynamic_macro_eval_time_us":{},"dynamic_macro_dijkstra_time_us":{},"dynamic_macro_transition_time_us":{},"dynamic_only_c_build_time_us":{},"dynamic_only_c_search_time_us":{},"dynamic_only_c_true_dp_time_us":{},"dynamic_union_merge_time_us":{},"dynamic_experiment_total_time_us":{},"dynamic_macro_completed":{},"dynamic_macro_v_eq_m":{},"dynamic_macro_a_le_t":{},"dynamic_macro_expanded_le_t":{},"dynamic_macro_min_slack":{},"dynamic_macro_mismatch":{},"dynamic_macro_fallback":{}}}"#,
            SOLVER_VERSION,
            SOLVER_SEED,
            MACRO_CANDIDATE_SET_VERSION,
            MACRO_BTOP6_VERSION,
            MACRO_GREEDY_SEARCH_ITER,
            analysis_output_enabled,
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
            SA_ITERATIONS,
            LOCAL_SEARCH_MAX_PASSES,
            route_bias_selection.selected,
            fixed_macro_selection.selected,
            fixed_macro_selection.selected_gain,
            fixed_macro_selection.selected_name.as_str(),
            fixed_macro_selection.baseline_score,
            fixed_macro_selection.fixed_macro_score,
            fixed_macro_selection.baseline_completed,
            fixed_macro_selection.fixed_macro_completed,
            fixed_macro_selection.baseline_a,
            fixed_macro_selection.fixed_macro_a,
            fixed_macro_selection.baseline_expanded,
            fixed_macro_selection.fixed_macro_expanded,
            fixed_macro_selection.baseline_slack,
            fixed_macro_selection.fixed_macro_slack,
            route_bias_selection.current_score,
            route_bias_selection.route_bias_score,
            route_bias_selection.current_completed,
            route_bias_selection.route_bias_completed,
            self.fixed_macro_analysis.candidate_count,
            fixed_macro_selection.fixed_macro_new_candidate_selected,
            fixed_macro_selection.fixed_macro_selected_def_len,
            fixed_macro_selection.fixed_macro_selected_use_count,
            fixed_order_search.enabled,
            fixed_order_search.selected,
            fixed_order_search.score,
            fixed_order_search.gain,
            fixed_order_search.eval_macro.as_str(),
            fixed_order_search.iter,
            fixed_order_search.improve_count,
            fixed_order_search.skipped,
            fixed_order_search.skip_reason.as_str(),
            fixed_order_search.condition_fixed_score,
            fixed_order_search.condition_fixed_gain,
            fixed_order_search.run_count_flag,
            fixed_order_search.condition_passed,
            fixed_order_search.gate_version.as_str(),
            fixed_order_search.swap_try_count,
            fixed_order_search.insert_try_count,
            fixed_order_search.swap_improve_count,
            fixed_order_search.insert_improve_count,
            fixed_order_search.swap_accept_count,
            fixed_order_search.insert_accept_count,
            fixed_order_search.swap_gain,
            fixed_order_search.insert_gain,
            fixed_order_search.swap_max_gain,
            fixed_order_search.insert_max_gain,
            fixed_order_last_improve_neighbor,
            fixed_order_search.score,
            fixed_order_search.completed,
            fixed_order_search.a,
            fixed_order_search.expanded,
            fixed_order_search.slack,
            macro_greedy.enabled,
            macro_greedy.candidate_count,
            macro_greedy.candidate_set_version.as_str(),
            macro_greedy.selected,
            macro_greedy.best_macro.as_str(),
            macro_greedy.score,
            macro_greedy.gain,
            macro_greedy.score,
            macro_greedy.completed,
            macro_greedy.a,
            macro_greedy.expanded,
            macro_greedy.slack,
            macro_greedy.order_diff_count,
            macro_greedy.order_same_position_count,
            macro_greedy.best_macro_use_count,
            macro_greedy.best_macro_def_len,
            macro_greedy.expanded,
            macro_greedy.slack,
            macro_greedy_search.enabled,
            macro_greedy_search.version.as_str(),
            macro_greedy_search.iter,
            macro_greedy_search.selected,
            macro_greedy_search.best_macro.as_str(),
            macro_greedy_search.score,
            macro_greedy_search.gain,
            macro_greedy_search.improve_count,
            macro_greedy_search.score,
            macro_greedy_search.completed,
            macro_greedy_search.a,
            macro_greedy_search.expanded,
            macro_greedy_search.slack,
            macro_greedy_search.swap_try_count,
            macro_greedy_search.insert_try_count,
            macro_greedy_search.swap_improve_count,
            macro_greedy_search.insert_improve_count,
            macro_greedy_search.swap_gain,
            macro_greedy_search.insert_gain,
            macro_greedy_search.swap_max_gain,
            macro_greedy_search.insert_max_gain,
            macro_greedy_search.improved_macro_count,
            macro_greedy_search.best_initial_score,
            macro_greedy_search.best_final_score,
            macro_greedy_search.best_order_diff_count,
            macro_greedy_search.best_macro_use_count,
            macro_reselect.enabled,
            macro_reselect.source.as_str(),
            macro_reselect.initial_macro.as_str(),
            macro_reselect.best_macro.as_str(),
            macro_reselect.macro_changed,
            macro_reselect.score,
            macro_reselect.gain,
            macro_reselect.selected,
            macro_reselect.candidate_count,
            macro_reselect.score,
            macro_reselect.completed,
            macro_reselect.a,
            macro_reselect.expanded,
            macro_reselect.slack,
            macro_btop6.enabled,
            macro_btop6.version.as_str(),
            macro_btop6.candidate_count,
            macro_btop6.macros.as_str(),
            macro_btop6.best_macro.as_str(),
            macro_btop6.best_b_rank,
            macro_btop6.best_score,
            macro_btop6.selected,
            macro_btop6.score,
            macro_btop6.completed,
            macro_btop6.a,
            macro_btop6.expanded,
            macro_btop6.slack,
            macro_btop6.reselect_initial_macro.as_str(),
            macro_btop6.reselect_best_macro.as_str(),
            macro_btop6.reselect_gain,
            macro_btop6.reselect_selected,
            macro_union.enabled,
            macro_union.version.as_str(),
            macro_union.candidate_count,
            macro_union.b_top6_count,
            macro_union.fixed6_count,
            macro_union.overlap_count,
            macro_union.b_only_count,
            macro_union.fixed_only_count,
            macro_union.b_top6_macros.as_str(),
            macro_union.search_macros.as_str(),
            macro_union.best_macro.as_str(),
            macro_union.best_origin.as_str(),
            macro_union.best_b_rank,
            macro_union.best_score,
            macro_union.selected,
            usize::from(macro_union.best_b_only),
            usize::from(macro_union.best_fixed_only),
            usize::from(macro_union.best_both),
            macro_union.selected_b_only,
            macro_union.selected_fixed_only,
            macro_union.selected_both,
            macro_union.score,
            macro_union.completed,
            macro_union.a,
            macro_union.expanded,
            macro_union.slack,
            macro_union.gain_vs_fixed6,
            macro_union.reselect_best_macro.as_str(),
            macro_union.reselect_score,
            ENABLE_FIXED_MACRO_ORDER_DP,
            FIXED_MACRO_ORDER_DP_VERSION,
            fixed_macro_order_dp_stats.eval_count,
            fixed_macro_order_dp_stats.match_count,
            fixed_macro_order_dp_stats.mismatch_count,
            fixed_macro_order_dp_stats.fallback_count,
            fixed_macro_order_dp_stats.transition_query_count,
            ENABLE_FIXED_MACRO_TRANSITION_MATRIX,
            FIXED_MACRO_TRANSITION_MATRIX_VERSION,
            fixed_macro_transition_matrix_stats.build_count,
            fixed_macro_transition_matrix_stats.reuse_count,
            fixed_macro_transition_matrix_stats.entry_count,
            fixed_macro_transition_matrix_stats.lookup_count,
            fixed_macro_transition_matrix_stats.build_path_query_count,
            ENABLE_FIXED_MACRO_SWAP_DELTA,
            FIXED_MACRO_SWAP_DELTA_VERSION,
            fixed_macro_swap_delta_stats.eval_count,
            fixed_macro_swap_delta_stats.recomputed_task_count,
            fixed_macro_swap_delta_stats.full_task_count,
            fixed_macro_swap_delta_stats.match_count,
            fixed_macro_swap_delta_stats.mismatch_count,
            fixed_macro_swap_delta_stats.fallback_count,
            fixed_macro_swap_delta_stats.accept_count,
            ENABLE_FIXED_MACRO_INSERT_DELTA,
            FIXED_MACRO_INSERT_DELTA_VERSION,
            fixed_macro_insert_delta_stats.eval_count,
            fixed_macro_insert_delta_stats.recomputed_task_count,
            fixed_macro_insert_delta_stats.full_task_count,
            fixed_macro_insert_delta_stats.match_count,
            fixed_macro_insert_delta_stats.mismatch_count,
            fixed_macro_insert_delta_stats.fallback_count,
            fixed_macro_insert_delta_stats.accept_count,
            ENABLE_FIXED_MACRO_SEGMENT_RELOCATE,
            FIXED_MACRO_SEGMENT_RELOCATE_VERSION,
            FIXED_MACRO_SEGMENT_RELOCATE_MIN_LEN,
            FIXED_MACRO_SEGMENT_RELOCATE_MAX_LEN,
            fixed_macro_segment_relocate_stats.try_count,
            fixed_macro_segment_relocate_stats.improve_count,
            fixed_macro_segment_relocate_stats.accept_count,
            fixed_macro_segment_relocate_stats.gain,
            fixed_macro_segment_relocate_stats.max_gain,
            fixed_macro_segment_relocate_stats.eval_count,
            fixed_macro_segment_relocate_stats.recomputed_task_count,
            fixed_macro_segment_relocate_stats.full_task_count,
            fixed_macro_segment_relocate_stats.match_count,
            fixed_macro_segment_relocate_stats.mismatch_count,
            fixed_macro_segment_relocate_stats.fallback_count,
            fixed_macro_segment_relocate_stats.len_try_count[2],
            fixed_macro_segment_relocate_stats.len_try_count[3],
            fixed_macro_segment_relocate_stats.len_try_count[4],
            fixed_macro_segment_relocate_stats.len_improve_count[2],
            fixed_macro_segment_relocate_stats.len_improve_count[3],
            fixed_macro_segment_relocate_stats.len_improve_count[4],
            fixed_macro_segment_relocate_stats.len_gain[2],
            fixed_macro_segment_relocate_stats.len_gain[3],
            fixed_macro_segment_relocate_stats.len_gain[4],
            ENABLE_FIXED_MACRO_PATH_CACHE,
            FIXED_MACRO_PATH_CACHE_VERSION,
            fixed_macro_cache_macro_count,
            fixed_macro_cache_stats.dijkstra_run_count,
            fixed_macro_cache_stats.hit_count,
            fixed_macro_cache_stats.miss_count,
            fixed_macro_cache_start_state_count,
            fixed_macro_cache_stats.path_query_count,
            fixed_macro_cache_stats.reconstructed_path_count,
            fixed_macro_cache_stats.fallback_count,
            fixed_macro_cache_total_state_count,
            fixed_macro_cache_stats.peak_entries,
            stage_timing.total_us,
            stage_timing.precompute_us,
            stage_timing.a_order_search_us,
            stage_timing.a_normal_candidate_us,
            stage_timing.a_route_bias_us,
            time_a_total_us,
            stage_timing.b_fixed_macro_45_us,
            stage_timing.b_fixed_order_search_us,
            time_b_total_us,
            stage_timing.c_macro_greedy_build_us,
            stage_timing.c_transition_matrix_us,
            stage_timing.c_macro_greedy_search_us,
            stage_timing.c_macro_reselect_us,
            time_c_total_us,
            stage_timing.c_macro_union_build_us,
            stage_timing.c_macro_union_search_us,
            stage_timing.c_macro_union_total_us,
            stage_timing.c_btop6_build_us,
            stage_timing.c_btop6_search_us,
            stage_timing.c_btop6_reselect_us,
            stage_timing.c_btop6_total_us,
            stage_timing.fixed_macro_dijkstra_us,
            stage_timing.fixed_macro_path_reconstruct_us,
            stage_timing.transition_matrix_build_us,
            stage_timing.final_select_us,
            self.true_order_dp_candidate_stats.enabled,
            self.true_order_dp_candidate_stats.built,
            self.true_order_dp_candidate_stats.safe,
            self.true_order_dp_candidate_stats.selected,
            self.true_order_dp_candidate_stats.score,
            self.true_order_dp_candidate_stats.baseline_score,
            self.true_order_dp_candidate_stats.gain,
            self.true_order_dp_candidate_stats.predicted_output,
            self.true_order_dp_candidate_stats.actual_output,
            self.true_order_dp_candidate_stats.predicted_expanded,
            self.true_order_dp_candidate_stats.actual_expanded,
            self.true_order_dp_candidate_stats.mismatch,
            self.true_order_dp_candidate_stats.fallback,
            self.true_order_dp_candidate_stats.parent_restore_failed,
            self.true_order_dp_candidate_stats.unreachable,
            self.true_order_dp_candidate_stats.build_time_us,
            self.true_order_dp_candidate_stats.transition_time_us,
            self.true_order_dp_candidate_stats.dp_time_us,
            self.true_order_dp_candidate_stats.reconstruct_time_us,
            self.true_order_dp_candidate_stats.validate_time_us,
            self.dynamic_macro_search_stats.enabled,
            self.dynamic_macro_search_stats.version,
            self.dynamic_macro_search_stats.candidate_count,
            self.dynamic_macro_search_stats.safe_count,
            self.dynamic_macro_search_stats.unsafe_count,
            self.dynamic_macro_search_stats.top6_count,
            self.dynamic_macro_search_stats.top6_macros,
            self.dynamic_macro_search_stats.top6_scores,
            self.dynamic_macro_search_stats.fixed45_overlap_count,
            self.dynamic_macro_search_stats.fixed_btop6_overlap_count,
            self.dynamic_macro_search_stats.top6_suffix_ge3_count,
            self.dynamic_macro_search_stats.top6_suffix_max,
            self.dynamic_macro_search_stats.top6_prefix_mean_x1000,
            self.dynamic_macro_search_stats.top6_suffix_mean_x1000,
            self.dynamic_macro_search_stats.fixed_only_score,
            self.dynamic_macro_search_stats.fixed_only_best_macro,
            self.dynamic_macro_search_stats.dynamic_only_score,
            self.dynamic_macro_search_stats.dynamic_only_gain_vs_fixed,
            self.dynamic_macro_search_stats.dynamic_only_best_macro,
            self.dynamic_macro_search_stats.dynamic_only_best_b_rank,
            self.dynamic_macro_search_stats.dynamic_only_best_outside_fixed45,
            self.dynamic_macro_search_stats.dynamic_only_true_dp_selected,
            self.dynamic_macro_search_stats.union_score,
            self.dynamic_macro_search_stats.union_gain_vs_fixed,
            self.dynamic_macro_search_stats.union_gain_vs_dynamic,
            self.dynamic_macro_search_stats.union_best_macro,
            self.dynamic_macro_search_stats.union_best_source,
            self.dynamic_macro_search_stats.union_candidate_count,
            self.dynamic_macro_search_stats.union_invariant_ok,
            self.dynamic_macro_search_stats.enum_time_us,
            self.dynamic_macro_search_stats.evaluation_time_us,
            self.dynamic_macro_search_stats.b_dijkstra_time_us,
            self.dynamic_macro_search_stats.b_transition_time_us,
            self.dynamic_macro_search_stats.dynamic_only_c_build_time_us,
            self.dynamic_macro_search_stats.dynamic_only_c_search_time_us,
            self.dynamic_macro_search_stats.dynamic_only_c_true_dp_time_us,
            self.dynamic_macro_search_stats.union_merge_time_us,
            self.dynamic_macro_search_stats.experiment_total_time_us,
            self.dynamic_macro_search_stats.completed,
            self.dynamic_macro_search_stats.v_eq_m,
            self.dynamic_macro_search_stats.a_le_t,
            self.dynamic_macro_search_stats.expanded_le_t,
            self.dynamic_macro_search_stats.min_slack,
            self.dynamic_macro_search_stats.mismatch,
            self.dynamic_macro_search_stats.fallback,
        );
    }

    fn elapsed_ms(&self) -> u128 {
        self.start.elapsed().as_millis()
    }
}

fn main() {
    let start = Instant::now();
    let input = read_input();
    let mut solver = Solver::new(SOLVER_SEED, start, input);

    let analysis_output_enabled = std::env::var_os(FIXED_MACRO_ANALYSIS_ENV).is_some();
    let structured_analysis_enabled =
        std::env::var_os(STRUCTURED_MACRO_ANALYSIS_ENV).is_some();
    let true_transition_analysis_enabled =
        std::env::var_os(TRUE_TRANSITION_ANALYSIS_ENV).is_some();
    let true_order_dp_analysis_enabled =
        std::env::var_os(TRUE_ORDER_DP_ANALYSIS_ENV).is_some();
    let dynamic_macro_search_enabled =
        std::env::var_os(DYNAMIC_MACRO_SEARCH_ENV).is_some();
    let band_macro_analysis_enabled =
        std::env::var_os(BAND_MACRO_ANALYSIS_ENV).is_some();
    let true_dp_best_insertion_enabled =
        std::env::var_os(TRUE_DP_BEST_INSERTION_ENV).is_some();
    let task_local_proxy_enabled =
        std::env::var_os(TASK_LOCAL_PROXY_ENV).is_some();
    let rot2_fixed_expansion_enabled =
        std::env::var_os(ROT2_FIXED_EXPANSION_ENV).is_some();
    let rot2_reselect_enabled =
        std::env::var_os(ROT2_RESELECT_ENV).is_some();

    // All modes execute the normal solve exactly once.
    solver.solve();
    solver.ans();
    if analysis_output_enabled {
        solver.fixed_macro_candidate_analysis_output();
    }
    if structured_analysis_enabled {
        let order = solver
            .structured_macro_analysis_order
            .as_ref()
            .expect("structured analysis order must be preserved")
            .clone();
        let mut analysis_solver = Solver::new(SOLVER_SEED, start, solver.input.clone());
        let records = analysis_solver.analyze_structured_macro_candidates(
            &order,
            &solver.fixed_macro_candidate_analysis_records,
        );
        analysis_solver.structured_macro_analysis_output(&records);
    }
    if true_transition_analysis_enabled {
        let macro_names: Vec<String> = solver
            .macro_btop6_stats
            .macros
            .split('|')
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .collect();
        let current_analysis_solver = Solver::new(SOLVER_SEED, start, solver.input.clone());
        let true_analysis_solver = Solver::new(SOLVER_SEED, start, solver.input.clone());
        let stats = Solver::analyze_true_fixed_macro_transitions(
            &current_analysis_solver,
            &true_analysis_solver,
            &macro_names,
        );
        solver.true_transition_analysis_output(&stats);
    }
    if true_order_dp_analysis_enabled {
        let base_order = solver
            .true_order_dp_analysis_base_order
            .as_ref()
            .expect("true order DP analysis base order must be preserved")
            .clone();
        let macro_names: Vec<String> = solver
            .macro_btop6_stats
            .macros
            .split('|')
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .collect();
        let mut analysis_orders = Vec::new();
        for macro_name in &macro_names {
            analysis_orders.push(TrueOrderDpAnalysisOrder {
                macro_name: macro_name.clone(),
                order_kind: "normal_search",
                order: base_order.clone(),
            });
        }
        analysis_orders.extend(solver.true_order_dp_analysis_search_orders.clone());
        assert_eq!(analysis_orders.len(), macro_names.len() * 2);
        let current_analysis_solver = Solver::new(SOLVER_SEED, start, solver.input.clone());
        let true_analysis_solver = Solver::new(SOLVER_SEED, start, solver.input.clone());
        let stats = Solver::analyze_true_fixed_macro_order_dp(
            &current_analysis_solver,
            &true_analysis_solver,
            &analysis_orders,
        );
        solver.true_order_dp_analysis_output(&stats);
    }
    if dynamic_macro_search_enabled {
        let base_order = solver
            .dynamic_macro_analysis_order
            .as_ref()
            .expect("dynamic macro analysis order must be preserved")
            .clone();
        let fixed_btop6: Vec<String> = solver
            .macro_btop6_stats
            .macros
            .split('|')
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .collect();
        let baseline_score = solver.evaluate_candidate(&solver.answer).score;
        let analysis_solver =
            Solver::new(DYNAMIC_MACRO_SEARCH_SEED, start, solver.input.clone());
        let baseline_best_macro = solver.macro_btop6_stats.best_macro.clone();
        solver.dynamic_macro_search_stats = analysis_solver.run_dynamic_macro_experiment(
            &base_order,
            &fixed_btop6,
            baseline_score,
            &baseline_best_macro,
        );
    }
    let band_macro_stats = if band_macro_analysis_enabled {
        let base_order = solver.dynamic_macro_analysis_order.as_ref()
            .expect("band macro analysis order must be preserved").clone();
        let baseline_score = solver.evaluate_candidate(&solver.answer).score;
        let baseline_best_macro = solver.macro_btop6_stats.best_macro.clone();
        Some(solver.run_band_macro_analysis(&base_order, baseline_score, &baseline_best_macro))
    } else { None };
    let true_dp_best_insertion_stats = if true_dp_best_insertion_enabled {
        let baseline_score = solver.evaluate_candidate(&solver.answer).score;
        let source = solver.true_dp_best_insertion_source.clone();
        let mut analysis_solver = Solver::new(SOLVER_SEED, start, solver.input.clone());
        Some(match source.as_ref() {
            Some(source) => analysis_solver.run_true_dp_best_insertion_analysis(source, baseline_score),
            None => TrueDpBestInsertionStats {
                enabled: true,
                baseline_score,
                score: baseline_score,
                fallback: true,
                unreachable: true,
                ..TrueDpBestInsertionStats::default()
            },
        })
    } else {
        None
    };
    let task_local_proxy_stats = if task_local_proxy_enabled {
        let base_order = solver
            .dynamic_macro_analysis_order
            .as_ref()
            .expect("task-local proxy B order must be preserved")
            .clone();
        let baseline_score = solver.evaluate_candidate(&solver.answer).score;
        let mut analysis_solver =
            Solver::new(DYNAMIC_MACRO_SEARCH_SEED, start, solver.input.clone());
        Some(analysis_solver.run_task_local_proxy_analysis(&base_order, baseline_score))
    } else {
        None
    };
    let rot2_fixed_expansion_stats = if rot2_fixed_expansion_enabled {
        let base_order = solver
            .dynamic_macro_analysis_order
            .as_ref()
            .expect("rot2 fixed expansion order must be preserved")
            .clone();
        let baseline_score = solver.evaluate_candidate(&solver.answer).score;
        let baseline_best_macro = solver.macro_btop6_stats.best_macro.clone();
        Some(Solver::run_rot2_fixed_expansion_analysis(
            &solver.input,
            start,
            &base_order,
            baseline_score,
            &baseline_best_macro,
        ))
    } else {
        None
    };
    let rot2_reselect_stats = if rot2_reselect_enabled {
        let base_order = solver
            .dynamic_macro_analysis_order
            .as_ref()
            .expect("rot2 reselect order must be preserved")
            .clone();
        let baseline_score = solver.evaluate_candidate(&solver.answer).score;
        let baseline_best_macro = solver.macro_btop6_stats.best_macro.clone();
        Some(Solver::run_rot2_reselect_analysis(
            &solver.input, start, &base_order, baseline_score, &baseline_best_macro,
        ))
    } else {
        None
    };
    // Normal mode remains byte-for-byte on the existing result path.
    solver.result(analysis_output_enabled);
    if let Some(stats) = band_macro_stats.as_ref() {
        solver.band_macro_result_output(stats);
    }
    if let Some(stats) = true_dp_best_insertion_stats.as_ref() {
        solver.true_dp_best_insertion_result_output(stats);
    }
    if let Some(stats) = task_local_proxy_stats.as_ref() {
        solver.task_local_proxy_result_output(stats);
    }
    if let Some(stats) = rot2_fixed_expansion_stats.as_ref() {
        solver.rot2_fixed_result_output(stats);
    }
    if let Some(stats) = rot2_reselect_stats.as_ref() {
        solver.rot2_reselect_result_output(stats);
    }
}
