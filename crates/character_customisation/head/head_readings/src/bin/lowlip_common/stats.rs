//! The numpy and Python behaviours the readings print with: medians, percentiles, `np.interp` and Python's float formatting.

pub fn median(v: &[f64]) -> f64 {
    if v.is_empty() || v.iter().any(|x| x.is_nan()) {
        return f64::NAN;
    }
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n % 2 == 1 {
        s[n / 2]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}

pub fn nanmedian(v: &[f64]) -> f64 {
    median(
        &v.iter()
            .copied()
            .filter(|x| !x.is_nan())
            .collect::<Vec<_>>(),
    )
}

/// `np.percentile` with its default linear interpolation.
pub fn percentile(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let at = q / 100.0 * (s.len() - 1) as f64;
    let lo = at.floor() as usize;
    let hi = (lo + 1).min(s.len() - 1);
    let t = at - lo as f64;
    let diff = s[hi] - s[lo];
    if t >= 0.5 {
        s[hi] - diff * (1.0 - t)
    } else {
        s[lo] + diff * t
    }
}

pub fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

pub fn nanmean(v: &[f64]) -> f64 {
    mean(
        &v.iter()
            .copied()
            .filter(|x| !x.is_nan())
            .collect::<Vec<_>>(),
    )
}

/// `np.nanstd` with no degrees of freedom removed.
pub fn nanstd(v: &[f64]) -> f64 {
    let ok: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    let m = mean(&ok);
    (ok.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / ok.len() as f64).sqrt()
}

/// `np.interp`. For an increasing xp it interpolates. For a decreasing xp, numpy does not sort or check it: every x above the last xp
/// gives the last fp, and any other x gives the first fp. Both cases are kept, since the readings call it with a decreasing xp.
pub fn np_interp(x: f64, xp: &[f64], fp: &[f64]) -> f64 {
    let n = xp.len();
    if x > xp[n - 1] {
        return fp[n - 1];
    }
    if x < xp[0] {
        return fp[0];
    }
    let j = xp.partition_point(|&v| v <= x) - 1;
    if j == n - 1 || xp[j] == x {
        return fp[j];
    }
    let slope = (fp[j + 1] - fp[j]) / (xp[j + 1] - xp[j]);
    slope * (x - xp[j]) + fp[j]
}

/// Python's `f"{x:.{prec}f}"`, which spells NaN as `nan`.
pub fn fixed(x: f64, prec: usize) -> String {
    if x.is_nan() {
        "nan".into()
    } else {
        format!("{x:.prec$}")
    }
}

/// Python's `f"{x:+.{prec}f}"`.
pub fn signed(x: f64, prec: usize) -> String {
    if x.is_nan() {
        "nan".into()
    } else {
        format!("{x:+.prec$}")
    }
}
