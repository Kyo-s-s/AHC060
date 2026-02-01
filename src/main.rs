use std::collections::{HashMap, VecDeque};

const N: usize = 100;
const K: usize = 10;
const T: usize = 10000;

use std::time::SystemTime;

pub struct Timer {
    start: SystemTime,
}

impl Timer {
    pub fn new() -> Timer {
        Timer {
            start: SystemTime::now(),
        }
    }

    pub fn get_time(&self) -> f64 {
        let elapsed = self.start.elapsed().expect("Time elapsed failed");
        let elapsed_secs = elapsed.as_secs() as f64;
        let elapsed_micros = elapsed.subsec_micros() as f64;
        elapsed_secs + elapsed_micros / 1_000_000.0
    }
}

pub const TL: f64 = 1.9;

fn is_store(i: usize) -> bool {
    return i < K;
}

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

    fn find(&self, bits: &[u8]) -> bool {
        let mut curr = 0;
        for &b in bits {
            let b = b as usize;
            if let Some(next) = self.nodes[curr].children[b] {
                curr = next;
            } else {
                return false;
            }
        }
        self.nodes[curr].terminal_count > 0
    }
}

struct PathNode {
    v: usize,
    parent: Option<usize>,
}

struct PathTree {
    nodes: Vec<PathNode>,
}

impl PathTree {
    fn new(start_v: usize) -> Self {
        Self {
            nodes: vec![PathNode {
                v: start_v,
                parent: None,
            }],
        }
    }

    // 新しい頂点を追加し、そのノードのインデックスを返す
    fn append(&mut self, parent_idx: usize, v: usize) -> usize {
        let new_idx = self.nodes.len();
        self.nodes.push(PathNode {
            v,
            parent: Some(parent_idx),
        });
        new_idx
    }

    // 指定したインデックスから親を遡って経路（頂点リスト）を復元する
    // ※ start は含まず、移動の軌跡だけを返すように調整
    fn get_path(&self, mut node_idx: usize) -> Vec<usize> {
        let mut path = Vec::new();
        while let Some(parent_idx) = self.nodes[node_idx].parent {
            path.push(self.nodes[node_idx].v);
            node_idx = parent_idx;
        }
        path.reverse();
        path
    }
}

#[derive(Debug, Clone)]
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

    fn check_add_route(&self, route: &Route) -> bool {
        let (_, prev) = self.get_last2();
        route.path[0] != prev as i32
    }

    fn get_ice_by_route(&self, route: &Route) -> Vec<u8> {
        let mut ice = Vec::new();
        for &p in &route.path {
            if p == -1 {
                // pass
            } else if is_store(p as usize) {
                return ice; // 本来はちゃんとチェック
            } else {
                ice.push(if self.isRed[p as usize] { 1 } else { 0 });
            }
        }
        ice
    }

    // path がつながっていることは前提
    fn add_route(&mut self, route: Route) {
        let (mut curr, _) = self.get_last2();
        self.len += route.path.len();
        let mut ice = Vec::new();
        for &p in &route.path {
            if p == -1 {
                self.isRed[curr] = true;
                continue;
            }
            if is_store(p as usize) {
                self.stored[p as usize].register(&ice);
                ice.clear();
            } else {
                ice.push(if self.isRed[p as usize] { 1 } else { 0 });
            }
            curr = p as usize;
        }
        self.routes.push(route);
    }

    fn get_last2(&self) -> (usize, usize) {
        if self.routes.is_empty() {
            return (0, 0);
        }
        if self.routes.last().unwrap().path.len() == 1 {
            let curr = *self.routes.last().unwrap().path.last().unwrap() as usize;
            let prev = if self.routes.len() >= 2 {
                let r = &self.routes[self.routes.len() - 2];
                *r.path.last().unwrap() as usize
            } else {
                0
            };
            return (curr, prev);
        }
        self.routes.last().map_or((0, 0), |r| {
            (
                *r.path.iter().rev().nth(0).unwrap_or(&0) as usize,
                *r.path.iter().rev().nth(1).unwrap_or(&0) as usize,
            )
        })
    }
}

struct PreCompute {
    routes: [Vec<Route>; N], // 使用する Route を決め打ち, ここにはクエリ 2 は含まれない route[i] : i から始まる route 一覧, to は route を参照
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

    fn pre_compute(&self, max_routes: usize, max_len: usize) -> PreCompute {
        let mut routes = std::array::from_fn(|_| Vec::new());

        for start in 0..N {
            // (現在地, 直前の頂点, 経路のノードID)
            let mut queue = VecDeque::new();
            let mut tree = PathTree::new(start);
            queue.push_back((start, start, 0));

            // 訪問管理はシンプルに (現在地, 経路長, 通った木の数) くらいで
            // 多様性を残しつつ爆発を抑える
            let mut visited_count = vec![vec![0; max_len + 1]; N];

            while let Some((curr, prev, node_id)) = queue.pop_front() {
                if routes[start].len() >= max_routes {
                    break;
                }

                for &next in &self.edges[curr] {
                    if next == prev {
                        continue;
                    }

                    let next_node_id = tree.append(node_id, next);
                    let path = tree.get_path(next_node_id); // ここは必要最小限に

                    if is_store(next) {
                        routes[start].push(Route::new(
                            start,
                            next,
                            path.iter().map(|&v| v as i32).collect(),
                        ));
                    } else if path.len() < max_len {
                        // 同じ頂点に同じ長さで来るルートを数回までは許容する
                        if visited_count[next][path.len()] < 3 {
                            visited_count[next][path.len()] += 1;
                            queue.push_back((next, curr, next_node_id));
                        }
                    }
                }
            }
        }
        PreCompute { routes }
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
        let (mut curr, mut prev) = state.get_last2();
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

    fn find_route(&self, pre: &PreCompute, state: &State) -> Option<Route> {
        let (curr, _) = state.get_last2();
        for route in &pre.routes[curr] {
            if !state.check_add_route(route) {
                continue;
            }
            let ice = state.get_ice_by_route(route);
            if !state.stored[route.to].find(&ice) {
                return Some(route.clone());
            }
        }
        return None;
    }

    fn solve(&self, timer: &Timer) -> State {
        let pre = self.pre_compute(50, 20);
        let mut state = State::new();
        while let Some(route) = self.find_route(&pre, &state)
            && timer.get_time() < TL
        {
            state.add_route(route);
        }
        self.random_walk_to_fill(&mut state);
        state
    }
}

fn main() {
    let timer = Timer::new();
    let solver = Solver::new();
    let state = solver.solve(&timer);
    solver.output_state(&state);
}
