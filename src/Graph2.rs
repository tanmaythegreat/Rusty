use std::collections::{BinaryHeap, VecDeque};
use std::cmp::Reverse;
use std::io;
use std::mem::take;
use std::ops::ControlFlow;

/// Generic BFS / 0-1 BFS Engine
#[inline(always)]
pub fn bfs_search<V, W, B>(
	mut q: VecDeque<(V, W)>,
	mut f: impl FnMut(V, W, &mut VecDeque<(V, W)>) -> ControlFlow<B>,
) -> Option<B> {
	while let Some((v, w)) = q.pop_front() {
		if let ControlFlow::Break(res) = f(v, w, &mut q) {
			return Some(res);
		}
	}
	None
}



struct DfsState<'a> {
	adj: &'a[Vec<usize>],
	visited: Vec<bool>,
	tin: Vec<usize>,
	timer: usize,
}

impl<'a> DfsState<'a>{
	fn dfs(&mut self, u: usize, p: usize) {
		self.visited[u] = true;
		self.timer += 1;
		self.tin[u] = self.timer;

		for &v in &self.adj[u] {
			if !self.visited[v] {
				self.dfs(v, u);
			}
		}
	}
}


/// Generic Dijkstra / A* Engine
/// Uses `Reverse` to get a min-heap directly from the standard library.
#[inline(always)]
pub fn dijkstra_search<V, W: Ord, B>(
	mut heap: BinaryHeap<Reverse<(W, V)>>,
	mut f: impl FnMut(V, W, &mut BinaryHeap<Reverse<(W, V)>>) -> ControlFlow<B>,
) -> Option<B> {
	while let Some(Reverse((w, v))) = heap.pop() {
		if let ControlFlow::Break(res) = f(v, w, &mut heap) {
			return Some(res);
		}
	}
	None
}


/// Standard Unweighted BFS
pub fn bfs(adj: &[Vec<usize>], s: usize) -> (Vec<usize>, Vec<usize>) {
	let n = adj.len();
	let mut dist = vec![usize::MAX; n];
	let mut par = vec![usize::MAX; n];
	dist[s] = 0;
	let mut q = VecDeque::from([(s, 0)]);

	bfs_search(q, |u, d, q| {
		for &v in &adj[u] {
			if dist[v] == usize::MAX {
				dist[v] = d + 1;
				par[v] = u;
				q.push_back((v, d + 1));
			}
		}
		ControlFlow::<()>::Continue(())
	});
	(dist, par)
}

/// Standard Dijkstra (Weighted)
/// Uses `Option<W>` for distances to safely handle any weight type without needing an `INF` constant.
pub fn dijkstra<W: Copy + Ord + std::ops::Add<Output = W> + Default>(
	adj: &[Vec<(usize, W)>],
	s: usize
) -> (Vec<Option<W>>, Vec<usize>) {
	let n = adj.len();
	let mut dist: Vec<Option<W>> = vec![None; n];
	let mut par = vec![usize::MAX; n];
	dist[s] = Some(W::default());
	let mut heap = BinaryHeap::from([Reverse((W::default(), s))]);

	dijkstra_search(heap, |u, d, heap| {
		if Some(d) > dist[u] { return ControlFlow::Continue; } // Stale check
		for &(v, w) in &adj[u] {
			let nd = d + w;
			if dist[v].map_or(true, |old| nd < old) {
				dist[v] = Some(nd);
				par[v] = u;
				heap.push(Reverse((nd, v)));
			}
		}
		ControlFlow::Continue
	});
	(dist, par)
}

/// 0-1 BFS
pub fn bfs01(adj: &[Vec<(usize, u8)>], s: usize) -> Vec<Option<usize>> {
	let n = adj.len();
	let mut dist = vec![None; n];
	dist[s] = Some(0);
	let mut q = VecDeque::from([(s, 0usize)]);

	bfs_search(q, |u, d, q| {
		if Some(d) > dist[u] { return ControlFlow::Continue; }
		for &(v, c) in &adj[u] {
			let nd = d + c as usize;
			if dist[v].map_or(true, |old| nd < old) {
				dist[v] = Some(nd);
				if c == 0 { q.push_front((v, nd)) } else { q.push_back((v, nd)) }
			}
		}
		ControlFlow::Continue
	});
	dist
}

/// DFS Tree (Euler Tour / Entry-Exit Times)
pub fn dfs_tree(adj: &[Vec<usize>], root: usize) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
	let n = adj.len();
	let mut tin = vec![0; n];
	let mut tout = vec![0; n];
	let mut order = Vec::with_capacity(n);
	let mut seen = vec![false; n];

	dfs(
		root,
		|u| adj[u].iter().copied(),
		|v, path| {
			if seen[v] { return ControlFlow::Continue(false); } // Prune already visited
			seen[v] = true;
			tin[v] = order.len();
			order.push(v);
			ControlFlow::Continue(true)
		},
		|u, _| {
			tout[u] = order.len() - 1;
			ControlFlow::Continue
		},
	);
	(tin, tout, order)
}


/// Topological Sort (Kahn's Algorithm)
/// if `adj[a] contains b` --> index of a < b
/// if a points to b then a should come before b
pub fn toposort(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
	let n = adj.len();
	let mut indeg = vec![0; n];
	for u in 0..n { for &v in &adj[u] { indeg[v] += 1; } }

	let mut q: VecDeque<_> = (0..n).filter(|&i| indeg[i] == 0).collect();
	let mut order = Vec::with_capacity(n);

	while let Some(u) = q.pop_front() {
		order.push(u);
		for &v in &adj[u] {
			indeg[v] -= 1;
			if indeg[v] == 0 { q.push_back(v); }
		}
	}
	if order.len() == n { Some(order) } else { None }
}

/// Path Reconstruction
pub fn path_to(par: &[usize], s: usize, mut t: usize) -> Vec<usize> {
	let mut p = vec![t];
	while t != s { t = par[t]; p.push(t); }
	p.reverse();
	p
}


/// `vis` .
///  - pass 1 on `adj`  : `vis` is the finish order of the whole graph
///  - pass 2 on `radj` : `vis` after one dfs() call is exactly one SCC
struct kosaraju_DFS_State<'a> {
	adj: &'a [Vec<usize>],
	visited: Vec<bool>,
	vis: Vec<usize>,
}

impl<'a> kosaraju_DFS_State<'a> {
	fn dfs(&mut self, v: usize) {
		self.visited[v] = true;
		for &w in &self.adj[v] {
			if !self.visited[w] {
				self.dfs(w);
			}
		}
		self.vis.push(v);
	}
}

/// Kosaraju on an adjacency list (nodes 0..n).
/// Returns (scc, comp_id, scc_adj):
///  - scc[c]     : nodes of component c, components in topological order
///  - comp_id[v] : component index of node v
///  - scc_adj[c] : the condensation graph (DAG of SCCs), no duplicate edges,
///                 no self-loops. Every edge goes c -> d with d > c.
fn kosaraju(adj: &[Vec<usize>]) -> (Vec<Vec<usize>>, Vec<usize>, Vec<Vec<usize>>) {
	let n = adj.len();

	let mut radj = vec![Vec::new(); n];
	for u in 0..n {
		for &v in &adj[u] {
			radj[v].push(u);
		}
	}

	let mut d1 = kosaraju_DFS_State { adj, visited: vec![false; n], vis: Vec::with_capacity(n) };
	for i in 0..n {
		if !d1.visited[i] {
			d1.dfs(i);
		}
	}

	let mut d2 = kosaraju_DFS_State { adj: &radj, visited: vec![false; n], vis: Vec::with_capacity(n) };
	let mut scc = Vec::with_capacity(n);
	let mut comp_id = vec![0; n];
	for &i in d1.vis.iter().rev() {
		if !d2.visited[i] {
			d2.dfs(i);
			let comp = take(&mut d2.vis);
			for &v in &comp {
				comp_id[v] = scc.len();
			}
			scc.push(comp);
		}
	}

	let k = scc.len();
	let mut scc_adj = vec![Vec::new(); k];
	let mut mark = vec![usize::MAX; k]; // mark[d] == c  =>  edge c -> d already added
	for c in 0..k {
		for &u in &scc[c] {
			for &v in &adj[u] {
				let d = comp_id[v];
				if d != c && mark[d] != c {
					mark[d] = c;
					scc_adj[c].push(d);
				}
			}
		}
	}
	(scc, comp_id, scc_adj)
}



