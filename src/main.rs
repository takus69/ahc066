use proconio::input;
use rand::{rngs::StdRng, SeedableRng};
use std::collections::VecDeque;
use std::time::Instant;

const SOLVER_SEED: u64 = 0;
const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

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

struct Solver {
    rng: StdRng,
    start: Instant,
    input: Input,
    pos: usize,
    dir: usize,
    answer: Vec<char>,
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
        }
    }

    fn solve(&mut self) {
        let graph = self.build_graph();
        let parents = self.build_all_parents(&graph);

        for k in 0..self.input.m {
            let task = self.input.tasks[k];
            self.append_move(task.ball, &parents);
            self.answer.push('S');
            self.append_move(task.basket, &parents);
            self.answer.push('S');
        }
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

    fn ans(&self) {
        let mut out = String::new();
        for &op in &self.answer {
            out.push(op);
            out.push('\n');
        }
        print!("{}", out);
    }

    fn score(&self) -> usize {
        if self.answer.len() <= self.input.t {
            self.answer.len()
        } else {
            self.input.t * self.input.m
        }
    }

    fn result(&self) {
        // stderrにはローカル評価用のresult JSONを出す。
        // 基本は score のみ必須。
        eprintln!("{{\"score\":{}}}", self.score());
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
