# OrbitGuard-NG

[![CI](https://github.com/nailuJ-dev/orbitguard-ng/actions/workflows/ci.yml/badge.svg)](https://github.com/nailuJ-dev/orbitguard-ng/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)
![Domain](https://img.shields.io/badge/domain-space%20safety-5b6ee1)

**Traceable conjunction analysis with deterministic uncertainty estimation.**

OrbitGuard-NG is a Rust reference engine for evaluating close approaches between two objects under a bounded constant-velocity model. It computes time of closest approach, nominal miss distance, a Gaussian collision-probability approximation, and a seeded Monte Carlo estimate in one reproducible report.

The project is built around a principle that matters in safety-oriented numerical software: every result should be reproducible from explicit assumptions, bounded inputs, and a recorded random seed.

> **Design principle:** uncertainty should be inspectable, not hidden behind a single opaque risk number.

## Why this matters

Collision-risk tooling sits at the intersection of orbital dynamics, uncertainty propagation, numerical stability, and operational decision-making. Even a small reference implementation is valuable when it makes assumptions visible and provides a deterministic baseline against which more sophisticated models can be tested.

OrbitGuard-NG is useful for engineers exploring:

- conjunction analysis pipelines;
- space situational awareness tooling;
- uncertainty propagation;
- reproducible Monte Carlo systems;
- safety-oriented numerical APIs;
- Rust for scientific and aerospace software.

## What is implemented

The current engine provides:

- strongly structured Cartesian state vectors;
- finite-value and physical-bound validation;
- bounded analysis horizon up to seven days;
- bounded Monte Carlo sample count up to 1,000,000;
- constant-velocity relative-motion propagation;
- clamped time of closest approach;
- nominal miss-distance calculation;
- isotropic Gaussian probability approximation;
- deterministic seeded Monte Carlo probability estimate;
- explicit hard-body radius and combined one-sigma uncertainty;
- report fields that preserve the sample count and random seed;
- CLI demonstration and JSON analysis;
- HTTP service with bounded execution;
- health, readiness, metrics, request IDs, structured logs, and graceful shutdown;
- hardened container and Kubernetes deployment assets.

## Analysis flow

```text
Primary state ──┐
                ├──> relative position / velocity
Secondary state ┘
                       │
                       ▼
              time of closest approach
                       │
                       ▼
                 miss-distance vector
                  ┌────┴────┐
                  ▼         ▼
            Gaussian     Seeded Monte Carlo
            estimate        estimate
                  └────┬────┘
                       ▼
                 traceable report
```

The current model uses linear relative motion and isotropic uncertainty. Those assumptions are deliberately visible in both code and output caveats.

## Architecture

```text
orbitguard-ng/
├── crates/
│   ├── orbitguard-core/       # dynamics, validation, probability estimators
│   ├── orbitguard-cli/        # local analysis and demonstration
│   └── orbitguard-service/    # bounded Axum API
├── deploy/kubernetes/
├── .github/workflows/
├── Dockerfile
├── docker-compose.yml
├── SECURITY.md
├── THREAT_MODEL.md
└── REPRODUCIBILITY.md
```

The numerical core is independent from transport and deployment concerns.

## Quick start

```bash
cargo generate-lockfile
make verify
cargo run -p orbitguard-cli -- demo
```

Analyze a JSON input:

```bash
cargo run -p orbitguard-cli -- analyze --input ./conjunction.json
```

The request contains:

```text
primary position + velocity
secondary position + velocity
analysis horizon
combined hard-body radius
combined isotropic sigma
Monte Carlo sample count
random seed
```

The output reports:

```text
time_of_closest_approach_s
miss_distance_m
gaussian_collision_probability
monte_carlo_collision_probability
monte_carlo_samples
seed
caveat
```

## Reproducibility by construction

Monte Carlo results are seeded explicitly. If the input, sample count, implementation, and seed are unchanged, the reference result is reproducible.

That makes the implementation useful as:

- a regression oracle;
- a benchmark fixture;
- an educational baseline;
- a test target for future nonlinear propagation engines.

## HTTP service

```bash
cargo run -p orbitguard-service
```

Endpoints:

```text
GET  /healthz
GET  /readyz
GET  /metrics
POST /v1/conjunction
```

Operational controls include bounded body size, bounded concurrency, bounded request time, panic containment, structured tracing, and graceful shutdown.

## Safety and numerical boundaries

The core rejects:

- NaN or infinite numeric inputs;
- negative or zero hard-body radius;
- negative or zero uncertainty scale;
- analysis horizons outside the supported range;
- Monte Carlo sample counts outside configured bounds.

The implementation also forbids `unsafe` code across the workspace.

The current probability models are **reference models, not operational flight-safety certification**. They intentionally do not model full orbital perturbations, correlated covariance, maneuver uncertainty, or high-order non-Gaussian dynamics.

See [`THREAT_MODEL.md`](THREAT_MODEL.md) and [`SECURITY.md`](SECURITY.md).

## Why Rust here?

Aerospace numerical software often needs both mathematical transparency and systems-level rigor. Rust provides:

- explicit data ownership;
- strong validation boundaries;
- deterministic error propagation;
- no garbage-collector pauses;
- straightforward integration with native numerical libraries later;
- a path to embedded or service deployment from the same core types.

## Productization paths

High-value extensions include:

1. covariance matrices instead of isotropic sigma;
2. encounter-plane probability integration;
3. nonlinear orbital propagation;
4. high-order moment propagation;
5. non-Gaussian uncertainty models;
6. ephemeris and conjunction-message adapters;
7. batch screening for large catalogs;
8. sensitivity analysis and decision thresholds;
9. deterministic parallel Monte Carlo;
10. visualization and operator-facing reporting.

The existing report and validation boundary provide a stable base for those additions.

## Project status

OrbitGuard-NG is a **production-oriented reference engine for synthetic conjunction analysis**. It is deliberately not presented as a certified collision-avoidance system. Its value today is transparent modeling, deterministic uncertainty estimation, bounded execution, and a clean architecture for progressively more realistic dynamics.

## Runtime configuration

| Variable | Default | Bounds / purpose |
|---|---:|---|
| `APP_BIND` | `0.0.0.0:8080` | HTTP bind address |
| `APP_MAX_BODY_BYTES` | `1048576` | `1..=16777216` |
| `APP_MAX_CONCURRENCY` | `32` | `1..=1024` |
| `APP_REQUEST_TIMEOUT_SECONDS` | `30` | `1..=300` |
| `RUST_LOG` | `info` | tracing filter |

## Deployment

```bash
docker build -t orbitguard-ng:dev .
docker compose up --build
kubectl apply -f deploy/kubernetes/deployment.yaml
```

## Verification

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
cargo audit
cargo deny check
```

## License

MIT OR Apache-2.0.
