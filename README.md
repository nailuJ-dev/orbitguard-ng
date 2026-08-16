# OrbitGuard-NG

A traceable Rust reference engine for synthetic conjunction analysis. It computes closest approach
under constant relative velocity, an isotropic Gaussian approximation, and a seeded Monte Carlo
estimate. Inputs use explicit SI field names and are strictly bounded.

```bash
cargo test --workspace
cargo run -p orbitguard-cli -- demo
cargo run -p orbitguard-service
```

This release is an engineering scaffold, not an operational Space Situational Awareness product.
It omits high-fidelity force models, covariance transport, non-Gaussian moment reconstruction,
catalog ingestion, maneuver optimization, and certification.
