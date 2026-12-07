use std::fmt::Debug;
use std::io::stdin;
use std::iter::FromIterator;
use std::str::FromStr;
use std::sync::atomic::Ordering::AcqRel;

fn main() {
	solve();
}

// region Input
#[inline(always)]

fn word() -> String {
	let mut inp = String::new();
	stdin().read_line(&mut inp).unwrap();
	inp.trim().to_string()
}
#[inline(always)]
fn int<T: FromStr>() -> T {
	let mut input = String::new();
	stdin().read_line(&mut input).unwrap();
	input.trim().parse::<T>().ok().unwrap()
}
#[inline(always)]
fn int2<T, U>() -> (T, U) where
	T: FromStr,
	U: FromStr,
	T::Err: Debug,
	U::Err: Debug,{
	let mut input = String::new();
	stdin().read_line(&mut input).unwrap();

	let mut it = input.split_whitespace();
	(
		it.next().unwrap().parse::<T>().unwrap(),
		it.next().unwrap().parse::<U>().unwrap(),
	)
}
#[inline(always)]
fn array<T: FromStr,B:FromIterator<T>>() -> B {
	let mut input = String::new();
	stdin().read_line(&mut input).unwrap();
	input.trim().split_whitespace().map(|x| x.parse::<T>().ok().unwrap()).collect()
}
// endregion
#[inline(always)]
fn int3<T, U,V>() -> (T, U,V) where
	T: FromStr,
	U: FromStr,
	V: FromStr,
	T::Err: Debug,
	U::Err: Debug,
	V::Err: Debug,{
	let mut input = String::new();
	stdin().read_line(&mut input).unwrap();

	let mut it = input.split_whitespace();
	(
		it.next().unwrap().parse::<T>().unwrap(),
		it.next().unwrap().parse::<U>().unwrap(),
		it.next().unwrap().parse::<V>().unwrap(),
	)
}



#[inline(always)]
fn int4<T, U,V,W>() -> (T, U,V,W) where
	T: FromStr,
	U: FromStr,
	V: FromStr,
	W: FromStr,
	T::Err: Debug,
	U::Err: Debug,
	V::Err: Debug,
	W::Err: Debug,
{
	let mut input = String::new();
	stdin().read_line(&mut input).unwrap();

	let mut it = input.split_whitespace();
	(
		it.next().unwrap().parse::<T>().unwrap(),
		it.next().unwrap().parse::<U>().unwrap(),
		it.next().unwrap().parse::<V>().unwrap(),
		it.next().unwrap().parse::<W>().unwrap(),
	)
}


// region Disjoint Set Union
#[derive(Clone)]
struct DisjointSetUnion {
	/// parent[i] = parent of node i; if parent[i] == i, then i is a root.
	parent: Vec<usize>,
	/// size[i] = number of elements in the set rooted at i (only valid when i is a root).
	size: Vec<usize>,
	/// Current number of disjoint sets remaining.
	num_sets: usize,
}
impl DisjointSetUnion {
	/// Creates n singleton sets, each element its own parent with size 1.
	#[inline]
	fn new(n: usize) -> Self {
		DisjointSetUnion {
			parent: (0..n).collect(),
			size: vec![1; n],
			num_sets: n,
		}
	}
	/// Finds the root of x, applying full path compression to flatten the tree as it walks up.
	#[inline]
	fn find(&mut self, mut x: usize) -> usize {

		let mut root = x;
		while self.parent[root] != root {
			root = self.parent[root];
		}
		while self.parent[x] != root {
			let next = self.parent[x];
			self.parent[x] = root;
			x = next;
		}
		root
	}
	/// Merges the sets containing x and y; returns false if already merged.  
	/// `on_union(new_parent, old_parent)` lets the caller migrate custom per-set
	/// data (max, min, sum, etc.) at the moment of merge — passed per-call,
	#[inline]
	fn union(&mut self, x: usize, y: usize, mut on_union: impl FnMut(usize, usize)) -> bool {
		let mut rx = self.find(x);
		let mut ry = self.find(y);
		if rx == ry {
			return false;
		}
		if self.size[rx] < self.size[ry] {
			std::mem::swap(&mut rx, &mut ry);
		}
		on_union(rx, ry); // old root's data still intact here
		self.parent[ry] = rx;
		self.size[rx] += self.size[ry];
		self.num_sets -= 1;
		true
	}
	#[inline]
	fn same_set(&mut self, x: usize, y: usize) -> bool {
		self.find(x) == self.find(y)
	}
	#[inline]
	fn get_set_size(&mut self, x: usize) -> usize {
		let root = self.find(x);
		self.size[root]
	}
	#[inline]
	fn count_sets(&self) -> usize {
		self.num_sets
	}
}
// endregion

fn solve() {
	let t : usize = int();
	for _ in 0..t {
		let n : usize=  int();
		let ans = if n==3{"101".to_string()}else {
			match (n / 3, n % 3) {
				(0, 1) => "1".to_string(),
				(0, 2) => "11".to_string(),
				(x, 0) => {
					if x % 2 == 0 {
						format!("{}1{}1{}", "0".repeat(x), "0".repeat(x - 1), "0".repeat(x - 1))
					} else {
						format!("01{}1{}1{}", "0".repeat(x - 1), "0".repeat(x - 2), "0".repeat(x - 1))
					}
				},
				(x, 1) => {
					if x % 2 == 0 {
						format!("{}1{}1{}", "0".repeat(x), "0".repeat(x-1), "0".repeat(x))
					} else {
						format!("{}1{}1{}", "0".repeat(x), "0".repeat(x), "0".repeat(x-1))
					}
				},
				(x, 2) => {
					if x % 2 == 0 {
						format!("1{}1{}1{}", "0".repeat(x), "0".repeat(x - 1), "0".repeat(x))
					} else {
						format!("1{}1{}1{}", "0".repeat(x), "0".repeat(x), "0".repeat(x - 1))
					}
				}

				_ => {"".to_string()}
			}
		};
		print!("{ans}\n");
	}	
	
}
