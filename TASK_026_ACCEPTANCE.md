# TASK-026 Acceptance: Verify the `--apply` diff gate

## Target
`CA/crates/minici/src/optimizer.rs`

## Spec
- Ensure writes happen only after verified diff checks pass (no cost regression on shrink/in-place targets).
- Test that applies shrink while forcing/checking diff gate ensures files remain uncorrupted and regression is blocked.
- Update documentation in `SOURCE_INVENTORY.md` §4 citing test `test_apply_diff_gate_prevents_cost_regressions`.

## Acceptance Command
`cargo test test_apply_diff_gate_prevents_cost_regressions`
