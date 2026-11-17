// series analytics, no deps
use serde::Serialize;

pub fn mean(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.iter().sum::<f64>() / values.len() as f64
}

pub fn stdev(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    let center = mean(values);
    let total: f64 = values.iter().map(|value| (value - center).powi(2)).sum();
    (total / (values.len() - 1) as f64).sqrt()
}

pub fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        sorted[middle]
    } else {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    }
}

// robust sigma from MAD
pub fn robust_sigma(values: &[f64]) -> f64 {
    let center = median(values);
    let deviations: Vec<f64> = values.iter().map(|value| (value - center).abs()).collect();
    1.4826 * median(&deviations)
}

// slope per step, least squares
pub fn slope(values: &[f64]) -> f64 {
    let count = values.len();
    if count < 2 {
        return 0.0;
    }
    let mean_x = (count - 1) as f64 / 2.0;
    let mean_y = mean(values);
    let mut top = 0.0;
    let mut bottom = 0.0;
    for (index, value) in values.iter().enumerate() {
        let dx = index as f64 - mean_x;
        top += dx * (value - mean_y);
        bottom += dx * dx;
    }
    if bottom == 0.0 {
        0.0
    } else {
        top / bottom
    }
}

// slope, intercept, slope error
pub fn linear_fit(values: &[f64]) -> (f64, f64, f64) {
    let count = values.len();
    if count < 3 {
        return (0.0, mean(values), f64::MAX);
    }
    let line_slope = slope(values);
    let mean_x = (count - 1) as f64 / 2.0;
    let intercept = mean(values) - line_slope * mean_x;
    let mut residual = 0.0;
    let mut spread = 0.0;
    for (index, value) in values.iter().enumerate() {
        let fitted = intercept + line_slope * index as f64;
        residual += (value - fitted).powi(2);
        spread += (index as f64 - mean_x).powi(2);
    }
    let error = (residual / (count - 2) as f64).sqrt() / spread.sqrt();
    (line_slope, intercept, error)
}

// spikes off the smooth curve
pub fn robust_anomalies(values: &[f64], limit: f64) -> Vec<usize> {
    let count = values.len();
    if count < 12 {
        return Vec::new();
    }
    // against four neighbors
    let mut residuals = vec![0.0; count];
    for index in 2..count - 2 {
        let around = [values[index - 2], values[index - 1], values[index + 1], values[index + 2]];
        residuals[index] = values[index] - median(&around);
    }
    let inner = &residuals[2..count - 2];
    let sigma = robust_sigma(inner).max(1e-6 * (1.0 + median(values).abs()));
    let mut found = Vec::new();
    for index in 2..count - 2 {
        if residuals[index].abs() > limit * sigma {
            found.push(index);
        }
    }
    found
}

// sudden level step
// weak steps hide in big cycles
pub fn detect_shift(values: &[f64], limit: f64) -> Option<usize> {
    let half = 5usize;
    if values.len() < 30 {
        return None;
    }
    let mut steps = Vec::new();
    for index in half..=values.len() - half {
        let before = median(&values[index - half..index]);
        let after = median(&values[index..index + half]);
        steps.push(after - before);
    }
    let center = median(&steps);
    let sigma = robust_sigma(&steps).max(1e-6 * (1.0 + median(values).abs()));
    let mut best: Option<(usize, f64)> = None;
    for (offset, step) in steps.iter().enumerate() {
        let score = (step - center).abs() / sigma;
        if score > limit && best.map(|item| score > item.1).unwrap_or(true) {
            best = Some((offset + half, score));
        }
    }
    best.map(|item| item.0)
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Forecast {
    pub forecast: Vec<f64>,
    pub low: Vec<f64>,
    pub high: Vec<f64>,
    pub sigma: f64,
    pub alpha: f64,
    pub beta: f64,
    // slope per step
    pub trend: f64,
}

// Holt linear, grid search
pub fn holt_forecast(values: &[f64], horizon: usize) -> Option<Forecast> {
    if values.len() < 10 || horizon == 0 {
        return None;
    }
    let grid = [0.1, 0.2, 0.3, 0.5, 0.7, 0.9];
    let mut best: Option<(f64, f64, f64, f64, f64, f64)> = None;
    for alpha in grid {
        for beta in [0.05, 0.1, 0.2, 0.3] {
            let (level, trend, error) = run_holt(values, alpha, beta);
            let better = match &best {
                Some(current) => error < current.0,
                None => true,
            };
            if better {
                best = Some((error, alpha, beta, level, trend, error));
            }
        }
    }
    let (error, alpha, beta, level, trend, _) = best?;
    let sigma = (error / (values.len() - 2) as f64).sqrt();
    let z = 1.2816;
    let mut forecast = Vec::new();
    let mut low = Vec::new();
    let mut high = Vec::new();
    for step in 1..=horizon {
        let point = level + trend * step as f64;
        let width = z * sigma * (step as f64).sqrt();
        forecast.push(point);
        low.push(point - width);
        high.push(point + width);
    }
    Some(Forecast { forecast, low, high, sigma, alpha, beta, trend })
}

// returns level, trend, sse
fn run_holt(values: &[f64], alpha: f64, beta: f64) -> (f64, f64, f64) {
    let mut level = values[0];
    let mut trend = values[1] - values[0];
    let mut error = 0.0;
    for value in values.iter().skip(1) {
        let guess = level + trend;
        error += (value - guess).powi(2);
        let next_level = alpha * value + (1.0 - alpha) * guess;
        trend = beta * (next_level - level) + (1.0 - beta) * trend;
        level = next_level;
    }
    (level, trend, error)
}

// steps until a limit is crossed
pub fn steps_to_limit(level: f64, trend: f64, min: Option<f64>, max: Option<f64>) -> Option<f64> {
    if trend > 0.0 {
        if let Some(limit) = max {
            if level < limit {
                return Some((limit - level) / trend);
            }
        }
    }
    if trend < 0.0 {
        if let Some(limit) = min {
            if level > limit {
                return Some((limit - level) / trend);
            }
        }
    }
    None
}

#[derive(Debug, Clone, Serialize)]
pub struct SeriesReport {
    pub points: usize,
    pub mean: f64,
    pub sigma: f64,
    pub last: f64,
    pub trend_per_step: f64,
    pub trend_t: f64,
    pub drifting: bool,
    pub anomaly_count: usize,
    pub recent_anomalies: usize,
    pub shift_index: Option<usize>,
    pub steps_to_limit: Option<f64>,
    pub score: f64,
}

// points in the trend fit
const TREND_WINDOW: usize = 60;
// points counted as recent
const RECENT: usize = 40;
// drift needs this t value
const DRIFT_T: f64 = 8.0;

// full report for one series
pub fn report(values: &[f64], min: Option<f64>, max: Option<f64>, watch_steps: f64) -> Option<SeriesReport> {
    if values.len() < 20 {
        return None;
    }
    let count = values.len();
    let anomalies = robust_anomalies(values, 4.0);
    let cut = count.saturating_sub(RECENT);
    let recent_anomalies = anomalies.iter().filter(|index| **index >= cut).count();
    let shift_index = detect_shift(values, 6.0);

    // line over recent points
    let window = &values[count.saturating_sub(TREND_WINDOW)..];
    let (line_slope, intercept, error) = linear_fit(window);
    let trend_t = if error > 0.0 { line_slope / error } else { 0.0 };
    let drifting = trend_t.abs() > DRIFT_T;
    let level = intercept + line_slope * (window.len() - 1) as f64;
    let eta = if drifting { steps_to_limit(level, line_slope, min, max) } else { None };
    let score = health_score(recent_anomalies, shift_index, count, drifting, eta, watch_steps);
    Some(SeriesReport {
        points: count,
        mean: mean(values),
        sigma: stdev(values),
        last: values[count - 1],
        trend_per_step: line_slope,
        trend_t,
        drifting,
        anomaly_count: anomalies.len(),
        recent_anomalies,
        shift_index,
        steps_to_limit: eta,
        score,
    })
}

// heuristic, not probability
pub fn health_score(
    recent_anomalies: usize,
    shift_index: Option<usize>,
    length: usize,
    drifting: bool,
    eta_steps: Option<f64>,
    watch_steps: f64,
) -> f64 {
    let mut score = 100.0;
    // spikes: 10 each, cap 50
    score -= (recent_anomalies as f64 * 10.0).min(50.0);
    // shift in last 60 steps
    if let Some(index) = shift_index {
        if index + 60 >= length {
            score -= 25.0;
        }
    }
    if drifting {
        score -= 25.0;
    }
    // closing in on a limit
    if let Some(steps) = eta_steps {
        if steps < watch_steps {
            score -= 40.0 * (1.0 - steps / watch_steps);
        }
    }
    score.clamp(0.0, 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(length: usize) -> Vec<f64> {
        (0..length)
            .map(|index| 50.0 + 2.0 * (index as f64 * 0.4).sin() + 0.3 * ((index * 7) % 5) as f64)
            .collect()
    }

    #[test]
    fn basic_stats() {
        let values = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(mean(&values), 2.5);
        assert_eq!(median(&values), 2.5);
        assert!((stdev(&values) - 1.2909944).abs() < 1e-6);
    }

    #[test]
    fn slope_matches_line() {
        let values: Vec<f64> = (0..20).map(|index| 3.0 + 0.5 * index as f64).collect();
        assert!((slope(&values) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn spike_is_found() {
        let mut values = wave(100);
        values[80] += 30.0;
        let found = robust_anomalies(&values, 4.0);
        assert_eq!(found, vec![80]);
    }

    #[test]
    fn clean_wave_has_no_spike() {
        assert!(robust_anomalies(&wave(120), 4.0).is_empty());
    }

    // slow and small cycle
    fn gentle(length: usize) -> Vec<f64> {
        (0..length)
            .map(|index| 50.0 + 0.5 * (index as f64 * 0.2).sin() + 0.1 * ((index * 7) % 5) as f64)
            .collect()
    }

    #[test]
    fn level_shift_is_found() {
        let mut values = gentle(150);
        for value in values.iter_mut().skip(100) {
            *value += 3.0;
        }
        let found = detect_shift(&values, 6.0).expect("shift");
        assert!(found >= 97 && found <= 103, "found at {}", found);
    }

    #[test]
    fn no_shift_on_stable_series() {
        assert!(detect_shift(&gentle(150), 6.0).is_none());
        assert!(detect_shift(&wave(150), 6.0).is_none());
    }

    #[test]
    fn spike_is_not_a_shift() {
        let mut values = wave(150);
        values[90] += 30.0;
        assert!(detect_shift(&values, 6.0).is_none());
    }

    #[test]
    fn fit_gives_slope_and_error() {
        let values: Vec<f64> = (0..40).map(|index| 5.0 + 0.2 * index as f64).collect();
        let (line_slope, intercept, error) = linear_fit(&values);
        assert!((line_slope - 0.2).abs() < 1e-9);
        assert!((intercept - 5.0).abs() < 1e-9);
        assert!(error < 1e-9);
    }

    #[test]
    fn holt_follows_trend() {
        let values: Vec<f64> = (0..60).map(|index| 10.0 + 0.5 * index as f64).collect();
        let fit = holt_forecast(&values, 10).expect("fit");
        // next point should be 40.0
        assert!((fit.forecast[0] - 40.0).abs() < 0.5, "got {}", fit.forecast[0]);
        assert!((fit.trend - 0.5).abs() < 0.05);
        assert!(fit.low[9] <= fit.forecast[9] && fit.forecast[9] <= fit.high[9]);
    }

    #[test]
    fn holt_needs_enough_points() {
        assert!(holt_forecast(&[1.0, 2.0, 3.0], 5).is_none());
    }

    #[test]
    fn eta_for_rising_series() {
        let eta = steps_to_limit(80.0, 0.5, None, Some(100.0)).expect("eta");
        assert!((eta - 40.0).abs() < 1e-9);
        assert!(steps_to_limit(80.0, -0.5, None, Some(100.0)).is_none());
        assert!(steps_to_limit(120.0, 0.5, None, Some(100.0)).is_none());
    }

    #[test]
    fn eta_for_falling_series() {
        let eta = steps_to_limit(10.0, -0.25, Some(5.0), None).expect("eta");
        assert!((eta - 20.0).abs() < 1e-9);
    }

    #[test]
    fn score_drops_with_trouble() {
        let calm = health_score(0, None, 200, false, None, 450.0);
        let spiky = health_score(4, None, 200, false, None, 450.0);
        let near_limit = health_score(0, None, 200, true, Some(10.0), 450.0);
        assert_eq!(calm, 100.0);
        assert!(spiky <= 60.0);
        assert!(near_limit < 40.0);
    }

    #[test]
    fn report_flags_drift_toward_limit() {
        let values: Vec<f64> = (0..200)
            .map(|index| 60.0 + 0.1 * index as f64 + 0.4 * ((index * 7) % 5) as f64)
            .collect();
        let item = report(&values, None, Some(85.0), 450.0).expect("report");
        assert!(item.drifting);
        let eta = item.steps_to_limit.expect("eta");
        // limit about 50 steps away
        assert!(eta > 35.0 && eta < 70.0, "eta {}", eta);
        assert!(item.score < 50.0, "score {}", item.score);
    }

    #[test]
    fn report_needs_twenty_points() {
        assert!(report(&[1.0; 10], None, None, 450.0).is_none());
    }

    #[test]
    fn calm_wave_scores_full() {
        let item = report(&wave(200), Some(0.0), Some(100.0), 450.0).expect("report");
        assert!(!item.drifting, "t {}", item.trend_t);
        assert_eq!(item.score, 100.0);
    }
}
