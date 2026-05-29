use proconio::input;
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::time::Instant;

const SOLVER_SEED: u64 = 0;

fn read_input() -> Input {
    input! {
        n: usize,
    }

    Input { n }
}

#[derive(Clone, Debug)]
struct Input {
    n: usize,
}

struct Solver {
    rng: StdRng,
    start: Instant,
    input: Input,
}

impl Solver {
    fn new(seed: u64, start: Instant, input: Input) -> Self {
        let rng = StdRng::seed_from_u64(seed);

        Self { rng, start, input }
    }

    fn solve(&mut self) {
        // TODO: ここに解法を実装する
        //
        // rngを使う場合は self.rng を使う。
        // Solver内部seedは SOLVER_SEED で固定する。
        let _ = self.rng.r#gen::<u64>();
    }

    fn ans(&self) {
        // TODO: ここに解答の出力を実装する
        //
        // stdoutには提出用出力のみを書く。
    }

    fn score(&self) -> usize {
        // TODO: ローカル評価用のスコアを実装する
        //
        // 公式tester側でスコア計算する問題の場合は、
        // simulator.py側を問題に合わせて調整する。
        self.input.n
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
