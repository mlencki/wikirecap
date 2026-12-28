/// How similarly two series of daily views rise and fall: Pearson's correlation, from -1 to 1.
/// A series that never changes is similar to nothing.
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "daily views are far below 2^52")]
pub fn correlation(a: &[u64], b: &[u64]) -> f64 {
    let days = a.len().min(b.len());
    let mean = |views: &[u64]| views[..days].iter().sum::<u64>() as f64 / days as f64;
    let (mean_a, mean_b) = (mean(a), mean(b));
    let (mut both, mut only_a, mut only_b) = (0.0, 0.0, 0.0);
    for (&a, &b) in a.iter().zip(b) {
        let (a, b) = (a as f64 - mean_a, b as f64 - mean_b);
        both += a * b;
        only_a += a * a;
        only_b += b * b;
    }
    let scale = f64::sqrt(only_a * only_b);
    if scale > 0.0 { both / scale } else { 0.0 }
}

/// The best correlation when one series may run up to `max_shift` days ahead of the other. Never below 0.
#[must_use]
pub fn shifted_correlation(a: &[u64], b: &[u64], max_shift: usize) -> f64 {
    let mut best = 0.0_f64;
    for shift in 0..=max_shift.min(a.len()).min(b.len()) {
        best = best.max(correlation(&a[shift..], b)).max(correlation(a, &b[shift..]));
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-9, "{actual} is not {expected}");
    }

    #[test]
    fn compares_the_shape_and_not_the_size() {
        assert_close(correlation(&[1, 5, 1], &[100, 500, 100]), 1.0);
        assert_close(correlation(&[1, 2, 3], &[3, 2, 1]), -1.0);
        assert_close(correlation(&[1, 2, 3, 4], &[1, 3, 2, 4]), 0.8);
    }

    #[test]
    fn a_flat_or_empty_series_is_similar_to_nothing() {
        assert_close(correlation(&[7, 7, 7], &[1, 5, 1]), 0.0);
        assert_close(correlation(&[], &[]), 0.0);
    }

    #[test]
    fn news_may_reach_a_related_story_a_little_later() {
        let first = [1, 9, 1, 1, 1, 1];
        let two_days_later = [1, 1, 1, 9, 1, 1];
        assert_close(shifted_correlation(&first, &two_days_later, 2), 1.0);
        assert_close(shifted_correlation(&two_days_later, &first, 2), 1.0);
        assert!(shifted_correlation(&first, &two_days_later, 1) < 0.5);
        assert_close(shifted_correlation(&[1, 2, 3], &[3, 2, 1], 0), 0.0);
        assert_close(shifted_correlation(&[1, 2], &[1, 2], 5), 1.0);
    }
}
