# TASK-046 Acceptance: Public Copy Linter

## Objective
Provide an automated linter script (`tools/lint_public_copy.sh`) that verifies public documentation, web assets, and README copy do not contain prohibited or misleading competitor marketing phrases (`Switch-free`, `Switch-powered`, `guaranteed`, `accurate to your bill`, `cicdcost.com`, etc.).

## Verification
- Executing `./tools/lint_public_copy.sh` scans `docs/`, `web/`, and `README.md`.
- Returns exit code 0 when all targets are free of banned phrases.
- Returns non-zero exit code with line locations if violations are found.
