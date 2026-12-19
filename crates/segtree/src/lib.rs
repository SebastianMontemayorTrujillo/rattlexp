//! A range-sum segment tree, in Rattle's Rust dialect (a `.rs` file).
//! This is ordinary Rust: overflow and bad indices panic, and Rattle proves
//! it memory safe with no contracts. It also compiles with plain rustc.

/// Point updates and half-open range sums, both O(log n).
/// Iterative bottom-up layout: leaves live in `tree[n..2n]`, node `i` sums `2i` and `2i+1`.
pub struct SegTree {
    n: usize,
    tree: Vec<i64>,
}

impl SegTree {
    pub fn new(values: &[i64]) -> SegTree {
        let n = values.len();
        let mut tree = vec![0; 2 * n];
        tree[n..].copy_from_slice(values);
        for i in (1..n).rev() {
            tree[i] = tree[2 * i] + tree[2 * i + 1];
        }
        SegTree { n, tree }
    }

    pub fn len(&self) -> usize {
        self.n
    }

    /// Sets element `i` to `value`.
    pub fn set(&mut self, i: usize, value: i64) {
        assert!(i < self.n, "index out of range");
        let mut i = i + self.n;
        self.tree[i] = value;
        while i > 1 {
            i /= 2;
            self.tree[i] = self.tree[2 * i] + self.tree[2 * i + 1];
        }
    }

    /// Sum of elements in `lo..hi`.
    pub fn sum(&self, lo: usize, hi: usize) -> i64 {
        assert!(lo <= hi && hi <= self.n, "range out of bounds");
        let (mut lo, mut hi) = (lo + self.n, hi + self.n);
        let mut total = 0;
        while lo < hi {
            if lo % 2 == 1 {
                total += self.tree[lo];
                lo += 1;
            }
            if hi % 2 == 1 {
                hi -= 1;
                total += self.tree[hi];
            }
            lo /= 2;
            hi /= 2;
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::SegTree;

    fn naive(v: &[i64], lo: usize, hi: usize) -> i64 {
        v[lo..hi].iter().sum()
    }

    #[test]
    fn matches_naive_sums_after_updates() {
        let mut v: Vec<i64> = vec![5, -3, 8, 0, 2, 7, -1];
        let mut t = SegTree::new(&v);
        for step in 0..20usize {
            let i = (step * 5) % v.len();
            let value = (step as i64) * 3 - 10;
            v[i] = value;
            t.set(i, value);
            for lo in 0..=v.len() {
                for hi in lo..=v.len() {
                    assert_eq!(t.sum(lo, hi), naive(&v, lo, hi));
                }
            }
        }
    }

    #[test]
    fn empty_tree() {
        let t = SegTree::new(&[]);
        assert_eq!(t.len(), 0);
        assert_eq!(t.sum(0, 0), 0);
    }

    #[test]
    #[should_panic]
    fn rejects_bad_range() {
        SegTree::new(&[1, 2, 3]).sum(2, 4);
    }
}
