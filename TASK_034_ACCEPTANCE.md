# TASK-034 Acceptance: CLI audit log (append-only)

## Target
`CA/crates/minici/src/audit.rs` (new), `CA/crates/minici/src/main.rs`

## Spec
- For each verb run, append one JSON line to `~/.minici/audit.jsonl` (or `MINICI_AUDIT_FILE`):
  `{"timestamp":...,"verb":"...","target_path":"...","actor":...,"stdout_sha256":"...","minici_version":"..."}`
- Append mode only. Never rewrite.
- If write fails, emit warning to stderr without altering verb exit code.
- Add test `test_cli_audit_log_append_only`.

## Acceptance Command
`cargo test test_cli_audit_log_append_only`
