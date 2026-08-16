//! Deterministic linear conjunction analysis with Gaussian and Monte Carlo reference estimates.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha20Rng;
use serde::{Deserialize, Serialize};
use thiserror::Error;

const MAX_HORIZON_SECONDS: f64 = 7.0 * 24.0 * 3600.0;
const MAX_MONTE_CARLO_SAMPLES: usize = 1_000_000;

/// Three-dimensional finite vector.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Vec3 {
    /// X component.
    pub x: f64,
    /// Y component.
    pub y: f64,
    /// Z component.
    pub z: f64,
}

impl Vec3 {
    /// Creates a finite vector.
    pub fn new(x: f64, y: f64, z: f64) -> Result<Self, OrbitError> {
        if [x, y, z].into_iter().all(f64::is_finite) { Ok(Self { x, y, z }) } else { Err(OrbitError::NonFinite) }
    }
    fn subtract(self, other: Self) -> Self { Self { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z } }
    fn add_scaled(self, velocity: Self, seconds: f64) -> Self { Self { x: self.x + velocity.x * seconds, y: self.y + velocity.y * seconds, z: self.z + velocity.z * seconds } }
    fn dot(self, other: Self) -> f64 { self.x * other.x + self.y * other.y + self.z * other.z }
    fn norm(self) -> f64 { self.dot(self).sqrt() }
}

/// Cartesian state in SI units.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StateVector {
    /// Position in metres.
    pub position_m: Vec3,
    /// Velocity in metres per second.
    pub velocity_mps: Vec3,
}

/// Validated input for a bounded linear reference analysis.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ConjunctionInput {
    /// Primary object state.
    pub primary: StateVector,
    /// Secondary object state.
    pub secondary: StateVector,
    /// Search horizon.
    pub horizon_seconds: f64,
    /// Combined hard-body radius.
    pub hard_body_radius_m: f64,
    /// Isotropic relative one-sigma uncertainty used by the reference estimators.
    pub combined_sigma_m: f64,
    /// Number of Monte Carlo samples.
    pub monte_carlo_samples: usize,
    /// Deterministic seed.
    pub seed: u64,
}

impl ConjunctionInput {
    /// Safe synthetic example.
    #[must_use]
    pub fn example() -> Self {
        Self {
            primary: StateVector { position_m: Vec3 { x: 0.0, y: 0.0, z: 0.0 }, velocity_mps: Vec3 { x: 0.0, y: 0.0, z: 0.0 } },
            secondary: StateVector { position_m: Vec3 { x: 100.0, y: 10.0, z: 0.0 }, velocity_mps: Vec3 { x: -10.0, y: 0.0, z: 0.0 } },
            horizon_seconds: 20.0, hard_body_radius_m: 2.0, combined_sigma_m: 5.0, monte_carlo_samples: 100_000, seed: 7,
        }
    }
}

/// Analysis failures.
#[derive(Debug, Error, PartialEq)]
pub enum OrbitError {
    /// A numeric value is not finite.
    #[error("all numeric values must be finite")]
    NonFinite,
    /// Bounds or physical scales are invalid.
    #[error("invalid conjunction parameters: {0}")]
    Invalid(String),
}

/// Traceable reference result.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ConjunctionReport {
    /// Time of closest approach in seconds from the input epoch.
    pub time_of_closest_approach_s: f64,
    /// Nominal miss distance.
    pub miss_distance_m: f64,
    /// Isotropic Gaussian approximation.
    pub gaussian_collision_probability: f64,
    /// Seeded Monte Carlo estimate.
    pub monte_carlo_collision_probability: f64,
    /// Samples used.
    pub monte_carlo_samples: usize,
    /// Seed used.
    pub seed: u64,
    /// Method caveat.
    pub caveat: &'static str,
}

/// Performs bounded constant-velocity analysis.
pub fn analyze_conjunction(input: &ConjunctionInput) -> Result<ConjunctionReport, OrbitError> {
    validate(input)?;
    let relative_position = input.secondary.position_m.subtract(input.primary.position_m);
    let relative_velocity = input.secondary.velocity_mps.subtract(input.primary.velocity_mps);
    let speed_squared = relative_velocity.dot(relative_velocity);
    let unconstrained_time = if speed_squared > f64::EPSILON { -relative_position.dot(relative_velocity) / speed_squared } else { 0.0 };
    let time = unconstrained_time.clamp(0.0, input.horizon_seconds);
    let closest = relative_position.add_scaled(relative_velocity, time);
    let miss_distance = closest.norm();
    let sigma_squared = input.combined_sigma_m.powi(2);
    let gaussian = ((input.hard_body_radius_m.powi(2) / (2.0 * sigma_squared)) * (-miss_distance.powi(2) / (2.0 * sigma_squared)).exp()).clamp(0.0, 1.0);
    let monte_carlo = monte_carlo_probability(closest, input.combined_sigma_m, input.hard_body_radius_m, input.monte_carlo_samples, input.seed);
    Ok(ConjunctionReport {
        time_of_closest_approach_s: time,
        miss_distance_m: miss_distance,
        gaussian_collision_probability: gaussian,
        monte_carlo_collision_probability: monte_carlo,
        monte_carlo_samples: input.monte_carlo_samples,
        seed: input.seed,
        caveat: "linear isotropic reference model; not certified for operational collision avoidance",
    })
}

fn validate(input: &ConjunctionInput) -> Result<(), OrbitError> {
    let values = [
        input.horizon_seconds,
        input.hard_body_radius_m,
        input.combined_sigma_m,
        input.primary.position_m.x,
        input.primary.position_m.y,
        input.primary.position_m.z,
        input.primary.velocity_mps.x,
        input.primary.velocity_mps.y,
        input.primary.velocity_mps.z,
        input.secondary.position_m.x,
        input.secondary.position_m.y,
        input.secondary.position_m.z,
        input.secondary.velocity_mps.x,
        input.secondary.velocity_mps.y,
        input.secondary.velocity_mps.z,
    ];
    if values.into_iter().any(|value| !value.is_finite()) { return Err(OrbitError::NonFinite); }
    if !(0.0..=MAX_HORIZON_SECONDS).contains(&input.horizon_seconds) { return Err(OrbitError::Invalid("horizon is outside supported bounds".to_owned())); }
    if input.hard_body_radius_m <= 0.0 || input.combined_sigma_m <= 0.0 { return Err(OrbitError::Invalid("radius and sigma must be positive".to_owned())); }
    if !(1..=MAX_MONTE_CARLO_SAMPLES).contains(&input.monte_carlo_samples) { return Err(OrbitError::Invalid("Monte Carlo sample count is outside supported bounds".to_owned())); }
    Ok(())
}

fn monte_carlo_probability(mean: Vec3, sigma: f64, radius: f64, samples: usize, seed: u64) -> f64 {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let mut collisions = 0_usize;
    for _ in 0..samples {
        let sampled = Vec3 {
            x: mean.x + sigma * standard_normal(&mut rng),
            y: mean.y + sigma * standard_normal(&mut rng),
            z: mean.z + sigma * standard_normal(&mut rng),
        };
        if sampled.norm() <= radius { collisions += 1; }
    }
    collisions as f64 / samples as f64
}

fn standard_normal(rng: &mut ChaCha20Rng) -> f64 {
    let u1 = rng.random::<f64>().clamp(f64::MIN_POSITIVE, 1.0 - f64::EPSILON);
    let u2 = rng.random::<f64>();
    (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}
