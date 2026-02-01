const N: usize = 100;
const K: usize = 10;
const T: usize = 10000;

extern crate rand;

struct Random {
    state: u64,
}

impl Random {
    fn new(seed: u64) -> Self {
        // seedが0だと動かないので調整
        Self {
            state: if seed == 0 { 88172645463325252 } else { seed },
        }
    }

    // 64bit Xorshift: 高速で周期が非常に長い
    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// [0, 1.0) の f64
    pub fn get_f(&mut self) -> f64 {
        (self.next() as f64) / (u64::MAX as f64 + 1.0)
    }

    /// [low, high) の usize
    pub fn get(&mut self, range: std::ops::Range<usize>) -> usize {
        let len = range.end - range.start;
        if len == 0 {
            return range.start;
        }
        range.start + (self.next() as usize % len)
    }

    pub fn get_item<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.get(0..items.len())]
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.get(0..i + 1);
            items.swap(i, j);
        }
    }
}

#[derive(Debug)]
struct Node {
    children: [Option<usize>; 2],
    terminal_count: usize,
}

impl Default for Node {
    fn default() -> Self {
        Self {
            children: [None; 2],
            terminal_count: 0,
        }
    }
}

struct BitTrie {
    nodes: Vec<Node>,
    unique_count: usize,
}

impl BitTrie {
    fn new() -> Self {
        let mut nodes = Vec::with_capacity(1024);
        nodes.push(Node::default());
        Self {
            nodes,
            unique_count: 0,
        }
    }
}

impl BitTrie {
    fn register(&mut self, bits: &[u8]) {
        let mut curr = 0;
        for &b in bits {
            let b = b as usize;
            if let Some(next) = self.nodes[curr].children[b] {
                curr = next;
            } else {
                self.nodes[curr].children[b] = Some(self.nodes.len());
                curr = self.nodes.len();
                self.nodes.push(Node::default());
            }
        }
        self.nodes[curr].terminal_count += 1;
        if self.nodes[curr].terminal_count == 1 {
            self.unique_count += 1;
        }
    }
}

struct Route {
    from: usize, // must store (0 <= from < 10)
    to: usize, // must store (0 <= to < 10), 最後のゴミ埋めだけは from, to は不定(出力時に path しか見ないので問題なし？)
    path: Vec<i32>,
}

impl Route {
    fn new(from: usize, to: usize, path: Vec<i32>) -> Self {
        Self { from, to, path }
    }
}

struct State {
    isRed: [bool; N],
    stored: [BitTrie; K],
    routes: Vec<Route>,
    len: usize,
}

impl State {
    fn new() -> Self {
        Self {
            isRed: [false; N],
            stored: std::array::from_fn(|_| BitTrie::new()),
            routes: Vec::new(),
            len: 0,
        }
    }

    fn add_route(&mut self, route: Route) {
        self.len += route.path.len();
        self.routes.push(route);
    }
}

struct Solver {
    edges: [Vec<usize>; N],
}

impl Solver {
    fn new() -> Self {
        proconio::input! {
            n: usize,
            m: usize,
            _k: usize,
            _t: usize,
            ab: [(usize, usize); m],
            _xy: [(usize, usize); n]
        }
        let mut edges = std::array::from_fn(|_| Vec::new());
        for (a, b) in ab {
            edges[a].push(b);
            edges[b].push(a);
        }
        Self { edges }
    }

    fn output_state(&self, state: &State) {
        assert!(state.len == T);
        for route in &state.routes {
            for &p in &route.path {
                println!("{}", p);
            }
        }
    }

    fn random_walk_to_fill(&self, state: &mut State) {
        let mut rng = Random::new(0);
        let (mut curr, mut prev) = state.routes.last().map_or((0, 0), |r| {
            (
                *r.path.iter().rev().nth(0).unwrap_or(&0) as usize,
                *r.path.iter().rev().nth(1).unwrap_or(&0) as usize,
            )
        });
        let mut route = Route::new(curr, 0, Vec::new());
        while state.len + route.path.len() < T {
            let next = loop {
                let n = rng.get_item(&self.edges[curr]);
                if *n != prev {
                    break *n;
                }
            };
            route.path.push(next as i32);
            prev = curr;
            curr = next;
        }
        state.add_route(route);
    }

    fn solve(&self) -> State {
        let mut state = State::new();
        // とりあえずランダムウォークで埋める
        self.random_walk_to_fill(&mut state);
        state
    }
}

fn main() {
    let solver = Solver::new();
    let state = solver.solve();
    solver.output_state(&state);
}
