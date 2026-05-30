use proconio::input;
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

const SOLVER_SEED: u64 = 0;
const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;
const ENABLE_LOCAL_SEARCH: bool = true;
const LOCAL_SEARCH_MAX_PASSES: usize = 32;
const ENABLE_SIMULATED_ANNEALING: bool = true;
const SA_ITERATIONS: usize = 5000;
const SA_START_TEMP: f64 = 10.0;
const SA_END_TEMP: f64 = 0.5;
const SA_SWAP_PROB_NUM: usize = 4;
const SA_SWAP_PROB_DEN: usize = 10;
const MACRO_MIN_LEN: usize = 2;
const MACRO_MAX_LEN: usize = 30;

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
        }
    }

    fn solve(&mut self) {
        let graph = self.build_graph();
        let parents = self.build_all_parents(&graph);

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

        self.answer = self.build_answer_from_order(&order, &parents);
        self.apply_best_macro_if_safe();
        self.analyze_macro2_candidates();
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

    fn result(&self) {
        // stderrにはローカル評価用のresult JSONを出す。
        // score は必須。補助指標は simulator.py が追加列として拾う。
        let simulation = self.simulate_ops(&self.answer);
        let completed_count = simulation.completed_count;
        let answer_len = self.answer.len();
        let expanded = simulation.expanded;
        let slack = self.input.t as isize - expanded as isize;
        let completed = completed_count == self.input.m;
        let score = self.score_from_values(completed_count, answer_len);

        let ls = self.local_search_stats;
        let sa = self.simulated_annealing_stats;
        let macro_analysis = self.macro_analysis;
        let macro_application = self.macro_application_stats;
        let macro2 = self.macro2_analysis;

        eprintln!(
            r#"{{"score":{},"V":{},"M":{},"A":{},"T":{},"expanded":{},"slack":{},"completed":{},"ls_initial_score":{},"ls_final_score":{},"ls_gain":{},"ls_improve_count":{},"ls_swap_count":{},"ls_insert_count":{},"ls_passes_used":{},"sa_initial_score":{},"sa_final_score":{},"sa_gain":{},"sa_iter_count":{},"sa_accept_count":{},"sa_improve_count":{},"sa_best_update_count":{},"sa_swap_trial_count":{},"sa_insert_trial_count":{},"sa_swap_accept_count":{},"sa_insert_accept_count":{},"sa_swap_best_update_count":{},"sa_insert_best_update_count":{},"macro_best_len":{},"macro_best_occ":{},"macro_best_saving":{},"macro_best_start":{},"macro_candidate_count":{},"macro_profitable_count":{},"macro_applied":{},"macro_actual_saving":{},"macro_output_len_before":{},"macro_output_len_after":{},"macro_expanded_len_after":{},"macro_apply_occ":{},"macro2_best_len":{},"macro2_best_occ":{},"macro2_best_saving":{},"macro2_best_start":{},"macro2_candidate_count":{},"macro2_profitable_count":{},"macro2_contains_macro_op":{},"macro2_basic_best_len":{},"macro2_basic_best_occ":{},"macro2_basic_best_saving":{},"macro2_basic_profitable_count":{}}}"#,
            score,
            completed_count,
            self.input.m,
            answer_len,
            self.input.t,
            expanded,
            slack,
            completed,
            ls.initial_score,
            ls.final_score,
            ls.gain(),
            ls.improve_count,
            ls.swap_count,
            ls.insert_count,
            ls.passes_used,
            sa.initial_score,
            sa.final_score,
            sa.gain(),
            sa.iter_count,
            sa.accept_count,
            sa.improve_count,
            sa.best_update_count,
            sa.swap_trial_count,
            sa.insert_trial_count,
            sa.swap_accept_count,
            sa.insert_accept_count,
            sa.swap_best_update_count,
            sa.insert_best_update_count,
            macro_analysis.best_len,
            macro_analysis.best_occ,
            macro_analysis.best_saving,
            macro_analysis.best_start,
            macro_analysis.candidate_count,
            macro_analysis.profitable_count,
            macro_application.applied,
            macro_application.actual_saving,
            macro_application.output_len_before,
            macro_application.output_len_after,
            macro_application.expanded_len_after,
            macro_application.apply_occ,
            macro2.best.best_len,
            macro2.best.best_occ,
            macro2.best.best_saving,
            macro2.best.best_start,
            macro2.best.candidate_count,
            macro2.best.profitable_count,
            macro2.contains_macro_op,
            macro2.basic_best.best_len,
            macro2.basic_best.best_occ,
            macro2.basic_best.best_saving,
            macro2.basic_best.profitable_count,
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

    solver.solve();
    solver.ans();
    solver.result();
}
