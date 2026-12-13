const Z_95: f64 = 1.959_963_984_540_054;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Change {
    pub estimate: f64,
    pub low: f64,
    pub high: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Regression,
    Improvement,
    NoChange,
}

impl Change {
    pub fn verdict(&self, threshold: f64) -> Verdict {
        if self.low > 0.0 && self.estimate >= threshold {
            Verdict::Regression
        } else if self.high < 0.0 && self.estimate <= -threshold {
            Verdict::Improvement
        } else {
            Verdict::NoChange
        }
    }
}

pub fn compare(base: &[f64], head: &[f64]) -> Option<Change> {
    let (m, n) = (base.len(), head.len());
    let mn = (m * n) as f64;
    let rank = (mn / 2.0 - Z_95 * (mn * (m + n + 1) as f64 / 12.0).sqrt()).floor();
    if rank < 1.0 {
        return None;
    }
    let rank = rank as usize;

    let log_base: Vec<f64> = base.iter().map(|x| x.ln()).collect();
    let mut diffs: Vec<f64> = head
        .iter()
        .flat_map(|h| log_base.iter().map(move |b| h.ln() - b))
        .collect();
    diffs.sort_by(f64::total_cmp);

    Some(Change {
        estimate: median(&diffs).exp_m1(),
        low: diffs[rank - 1].exp_m1(),
        high: diffs[diffs.len() - rank].exp_m1(),
    })
}

pub fn median(sorted: &[f64]) -> f64 {
    let mid = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        (sorted[mid - 1] + sorted[mid]) / 2.0
    } else {
        sorted[mid]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SplitMix64(u64);

    impl SplitMix64 {
        fn uniform(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
        }

        fn log_normal_timings(&mut self, n: usize, median: f64, sigma: f64) -> Vec<f64> {
            (0..n)
                .map(|_| {
                    let (u1, u2) = (1.0 - self.uniform(), self.uniform());
                    let z = (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos();
                    median * (sigma * z).exp()
                })
                .collect()
        }
    }

    #[test]
    fn recovers_an_exact_shift() {
        let base = [1.0, 1.3, 0.9, 2.5, 1.1, 1.7];
        let head: Vec<f64> = base.iter().map(|x| x * 1.10).collect();
        let change = compare(&base, &head).unwrap();
        assert!((change.estimate - 0.10).abs() < 1e-9, "{change:?}");
        assert!(change.low <= change.estimate && change.estimate <= change.high);
    }

    #[test]
    fn refuses_too_few_samples() {
        assert!(compare(&[1.0; 3], &[1.0; 3]).is_none());
        assert!(compare(&[1.0; 4], &[1.0; 4]).is_some());
    }

    #[test]
    fn false_positive_rate_stays_near_alpha() {
        let mut rng = SplitMix64(42);
        let trials = 1000;
        let flagged = (0..trials)
            .filter(|_| {
                let base = rng.log_normal_timings(30, 1.0, 0.05);
                let head = rng.log_normal_timings(30, 1.0, 0.05);
                compare(&base, &head).unwrap().verdict(0.0) != Verdict::NoChange
            })
            .count();
        let rate = flagged as f64 / trials as f64;
        assert!(rate <= 0.07, "false positive rate {rate}");
    }

    #[test]
    fn detects_a_5_percent_regression_under_5_percent_noise() {
        let mut rng = SplitMix64(7);
        let trials = 500;
        let detected = (0..trials)
            .filter(|_| {
                let base = rng.log_normal_timings(30, 1.0, 0.05);
                let head = rng.log_normal_timings(30, 1.05, 0.05);
                compare(&base, &head).unwrap().verdict(0.02) == Verdict::Regression
            })
            .count();
        let power = detected as f64 / trials as f64;
        assert!(power >= 0.90, "detection rate {power}");
    }
}
