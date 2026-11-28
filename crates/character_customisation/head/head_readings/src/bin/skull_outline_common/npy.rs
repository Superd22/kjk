//! The few numpy routines whose rounding the outline readings follow, so that their sums come out the same as the Python scripts' sums.
#![allow(dead_code)]


/// The sum of the values as numpy adds them: in blocks of eight, with pairs of halves above 128 values.
pub fn sum(a: &[f64]) -> f64 {
    let n = a.len();
    if n < 8 {
        let mut s = 0.0;
        for x in a {
            s += x;
        }
        s
    } else if n <= 128 {
        let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
        let mut i = 8;
        while i < n - n % 8 {
            for j in 0..8 {
                r[j] += a[i + j];
            }
            i += 8;
        }
        let mut s = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
        while i < n {
            s += a[i];
            i += 1;
        }
        s
    } else {
        let mut half = n / 2;
        half -= half % 8;
        sum(&a[..half]) + sum(&a[half..])
    }
}

/// The mean of the values, NaN when there are none.
pub fn mean(a: &[f64]) -> f64 {
    sum(a) / a.len() as f64
}

/// The median of the values (the mean of the two middle values when there is an even number), NaN when there are none.
pub fn median(a: &[f64]) -> f64 {
    if a.is_empty() {
        return f64::NAN;
    }
    let mut s = a.to_vec();
    s.sort_by(|x, y| x.total_cmp(y));
    let n = s.len();
    if n % 2 == 1 {
        s[n / 2]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}

/// The length of a 3-vector.
pub fn norm3(v: [f64; 3]) -> f64 {
    ((v[0] * v[0] + v[1] * v[1]) + v[2] * v[2]).sqrt()
}

/// Runs `f` on every item on all the cores and returns the results in the items' order.
pub fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(items.len().max(1));
    let mut out: Vec<(usize, R)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= items.len() {
                            break mine;
                        }
                        mine.push((i, f(&items[i])));
                    }
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, r)| r).collect()
}

/// The mean of the finite-or-not values that are not NaN, NaN when there are none (`np.nanmean`).
pub fn nanmean(a: &[f64]) -> f64 {
    let v: Vec<f64> = a.iter().copied().filter(|x| !x.is_nan()).collect();
    mean(&v)
}

/// The median of the values that are not NaN, NaN when there are none (`np.nanmedian`).
pub fn nanmedian(a: &[f64]) -> f64 {
    let v: Vec<f64> = a.iter().copied().filter(|x| !x.is_nan()).collect();
    median(&v)
}

/// The population standard deviation of the values that are not NaN (`np.nanstd`).
pub fn nanstd(a: &[f64]) -> f64 {
    let v: Vec<f64> = a.iter().copied().filter(|x| !x.is_nan()).collect();
    let m = mean(&v);
    let d: Vec<f64> = v.iter().map(|x| (x - m) * (x - m)).collect();
    (sum(&d) / v.len() as f64).sqrt()
}

/// The percentile `q` (0 to 100) of the values with numpy's linear interpolation.
pub fn percentile(a: &[f64], q: f64) -> f64 {
    if a.is_empty() {
        return f64::NAN;
    }
    if a.iter().any(|x| x.is_nan()) {
        return f64::NAN;
    }
    let mut s = a.to_vec();
    s.sort_by(|x, y| x.total_cmp(y));
    let virtual_index = (s.len() - 1) as f64 * (q / 100.0);
    let prev = virtual_index.floor();
    let gamma = virtual_index - prev;
    let lo = s[prev as usize];
    let hi = s[(prev as usize + 1).min(s.len() - 1)];
    let diff = hi - lo;
    if gamma >= 0.5 {
        hi - diff * (1.0 - gamma)
    } else {
        lo + diff * gamma
    }
}

/// `np.round(x, decimals)`: scale, round half to even, scale back.
pub fn round_to(x: f64, decimals: i32) -> f64 {
    let f = 10f64.powi(decimals);
    (x * f).round_ties_even() / f
}

/// Python's `max(a, b)` of two floats: the second only when it is larger.
pub fn pymax(a: f64, b: f64) -> f64 {
    if b > a {
        b
    } else {
        a
    }
}
