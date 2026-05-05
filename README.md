# Sumpa — Pump-Curve Basement Sump Readiness

Sumpa is a local-first Rust/Axum web app that helps homeowners, renters, seasonal cabin owners, and caregivers turn a basement sump pump into an inspectable storm-readiness ledger. It translates pit geometry, float switch spread, pump-curve points, estimated head, discharge route, check-valve/backflow clues, water-test observations, alarm status, and backup power into conservative readiness cards.

Sumpa is **not** a flood guarantee, plumbing license, code-compliance certificate, electrical repair guide, sewage/radon system instruction, insurance score, or emergency service. It intentionally treats “unknown,” “route away,” and “call a qualified professional” as successful outcomes.

## Features

- Rust web app with embedded HTML dashboard and JSON API.
- `GET /api/sample` returns a realistic sump-system fixture.
- `POST /api/analyze` returns capacity-at-head, pit-buffer minutes, discharge-route, float/check-valve, backup, and route-away cards.
- `POST /api/export` returns a plumber/landlord/insurer-ready Markdown packet.
- Conservative pump-curve interpolation and “unknown capacity” labels.
- Route-away gates for sewage/unknown systems, active flooding near electricity, damaged cords, breaker trips, structural concerns, mold/respiratory concerns, radon/municipal uncertainty, or unsafe access.

## Install and run

```bash
git clone https://github.com/mojomast/sumpaussy.git
cd sumpaussy
export PATH="$HOME/.cargo/bin:$PATH"
cargo run --release
# open http://127.0.0.1:9879
```

Use another port:

```bash
PORT=9888 cargo run --release
```

## API examples

```bash
curl http://127.0.0.1:9879/api/sample > sample.json
curl -X POST http://127.0.0.1:9879/api/analyze -H 'content-type: application/json' --data @sample.json
curl -X POST http://127.0.0.1:9879/api/export -H 'content-type: application/json' --data @sample.json > SUMPA-READINESS-PACKET.md
```

## Test

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo fmt --check
cargo test
cargo build --release
```

## Architecture

- `src/lib.rs` contains the typed data model and deterministic rule engine.
- `src/main.rs` exposes the Axum routes and the embedded dashboard.
- `tests/sumpa_tests.rs` covers geometry, pump-curve interpolation, conservative downgrades, route-away gates, discharge warnings, backup checks, and export rendering.

## Safety boundaries

Sumpa never says a basement is flood-proof, safe to enter, code compliant, or electrically safe. If route-away flags are present, scoring is suppressed and the report tells the user to contact qualified local professionals rather than attempt DIY diagnosis.
