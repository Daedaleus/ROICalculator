//! Mean and spread of several values.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Statistics {
    pub count: usize,
    pub mean: f64,
    /// Standard deviation of a sample; needs two values.
    pub deviation: Option<f64>,
}

impl Statistics {
    /// `None` without values.
    pub fn of(values: &[f64]) -> Option<Self> {
        let count = values.len();
        if count == 0 {
            return None;
        }
        let mean = values.iter().sum::<f64>() / count as f64;
        let squares: f64 = values.iter().map(|value| (value - mean).powi(2)).sum();
        Some(Self {
            count,
            mean,
            deviation: (count > 1).then(|| (squares / (count - 1) as f64).sqrt()),
        })
    }

    /// Standard error of the mean.
    pub fn error(&self) -> Option<f64> {
        self.deviation.map(|sd| sd / (self.count as f64).sqrt())
    }
}

#[cfg(test)]
#[path = "../tests/statistics.rs"]
mod tests;
