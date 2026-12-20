# TASK-036 Acceptance: Status check from permissions (--enforce)

## Target
`CA/crates/minici/src/main.rs:3506` (`permissions` arm), `CA/crates/minici/src/permissions.rs`

## Spec
- Add `--enforce` flag to `minici permissions [check|audit]`.
- With `--enforce`, exits 1 when the token has any write scope and 0 when read-only / least-privilege.
- Add test `test_permissions_enforce_flag`.

## Acceptance Command
`cargo test test_permissions_enforce_flag`
