//! Reproducible measurement primitives independent of desktop and GPU support.
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Statistics {
    pub samples: usize,
    pub mean: f64,
    pub median: f64,
    pub variance: f64,
    pub ci95: [f64; 2],
    pub p95: Option<f64>,
    pub p99: Option<f64>,
    pub p999: Option<f64>,
}

pub fn summarize(times: &[f64]) -> Result<Statistics, String> {
    let n = times.len();
    if n < 2 || times.iter().any(|x| !x.is_finite() || *x <= 0.) {
        return Err("Need at least two finite positive durations".into());
    }
    let mut sample = times.to_vec();
    sample.sort_by(f64::total_cmp);
    let mean = sample.iter().sum::<f64>() / n as f64;
    let variance = sample.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64;
    // Two-sided Student t critical values. Round df down after 10.
    let t = match n - 1 {
        1..=10 => [
            12.707, 4.303, 3.183, 2.777, 2.571, 2.447, 2.365, 2.307, 2.263, 2.229,
        ][n - 2],
        11..=14 => 2.201,
        15..=19 => 2.132,
        20..=29 => 2.087,
        30..=59 => 2.043,
        _ => 2.001,
    };
    let half = t * (variance / n as f64).sqrt();
    let median = (sample[n / 2] + sample[(n - 1) / 2]) / 2.;
    let tail = |resolution: usize| (n >= resolution).then(|| sample[n - n / resolution - 1]);
    Ok(Statistics {
        samples: n,
        mean,
        median,
        variance,
        ci95: [mean - half, mean + half],
        p95: tail(20),
        p99: tail(100),
        p999: tail(1000),
    })
}
