# TASK-024 Acceptance: Make `why` and `anomalies` reachable from the CLI

## Target
`CA/crates/minici/src/main.rs`

## Spec
- `minici why --path <repo>` and `minici anomalies --path <repo>` exit 0 and print the receipt format (e.g. `MiniCI Root-Cause & Spend Velocity Receipt`), not the breakdown table banner.
- Add `why` to `help_text()`.
- Tests pass for CLI dispatch of `why` and `anomalies`.

## Acceptance Command
`cargo test test_why_and_anomalies_cli_dispatch`
