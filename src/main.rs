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

pub const TL: f64 = 1.95;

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
    // fn register(&mut self, bits: &[u8]) {
    //     let mut curr = 0;
    //     for &b in bits {
    //         let b = b as usize;
    //         if let Some(next) = self.nodes[curr].children[b] {
    //             curr = next;
    //         } else {
    //             self.nodes[curr].children[b] = Some(self.nodes.len());
    //             curr = self.nodes.len();
    //             self.nodes.push(Node::default());
    //         }
    //     }
    //     self.nodes[curr].terminal_count += 1;
    //     if self.nodes[curr].terminal_count == 1 {
    //         self.unique_count += 1;
    //     }
    // }
    fn register(&mut self, bits: &[u8]) {
        let mut curr = 0;
        for &b in bits {
            let b = b as usize;
            if let Some(next) = self.nodes[curr].children[b] {
                curr = next;
            } else {
                // 先に push して、その時のインデックス（len - 1）を使う
                let next_idx = self.nodes.len();
                self.nodes.push(Node::default());
                // 親ノードの子リストを更新
                self.nodes[curr].children[b] = Some(next_idx);
                curr = next_idx;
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

    fn score(&self) -> usize {
        let mut score = 0;
        for trie in &self.stored {
            score += trie.unique_count;
        }
        score
    }

    fn check_add_route(&self, route: &Route) -> bool {
        if self.len + route.path.len() > T {
            return false;
        }
        let (_, prev) = self.get_last2();
        route.path[0] != prev as i32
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

        // 全てのルートの path を逆順に繋げたイテレータを作り、
        // -1 (塗り替え操作) を除外して、純粋な頂点番号だけを後ろから 2 つ取る
        let mut last_vertices = self
            .routes
            .iter()
            .rev()
            .flat_map(|r| r.path.iter().rev())
            .filter(|&&p| p != -1)
            .take(2);

        let curr = *last_vertices.next().unwrap_or(&0) as usize;
        let prev = *last_vertices.next().unwrap_or(&0) as usize;

        (curr, prev)
    }
}

struct PreCompute {
    routes: [Vec<Route>; N], // 使用する Route を決め打ち, ここにはクエリ 2 は含まれない route[i] : i から始まる route 一覧, to は route を参照
}

struct Solver {
    edges: [Vec<usize>; N],
}

#[derive(Clone)]
struct Policy {
    dye_thres: [usize; N],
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
        // routes 短い順に sort
        for rts in &mut routes {
            rts.sort_by_key(|r| r.path.len());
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

    fn get_ice_by_route_and_policy(
        &self,
        state: &State,
        route: &Route,
        policy: &Policy,
    ) -> Vec<u8> {
        let mut turn = state.len;
        let mut ice = Vec::new();
        for &p in &route.path {
            turn += 1;
            if p == -1 {
                continue; // 本来は入り得ない
            }
            if is_store(p as usize) {
                return ice; // 最後に入る
            } else {
                let is_red = state.isRed[p as usize] || (turn >= policy.dye_thres[p as usize]);
                // let is_red = state.isRed[p as usize]; // 本来はだめ！
                turn += 1;
                ice.push(if is_red { 1 } else { 0 });
            }
        }
        ice // 到達しないはず
    }

    fn find_route(
        &self,
        pre: &PreCompute,
        rng: &mut Random,
        state: &State,
        policy: &Policy,
    ) -> Option<Route> {
        let (curr, _) = state.get_last2();
        for route in &pre.routes[curr] {
            if !state.check_add_route(route) {
                continue;
            }
            let ice = self.get_ice_by_route_and_policy(state, route, policy);
            if !state.stored[route.to].find(&ice) {
                return Some(route.clone());
            }
        }
        // なくても規定ターン以内ならやり直す
        if state.len < 8000 {
            for route in &pre.routes[curr] {
                if state.check_add_route(route) {
                    return Some(route.clone());
                }
            }
        }
        return None;
    }

    fn gen_ans_by_policy(&self, pre: &PreCompute, rng: &mut Random, policy: &Policy) -> State {
        let mut state = State::new();
        let mut isRed = [false; N];
        while let Some(route) = self.find_route(&pre, rng, &state, policy) {
            let mut turn = state.len;
            let mut new_path = Vec::new(); // 塗り替えを行うようにした path
            // gen_ans_by_policy 内のループ修正
            for &p in &route.path {
                let p_idx = p as usize;
                if is_store(p_idx) {
                    new_path.push(p as i32);
                    turn += 1;
                } else {
                    new_path.push(p as i32);
                    turn += 1;
                    // まだ赤くない、かつ閾値を超えていたら塗り替えアクションを挿入
                    if !isRed[p_idx] && turn + 1 >= policy.dye_thres[p_idx] {
                        new_path.push(-1); // 塗り替え
                        isRed[p_idx] = true;
                        turn += 1;
                    }
                }
            }
            let new_route = Route::new(route.from, route.to, new_path);
            if state.check_add_route(&new_route) {
                state.add_route(new_route);
            } else {
                break;
            }
        }
        // eprintln!("Generated length: {}", state.len);
        self.random_walk_to_fill(&mut state);
        state
    }

    // fn solve(&self, timer: &Timer) -> State {
    //     let pre = self.pre_compute(200, 20);
    //     let mut rng = Random::new(0);
    //     let mut best_policy = Policy { dye_thres: [0; N] };
    //     // let mut best_policy = Policy { dye_thres: [2; N] };
    //     for i in 0..N {
    //         if !is_store(i) {
    //             best_policy.dye_thres[i] = rng.get(0..8000);
    //         }
    //     }
    //     let mut best_state = self.gen_ans_by_policy(&pre, &mut rng, &best_policy);

    //     let mut best_score = best_state.score();

    //     while timer.get_time() < TL {
    //         // policy を少し変える
    //         let mut new_policy = best_policy.clone();
    //         let change_count = rng.get(1..5);
    //         for _ in 0..change_count {
    //             let i = rng.get(0..N);
    //             if !is_store(i) {
    //                 new_policy.dye_thres[i] = rng.get(0..8000);
    //             }
    //         }
    //         let new_state = self.gen_ans_by_policy(&pre, &mut rng, &new_policy);
    //         let new_score = new_state.score();
    //         if new_score > best_score {
    //             best_score = new_score;
    //             best_policy = new_policy;
    //             best_state = new_state;
    //             // eprintln!("New best score: {}", best_score);
    //         }
    //     }
    //     return best_state;
    // }
    fn solve(&self, timer: &Timer) -> State {
        let pre = self.pre_compute(300, 20);
        // 300 -> 1029
        // let pre = self.pre_compute(400, 30);
        let mut rng = Random::new(42);

        // 初期設定
        let mut best_policy = Policy {
            dye_thres: [4000; N],
        };
        for i in 0..N {
            if !is_store(i) {
                best_policy.dye_thres[i] = rng.get(500..8000);
            }
        }

        let mut current_policy = best_policy.clone();
        let mut current_state = self.gen_ans_by_policy(&pre, &mut rng, &current_policy);
        let mut current_score = current_state.score();

        let mut best_state = current_state;
        let mut best_score = current_score;

        // 焼きなましパラメータ
        let start_temp: f64 = 10.0; // スコア差に対してどれくらい許容するか
        let end_temp: f64 = 0.1;

        let mut iter = 0;
        while timer.get_time() < TL {
            iter += 1;
            let time_ratio = timer.get_time() / TL;
            let temp = start_temp + (end_temp - start_temp) * time_ratio;

            // --- 近傍操作 ---
            let mut next_policy = current_policy.clone();
            let change_count = rng.get(2..8); // あまり変えすぎないのがコツ
            for _ in 0..change_count {
                let i = rng.get(K..N);
                // 現在値から少しずらす(pm1000)か、完全に新しくするか
                if rng.get_f() < 0.7 {
                    let diff = rng.get(0..2001) as i32 - 1000;
                    next_policy.dye_thres[i] =
                        (next_policy.dye_thres[i] as i32 + diff).max(500).min(9500) as usize;
                } else {
                    next_policy.dye_thres[i] = rng.get(500..9500);
                }
            }

            // --- 評価 ---
            let next_state = self.gen_ans_by_policy(&pre, &mut rng, &next_policy);
            let next_score = next_state.score();

            // --- 受理判定 (焼きなまし) ---
            let score_diff = next_score as f64 - current_score as f64;
            // 改悪でも確率的に受理
            if score_diff >= 0.0 || rng.get_f() < (score_diff / temp).exp() {
                current_score = next_score;
                current_policy = next_policy;

                if current_score > best_score {
                    best_score = current_score;
                    best_state = next_state;
                    eprintln!("Iter: {}, New best score: {}", iter, best_score);
                }
            }
        }
        eprintln!("Total iterations: {}", iter);
        best_state
    }
}

fn main() {
    let timer = Timer::new();
    let solver = Solver::new();
    let state = solver.solve(&timer);
    solver.output_state(&state);
}
