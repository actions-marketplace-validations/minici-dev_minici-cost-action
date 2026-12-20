# TASK-021 Acceptance: Test PR-comment routes, including diff

## Target
`CA/crates/minici/src/main.rs`

## Test Coverage
- `@minici diff` route with compare_to or HEAD~1
- `@minici anomalies` route containing `Root-Cause & Spend Velocity Receipt`
- `@minici why` route containing `Root-Cause & Spend Velocity Receipt`
- `@minici permissions` route containing `Security & Least-Privilege Trust Receipt`
- `@minici shrink` route containing suggestions/shrink receipt
- `@minici breakdown` route containing breakdown table

## Verification Command
`cd crates/minici && cargo test route_at_minici`
