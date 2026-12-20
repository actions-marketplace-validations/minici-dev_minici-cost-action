# TASK-027 Acceptance: `ask` answers step- and job-level cost driver questions

## Target
`CA/crates/minici/src/jev.rs`

## Spec
- Add intent `step_and_job_cost_driver` for step and job level questions ("which step", "which job", "slowest job", "biggest job", "which step drives most CI cost").
- Route to receipt that names the top driver job and its cost from `BreakdownReport`.
- Add test `test_ask_step_and_job_cost_driver` asserting that `minici ask "which step drives most CI cost"` names the highest-cost job.

## Acceptance Command
`cargo test test_ask_step_and_job_cost_driver`
