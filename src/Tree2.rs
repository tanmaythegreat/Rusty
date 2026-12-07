// region Segment Tree
//
// One trait (`SegSpec`) describes *your problem*; `SegmentTree<S>` is the generic engine.
//
//     let mut st = SegmentTree::new(&a, AddSum);   // ready-made spec
//     st.update_range(2, 5, &10);                  // add 10 to a[2..=5]
//     let s = st.get_range(0, 7);                  // sum of a[0..=7]
//
// New problem?  Write `impl SegSpec for MyProblem { .. }` (rust-analyzer's
// "Implement missing members" generates the stubs) or use the `seg_spec!` macro below.

/// Everything the tree needs to know about your problem, in one place.
///
/// ```ignore
/// // range add, range sum
/// struct AddSum;
/// impl SegSpec for AddSum {
///     type T = i64;                      // a node stores the sum of its segment
///     type V = i64;                      // an update is "add x to every element"
///     fn identity(&self) -> i64 { 0 }
///     fn combine(&self, a: &i64, b: &i64) -> i64 { a + b }
///     fn apply(&self, t: &i64, v: &i64, l: usize, r: usize) -> i64 { t + v * (r - l + 1) as i64 }
///     fn compose(&self, old: &i64, new: &i64) -> i64 { old + new }
/// }
/// ```
///
/// The methods take `&self`, so a spec can carry data (e.g. a modulus). Because every spec is a
/// *named type*, you can write `SegmentTree<AddSum>` in struct fields, function signatures, `Vec`s...
pub trait SegSpec {
	/// Aggregate stored in every node (sum, min, `(sum, count)`, a `Vec` ...).
	type T: Clone;
	/// A pending range update, a "lazy tag" (`+x`, `assign x`, `(a, b)` for `a*x+b` ...).
	type V: Clone;

	/// Neutral element of `combine`. Also fills the padding leaves.
	fn identity(&self) -> Self::T;

	/// Merge the aggregates of two adjacent segments (`a` is the left one).
	fn combine(&self, a: &Self::T, b: &Self::T) -> Self::T;

	/// Segment `[l, r]` has aggregate `t`; return its aggregate after update `v` hits *every*
	/// element of the segment. (Use `r - l + 1` if the result depends on the length.)
	fn apply(&self, t: &Self::T, v: &Self::V, l: usize, r: usize) -> Self::T;

	/// `old` is already pending and `new` arrives later: return the single update equal to
	/// "`old`, then `new`". The tree handles the "nothing pending" case itself, so there is no
	/// `Option` to deal with here.
	fn compose(&self, old: &Self::V, new: &Self::V) -> Self::V;

	/// `v` is an update given for segment `[pl, pr]`; return the equivalent update for its
	/// sub-segment `[l, r]`.
	///
	/// Default: the same value. That is right for add / assign / affine / xor / ... — override it
	/// only for position-dependent updates (e.g. "add an arithmetic progression").
	/// It must be a plain restriction: restricting in two steps == restricting in one.
	#[allow(unused_variables)]
	fn propagate(&self, v: &Self::V, l: usize, r: usize, pl: usize, pr: usize) -> Self::V {
		v.clone()
	}
}

/// Lazy segment tree over `S::T` values with `S::V` range updates. 0-based, inclusive ranges.
///
/// Convention: `nodes[i].0` is *always* up to date for the updates that reached node `i`;
/// `nodes[i].1` is a tag still pending for `i`'s two children. So reading any node's value
/// is always safe, and only the path you walk needs to be pushed down.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct SegmentTree<S: SegSpec> {
	n: usize,
	n_padded: usize,
	nodes: Vec<(S::T, Option<S::V>)>,
	spec: S,
}

#[allow(dead_code)]
impl<S: SegSpec> SegmentTree<S> {
	/// Builds the tree from `a`. `O(n)`
	pub fn new(a: &[S::T], spec: S) -> Self {
		let n = a.len();
		let n_padded = n.next_power_of_two(); // 0 -> 1
		let mut nodes = vec![(spec.identity(), None); 2 * n_padded];
		for (i, x) in a.iter().enumerate() {
			nodes[n_padded + i].0 = x.clone();
		}
		for i in (1..n_padded).rev() {
			nodes[i].0 = spec.combine(&nodes[2 * i].0, &nodes[2 * i + 1].0);
		}
		Self { n, n_padded, nodes, spec }
	}

	pub fn len(&self) -> usize {
		self.n
	}

	pub fn is_empty(&self) -> bool {
		self.n == 0
	}

	/// Aggregate of the whole array. `O(1)`
	pub fn all(&self) -> &S::T {
		&self.nodes[1].0
	}

	/// Value at index `p`. `O(log n)`
	pub fn get(&mut self, p: usize) -> S::T {
		self.get_range(p, p)
	}

	/// `combine` of all elements in `[l, r]`. `O(log n)`
	pub fn get_range(&mut self, l: usize, r: usize) -> S::T {
		self.query_range(l, r, &mut |t| t.clone(), &mut |s, a, b| s.combine(&a, &b))
	}

	/// Like `get_range`, but you choose what to read from each covering node (`getter`) and how
	/// to merge those readings (`merge`). Use it when `T` is big and cloning it is wasteful, or
	/// when a query needs only part of a node's information. `O(log n)`
	pub fn get_range_custom<U>(
		&mut self,
		l: usize,
		r: usize,
		mut getter: impl FnMut(&S::T) -> U,
		mut merge: impl FnMut(U, U) -> U,
	) -> U {
		self.query_range(l, r, &mut getter, &mut |_, a, b| merge(a, b))
	}

	/// Update the single element `i`. `O(log n)`
	pub fn update(&mut self, i: usize, v: &S::V) {
		self.update_range(i, i, v);
	}

	/// Update every element of `[l, r]` by `v`. `O(log n)`
	pub fn update_range(&mut self, l: usize, r: usize, v: &S::V) {
		assert!(l <= r && r < self.n, "invalid range [{}, {}] for length {}", l, r, self.n);
		self.update_rec(1, 0, self.n_padded - 1, l, r, v);
	}

	/// All current elements. `O(n)`
	pub fn get_all_elements(&mut self) -> Vec<S::T> {
		let mut v = Vec::new();
		self.get_all_elements_into(&mut v);
		v
	}

	/// Same as `get_all_elements` but reuses the caller's buffer. `O(n)`
	pub fn get_all_elements_into(&mut self, out: &mut Vec<S::T>) {
		out.clear();
		out.resize(self.n, self.spec.identity());
		self.collect(1, 0, self.n_padded - 1, out);
	}

	/// Shortest non-empty prefix for which `pred(prefix_aggregate, prefix_length)` is true,
	/// returned as its **length** (= last index + 1), or `None` if even the whole array fails.
	/// `O(log n)`
	///
	/// `pred` must be monotone: once true for a prefix, true for every longer one.
	///
	/// ```ignore
	/// st.find_first(|sum, _len| *sum >= k)   // first prefix whose sum reaches k
	/// ```
	pub fn find_first(&mut self, mut pred: impl FnMut(&S::T, usize) -> bool) -> Option<usize> {
		if self.n == 0 || !pred(&self.nodes[1].0, self.n) {
			return None;
		}
		// invariant: pred(acc + aggregate(node)) is true, acc = everything left of `node`
		let mut acc = self.spec.identity();
		let (mut node, mut left, mut right) = (1usize, 0usize, self.n_padded - 1);
		while left != right {
			self.push(node, left, right);
			let mid = left + (right - left) / 2;
			let with_left = self.spec.combine(&acc, &self.nodes[2 * node].0);
			if pred(&with_left, mid + 1) {
				node = 2 * node;
				right = mid;
			} else {
				acc = with_left;
				node = 2 * node + 1;
				left = mid + 1;
			}
		}
		if left < self.n { Some(left + 1) } else { None }
	}

	// ---------------------------------------------------------------- internals

	/// Apply `v` (already expressed for `[left, right]`) to `node` and remember it for the children.
	#[inline]
	fn apply_to(&mut self, node: usize, left: usize, right: usize, v: &S::V) {
		let spec = &self.spec;
		let slot = &mut self.nodes[node];
		slot.0 = spec.apply(&slot.0, v, left, right);
		if left != right {
			slot.1 = Some(match slot.1.take() {
				Some(old) => spec.compose(&old, v),
				None => v.clone(),
			});
		}
	}

	/// Hand the pending tag of the internal node `node` down to its children.
	#[inline]
	fn push(&mut self, node: usize, left: usize, right: usize) {
		if let Some(v) = self.nodes[node].1.take() {
			let mid = left + (right - left) / 2;
			let lv = self.spec.propagate(&v, left, mid, left, right);
			let rv = self.spec.propagate(&v, mid + 1, right, left, right);
			self.apply_to(2 * node, left, mid, &lv);
			self.apply_to(2 * node + 1, mid + 1, right, &rv);
		}
	}

	#[inline]
	fn pull(&mut self, node: usize) {
		self.nodes[node].0 = self.spec.combine(&self.nodes[2 * node].0, &self.nodes[2 * node + 1].0);
	}

	fn update_rec(&mut self, node: usize, left: usize, right: usize, l: usize, r: usize, v: &S::V) {
		if left > r || right < l {
			return;
		}
		if l <= left && right <= r {
			let here = self.spec.propagate(v, left, right, l, r);
			self.apply_to(node, left, right, &here);
			return;
		}
		self.push(node, left, right);
		let mid = left + (right - left) / 2;
		self.update_rec(2 * node, left, mid, l, r, v);
		self.update_rec(2 * node + 1, mid + 1, right, l, r, v);
		self.pull(node);
	}

	/// `merge` also receives the spec so that `get_range` needs no borrow of `self` inside a closure.
	fn query_range<U>(
		&mut self,
		l: usize,
		r: usize,
		getter: &mut impl FnMut(&S::T) -> U,
		merge: &mut impl FnMut(&S, U, U) -> U,
	) -> U {
		assert!(l <= r && r < self.n, "invalid range [{}, {}] for length {}", l, r, self.n);
		self.query_rec(1, 0, self.n_padded - 1, l, r, getter, merge).unwrap()
	}

	fn query_rec<U>(
		&mut self,
		node: usize,
		left: usize,
		right: usize,
		l: usize,
		r: usize,
		getter: &mut impl FnMut(&S::T) -> U,
		merge: &mut impl FnMut(&S, U, U) -> U,
	) -> Option<U> {
		if left > r || right < l {
			return None;
		}
		if l <= left && right <= r {
			return Some(getter(&self.nodes[node].0));
		}
		self.push(node, left, right);
		let mid = left + (right - left) / 2;
		let a = self.query_rec(2 * node, left, mid, l, r, getter, merge);
		let b = self.query_rec(2 * node + 1, mid + 1, right, l, r, getter, merge);
		match (a, b) {
			(Some(a), Some(b)) => Some(merge(&self.spec, a, b)),
			(a, None) => a,
			(None, b) => b,
		}
	}

	fn collect(&mut self, node: usize, left: usize, right: usize, out: &mut [S::T]) {
		if left >= self.n {
			return; // pure padding
		}
		if left == right {
			out[left] = self.nodes[node].0.clone();
			return;
		}
		self.push(node, left, right);
		let mid = left + (right - left) / 2;
		self.collect(2 * node, left, mid, out);
		self.collect(2 * node + 1, mid + 1, right, out);
	}
}

/// Optional sugar: define a spec in a few lines (no `impl` boilerplate).
/// `propagate(..)` is optional; leave it out unless the update depends on position.
///
/// ```ignore
/// seg_spec!(MaxAdd {
///     T = i64, V = i64,
///     identity = i64::MIN,
///     combine(a, b) = *a.max(b),
///     apply(t, v, _l, _r) = t + v,
///     compose(old, new) = old + new,
/// });
/// let mut st = SegmentTree::new(&a, MaxAdd);
/// ```
#[allow(unused_macros)]
macro_rules! seg_spec {
    (
        $name:ident {
            T = $t:ty, V = $v:ty,
            identity = $id:expr,
            combine($ca:ident, $cb:ident) = $ce:expr,
            apply($at:ident, $av:ident, $al:ident, $ar:ident) = $ae:expr,
            compose($co:ident, $cn:ident) = $coe:expr
            $(, propagate($pv:ident, $pl:ident, $pr:ident, $ppl:ident, $ppr:ident) = $pe:expr)?
            $(,)?
        }
    ) => {
        #[derive(Clone, Copy, Debug)]
        #[allow(dead_code)]
        struct $name;
        impl SegSpec for $name {
            type T = $t;
            type V = $v;
            fn identity(&self) -> $t { $id }
            fn combine(&self, $ca: &$t, $cb: &$t) -> $t { $ce }
            fn apply(&self, $at: &$t, $av: &$v, $al: usize, $ar: usize) -> $t { $ae }
            fn compose(&self, $co: &$v, $cn: &$v) -> $v { $coe }
            $(
                #[allow(unused_variables)]
                fn propagate(&self, $pv: &$v, $pl: usize, $pr: usize, $ppl: usize, $ppr: usize) -> $v { $pe }
            )?
        }
    };
}

// ------------------------------------------------------------------ ready-made specs (i64)
// They are also templates: copy one and change the types / formulas.

seg_spec!(AddSum { // range add,    range sum
    T = i64, V = i64, identity = 0,
    combine(a, b) = a + b,
    apply(t, v, l, r) = t + v * (r - l + 1) as i64,
    compose(old, new) = old + new,
});
seg_spec!(AddMin { // range add,    range min
    T = i64, V = i64, identity = i64::MAX,
    combine(a, b) = *a.min(b),
    apply(t, v, _l, _r) = t + v,
    compose(old, new) = old + new,
});
seg_spec!(AddMax { // range add,    range max
    T = i64, V = i64, identity = i64::MIN,
    combine(a, b) = *a.max(b),
    apply(t, v, _l, _r) = t + v,
    compose(old, new) = old + new,
});
seg_spec!(AssignSum { // range assign, range sum
    T = i64, V = i64, identity = 0,
    combine(a, b) = a + b,
    apply(_t, v, l, r) = v * (r - l + 1) as i64,
    compose(_old, new) = *new,
});
seg_spec!(AssignMin { // range assign, range min
    T = i64, V = i64, identity = i64::MAX,
    combine(a, b) = *a.min(b),
    apply(_t, v, _l, _r) = *v,
    compose(_old, new) = *new,
});

/// Range affine update `x -> a*x + b (mod m)`, range sum mod `m`.
/// Written out by hand to show a spec that carries data (`m`) and a non-trivial `compose`.
/// Needs `m < 3e9` so that the products fit in `u64`.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct AffineSum {
	pub m: u64,
}
impl SegSpec for AffineSum {
	type T = u64; // sum mod m
	type V = (u64, u64); // (a, b)
	fn identity(&self) -> u64 {
		0
	}
	fn combine(&self, x: &u64, y: &u64) -> u64 {
		(x + y) % self.m
	}
	fn apply(&self, t: &u64, v: &(u64, u64), l: usize, r: usize) -> u64 {
		let len = (r - l + 1) as u64 % self.m;
		(v.0 * t + v.1 * len) % self.m
	}
	// old: x -> a1*x + b1, then new: x -> a2*x + b2   =>   x -> a2*a1*x + (a2*b1 + b2)
	fn compose(&self, old: &(u64, u64), new: &(u64, u64)) -> (u64, u64) {
		(new.0 * old.0 % self.m, (new.0 * old.1 + new.1) % self.m)
	}
}
// endregion
