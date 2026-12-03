//! Statistical analysis of discrete probability distributions.

fn validate(outcomes: &[f64], probabilities: &[f64]) -> bool {
    !outcomes.is_empty()
        && outcomes.len() == probabilities.len()
        && outcomes.iter().all(|x| x.is_finite())
        && probabilities.iter().all(|p| p.is_finite() && *p >= 0.0)
        && (probabilities.iter().sum::<f64>() - 1.0).abs() < 1e-9
}

/// Calculates the expected value of a discrete distribution.
pub fn expected_value(
    outcomes: &[f64],
    probabilities: &[f64],
) -> Option<f64> {
    if !validate(outcomes, probabilities) {
        return None;
    }

    Some(
        outcomes.iter()
            .zip(probabilities)
            .map(|(x, p)| x * p)
            .sum()
    )
}

/// Calculates the population variance.
pub fn variance(
    outcomes: &[f64],
    probabilities: &[f64],
) -> Option<f64> {
    let mean = expected_value(outcomes, probabilities)?;

    Some(
        outcomes.iter()
            .zip(probabilities)
            .map(|(x, p)| p * (x - mean).powi(2))
            .sum()
    )
}

/// Calculates theoretical return as a percentage of the stake.
pub fn theoretical_rtp(
    outcomes: &[f64],
    probabilities: &[f64],
    stake: f64,
) -> Option<f64> {
    if !stake.is_finite() || stake <= 0.0 {
        return None;
    }

    Some(expected_value(outcomes, probabilities)? / stake * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_expected_value() {
        let result = expected_value(&[0.0, 2.0], &[0.5, 0.5]);
        assert_eq!(result, Some(1.0));
    }

    #[test]
    fn test_variance() {
        assert_eq!(
            variance(&[0.0, 2.0], &[0.5, 0.5]),
            Some(1.0)
        );
    }

    #[test]
    fn test_rtp() {
        let result = theoretical_rtp(
            &[0.0, 2.0], &[0.52, 0.48], 1.0
        ).unwrap();

        assert!((result - 96.0).abs() < 1e-9);
    }

    #[test]
    fn test_invalid_probabilities() {
        assert_eq!(
            expected_value(&[0.0, 2.0], &[0.5, 0.8]),
            None
        );
    }
}
