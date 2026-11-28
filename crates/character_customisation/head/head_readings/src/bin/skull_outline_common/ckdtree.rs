//! scipy's cKDTree as the Python readings use it: the tree is built the way scipy builds it (median split, compact nodes, leaf size 16, with
//! the element order of libc++'s `std::nth_element` and `std::partition`) and a nearest-point query visits the nodes in scipy's order. The
//! readings measure surfaces that lie twice over one another, where several sampled points are the same distance from a query. scipy's
//! answer there is the first of them that its search reaches, so a different search gives a different, equally near, point.
#![allow(dead_code)]

const LEAF: usize = 16;

struct Node {
    start: usize,
    end: usize,
    split_dim: i64,
    split: f64,
    less: usize,
    greater: usize,
}

pub struct CkdTree {
    m: usize,
    data: Vec<f64>,
    pub indices: Vec<usize>,
    nodes: Vec<Node>,
    mins: Vec<f64>,
    maxes: Vec<f64>,
}

// ---- libc++'s algorithms on a slice of indices ----

fn sort3(a: &mut [usize], x: usize, y: usize, z: usize, lt: &impl Fn(usize, usize) -> bool) -> u32 {
    if !lt(a[y], a[x]) {
        if !lt(a[z], a[y]) {
            return 0;
        }
        a.swap(y, z);
        let mut r = 1;
        if lt(a[y], a[x]) {
            a.swap(x, y);
            r = 2;
        }
        return r;
    }
    if lt(a[z], a[y]) {
        a.swap(x, z);
        return 1;
    }
    a.swap(x, y);
    let mut r = 1;
    if lt(a[z], a[y]) {
        a.swap(y, z);
        r = 2;
    }
    r
}

fn selection_sort(a: &mut [usize], first: usize, last: usize, lt: &impl Fn(usize, usize) -> bool) {
    let lm1 = last - 1;
    let mut f = first;
    while f != lm1 {
        let mut i = f;
        let mut k = f + 1;
        while k < last {
            if lt(a[k], a[i]) {
                i = k;
            }
            k += 1;
        }
        if i != f {
            a.swap(f, i);
        }
        f += 1;
    }
}

/// `std::nth_element(a.begin(), a.begin() + nth, a.end(), lt)` of libc++.
fn nth_element(a: &mut [usize], nth: usize, lt: &impl Fn(usize, usize) -> bool) {
    let mut first = 0usize;
    let mut last = a.len();
    loop {
        if nth == last {
            return;
        }
        let len = last - first;
        match len {
            0 | 1 => return,
            2 => {
                last -= 1;
                if lt(a[last], a[first]) {
                    a.swap(first, last);
                }
                return;
            }
            3 => {
                sort3(a, first, first + 1, last - 1, lt);
                return;
            }
            _ => {}
        }
        if len <= 7 {
            selection_sort(a, first, last, lt);
            return;
        }
        let mut m = first + len / 2;
        let lm1 = last - 1;
        let mut n_swaps = sort3(a, first, m, lm1, lt);
        let mut i = first;
        let mut j = lm1;
        if !lt(a[i], a[m]) {
            // the guard for the downward moving j
            let guard = loop {
                j -= 1;
                if i == j {
                    break false;
                }
                if lt(a[j], a[m]) {
                    break true;
                }
            };
            if guard {
                a.swap(i, j);
                n_swaps += 1;
            } else {
                i += 1;
                j = last;
                j -= 1;
                if !lt(a[first], a[j]) {
                    loop {
                        if i == j {
                            return;
                        } else if lt(a[first], a[i]) {
                            a.swap(i, j);
                            n_swaps += 1;
                            i += 1;
                            break;
                        }
                        i += 1;
                    }
                }
                if i == j {
                    return;
                }
                loop {
                    while !lt(a[first], a[i]) {
                        i += 1;
                    }
                    loop {
                        j -= 1;
                        if !lt(a[first], a[j]) {
                            break;
                        }
                    }
                    if i >= j {
                        break;
                    }
                    a.swap(i, j);
                    n_swaps += 1;
                    i += 1;
                }
                if nth < i {
                    return;
                }
                first = i;
                continue;
            }
        }
        i += 1;
        if i < j {
            loop {
                while lt(a[i], a[m]) {
                    i += 1;
                }
                loop {
                    j -= 1;
                    if lt(a[j], a[m]) {
                        break;
                    }
                }
                if i >= j {
                    break;
                }
                a.swap(i, j);
                n_swaps += 1;
                if m == i {
                    m = j;
                }
                i += 1;
            }
        }
        if i != m && lt(a[m], a[i]) {
            a.swap(i, m);
            n_swaps += 1;
        }
        if nth == i {
            return;
        }
        if n_swaps == 0 {
            if nth < i {
                j = first;
                m = first;
                loop {
                    j += 1;
                    if j == i {
                        return;
                    }
                    if lt(a[j], a[m]) {
                        break;
                    }
                    m = j;
                }
            } else {
                j = i;
                m = i;
                loop {
                    j += 1;
                    if j == last {
                        return;
                    }
                    if lt(a[j], a[m]) {
                        break;
                    }
                    m = j;
                }
            }
        }
        if nth < i {
            last = i;
        } else {
            i += 1;
            first = i;
        }
    }
}

/// `std::partition` of libc++ for bidirectional iterators: the number of elements that satisfy `pred`, which come first.
fn partition(a: &mut [usize], pred: &impl Fn(usize) -> bool) -> usize {
    let mut first = 0usize;
    let mut last = a.len();
    loop {
        loop {
            if first == last {
                return first;
            }
            if !pred(a[first]) {
                break;
            }
            first += 1;
        }
        loop {
            last -= 1;
            if first == last {
                return first;
            }
            if pred(a[last]) {
                break;
            }
        }
        a.swap(first, last);
        first += 1;
    }
}

impl CkdTree {
    /// A tree over the points of `data`, `m` numbers per point.
    pub fn new(data: Vec<f64>, m: usize) -> CkdTree {
        let n = data.len() / m;
        let mut mins = vec![f64::INFINITY; m];
        let mut maxes = vec![f64::NEG_INFINITY; m];
        for p in data.chunks_exact(m) {
            for i in 0..m {
                mins[i] = mins[i].min(p[i]);
                maxes[i] = maxes[i].max(p[i]);
            }
        }
        let mut t = CkdTree { m, data, indices: (0..n).collect(), nodes: Vec::new(), mins, maxes };
        t.build(0, n);
        t
    }

    pub fn new3(pts: &[[f64; 3]]) -> CkdTree {
        CkdTree::new(pts.iter().flatten().copied().collect(), 3)
    }

    pub fn new2(pts: &[[f64; 2]]) -> CkdTree {
        CkdTree::new(pts.iter().flatten().copied().collect(), 2)
    }

    fn build(&mut self, start: usize, end: usize) -> usize {
        let m = self.m;
        let node_index = self.nodes.len();
        self.nodes.push(Node { start, end, split_dim: -1, split: 0.0, less: 0, greater: 0 });
        if end - start <= LEAF {
            return node_index;
        }
        let mut maxes = vec![f64::NEG_INFINITY; m];
        let mut mins = vec![f64::INFINITY; m];
        for &k in &self.indices[start..end] {
            for i in 0..m {
                let v = self.data[k * m + i];
                maxes[i] = if maxes[i] > v { maxes[i] } else { v };
                mins[i] = if mins[i] < v { mins[i] } else { v };
            }
        }
        let mut d = 0;
        let mut size = 0.0;
        for i in 0..m {
            if maxes[i] - mins[i] > size {
                d = i;
                size = maxes[i] - mins[i];
            }
        }
        if maxes[d] == mins[d] {
            return node_index;
        }
        let data = &self.data;
        let lt = |a: usize, b: usize| data[a * m + d] < data[b * m + d];
        let n_points = end - start;
        let mid = n_points / 2;
        nth_element(&mut self.indices[start..end], mid, &lt);
        let mut split = data[self.indices[start + mid] * m + d];
        let below = |s: f64| move |a: usize| data[a * m + d] < s;
        let mut p = start + partition(&mut self.indices[start..start + mid], &below(split));
        if p == start {
            let mut min_idx = self.indices[start];
            for &k in &self.indices[start + 1..end] {
                if data[k * m + d] < data[min_idx * m + d] {
                    min_idx = k;
                }
            }
            split = data[min_idx * m + d].next_up();
            p = start + partition(&mut self.indices[start..end], &below(split));
        }
        assert!(p != start && p != end, "cKDTree: all points equal on a split dimension");
        let less = self.build(start, p);
        let greater = self.build(p, end);
        let n = &mut self.nodes[node_index];
        n.less = less;
        n.greater = greater;
        n.split_dim = d as i64;
        n.split = split;
        node_index
    }

    /// The index of the point nearest to `x` and its squared distance, as `cKDTree.query(x)` finds it.
    pub fn nearest(&self, x: &[f64]) -> (usize, f64) {
        struct Ni {
            node: usize,
            side: [f64; 3],
            min_distance: f64,
        }
        let m = self.m;
        let mut arena: Vec<Ni> = Vec::new();
        let mut first = Ni { node: 0, side: [0.0; 3], min_distance: 0.0 };
        for (i, &xi) in x.iter().enumerate().take(m) {
            let s = xi - self.maxes[i];
            let t = self.mins[i] - xi;
            let sd = if s > 0.0 {
                s
            } else if t > 0.0 {
                t
            } else {
                0.0
            };
            let sd = sd * sd;
            first.min_distance += sd - first.side[i];
            first.side[i] = sd;
        }
        arena.push(first);
        let mut ni1 = 0usize;
        let mut q: Vec<(f64, usize)> = Vec::new();
        let mut ub = f64::INFINITY;
        let mut best = usize::MAX;
        loop {
            let node = &self.nodes[arena[ni1].node];
            if node.split_dim == -1 {
                for i in node.start..node.end {
                    let k = self.indices[i];
                    // scipy's squared distance is compiled with fused multiply-adds (`s += d * d`)
                    let mut r = 0.0;
                    for (c, &xc) in x.iter().enumerate().take(m) {
                        let d = self.data[k * m + c] - xc;
                        r = d.mul_add(d, r);
                    }
                    if r < ub {
                        best = k;
                        ub = r;
                    }
                }
                if q.is_empty() {
                    break;
                }
                ni1 = heap_pop(&mut q).1;
            } else {
                if arena[ni1].min_distance > ub {
                    break;
                }
                let sd = node.split_dim as usize;
                let (near, far, side) = if x[sd] < node.split { (node.less, node.greater, node.split - x[sd]) } else { (node.greater, node.less, x[sd] - node.split) };
                let side = side * side;
                let mut ni2 = Ni { node: far, side: arena[ni1].side, min_distance: arena[ni1].min_distance };
                ni2.min_distance += side - ni2.side[sd];
                ni2.side[sd] = side;
                arena[ni1].node = near;
                arena.push(ni2);
                let mut i2 = arena.len() - 1;
                if arena[ni1].min_distance > arena[i2].min_distance {
                    std::mem::swap(&mut ni1, &mut i2);
                }
                if arena[i2].min_distance <= ub {
                    heap_push(&mut q, (arena[i2].min_distance, i2));
                }
            }
        }
        (best, ub)
    }
}

fn heap_push(h: &mut Vec<(f64, usize)>, item: (f64, usize)) {
    h.push(item);
    let mut i = h.len() - 1;
    while i > 0 && h[i].0 < h[(i - 1) / 2].0 {
        h.swap(i, (i - 1) / 2);
        i = (i - 1) / 2;
    }
}

fn heap_pop(h: &mut Vec<(f64, usize)>) -> (f64, usize) {
    let top = h[0];
    let last = h.len() - 1;
    h[0] = h[last];
    h.pop();
    let nn = h.len();
    let (mut i, mut j, mut k) = (0, 1, 2);
    while (j < nn && h[i].0 > h[j].0) || (k < nn && h[i].0 > h[k].0) {
        let l = if k < nn && h[j].0 > h[k].0 { k } else { j };
        h.swap(l, i);
        i = l;
        j = 2 * i + 1;
        k = 2 * i + 2;
    }
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f64s(path: &str) -> Vec<f64> {
        std::fs::read(path).unwrap().as_chunks::<8>().0.iter().map(|c| f64::from_le_bytes(*c)).collect()
    }

    fn u64s(path: &str) -> Vec<usize> {
        std::fs::read(path).unwrap().as_chunks::<8>().0.iter().map(|c| u64::from_le_bytes(*c) as usize).collect()
    }

    /// Points, queries and scipy's tree order and answers, written by a Python script into the folder KD_DIR (the test is skipped without it).
    #[test]
    fn matches_scipy() {
        let Ok(dir) = std::env::var("KD_DIR") else { return };
        let m: usize = std::env::var("KD_M").map(|s| s.parse().unwrap()).unwrap_or(3);
        let pts = f64s(&format!("{dir}/points.f64"));
        let qs = f64s(&format!("{dir}/queries.f64"));
        let want_idx = u64s(&format!("{dir}/indices.i64"));
        let want_nn = u64s(&format!("{dir}/nearest.i64"));
        let t = CkdTree::new(pts, m);
        assert_eq!(t.indices, want_idx, "the order of the tree's indices");
        let mut wrong = 0;
        for (k, q) in qs.chunks_exact(m).enumerate() {
            if t.nearest(q).0 != want_nn[k] {
                wrong += 1;
            }
        }
        assert_eq!(wrong, 0, "queries answered differently from scipy");
    }
}
