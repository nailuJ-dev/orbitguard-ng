#![allow(clippy::unwrap_used)]

use orbitguard_core::{analyze_conjunction, ConjunctionInput, StateVector, Vec3};

#[test]
fn closest_approach_is_computed_for_linear_motion() {
    let report = analyze_conjunction(&ConjunctionInput {
        primary: StateVector { position_m: Vec3::new(0.0, 0.0, 0.0).unwrap(), velocity_mps: Vec3::new(0.0, 0.0, 0.0).unwrap() },
        secondary: StateVector { position_m: Vec3::new(100.0, 10.0, 0.0).unwrap(), velocity_mps: Vec3::new(-10.0, 0.0, 0.0).unwrap() },
        horizon_seconds: 20.0,
        hard_body_radius_m: 2.0,
        combined_sigma_m: 5.0,
        monte_carlo_samples: 10_000,
        seed: 7,
    }).unwrap();
    assert!((report.time_of_closest_approach_s - 10.0).abs() < 1e-9);
    assert!((report.miss_distance_m - 10.0).abs() < 1e-9);
}

#[test]
fn invalid_uncertainty_is_rejected() {
    let mut input = ConjunctionInput::example();
    input.combined_sigma_m = 0.0;
    assert!(analyze_conjunction(&input).is_err());
}

#[test]
fn excessive_monte_carlo_work_is_rejected() {
    let mut input = ConjunctionInput::example();
    input.monte_carlo_samples = 1_000_001;
    assert!(analyze_conjunction(&input).is_err());
}
