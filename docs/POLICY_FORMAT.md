# MiniCI Organization Policy Specification (`.minici.yml`)

MiniCI supports strict, declarative organization-level FinOps and security enforcement via `.minici.yml` located in the root of any repository.

## Schema Specification

```yaml
# Maximum gross monthly compute cost allowed across all CI workflows
max_monthly_usd: 1500.00

# Maximum monthly cost increase permitted in a single Pull Request
max_pr_delta_monthly_usd: 50.00

# Strict whitelist of allowed runner labels (exact match or prefix wildcard like 'ubuntu-*')
allowed_runners:
  - ubuntu-latest
  - ubuntu-24.04-arm
  - macos-latest

# Enforce least-privilege token permissions (fail if write scope is present on default token)
require_permissions_check: true
```

## CLI Enforcement

When running `minici cloud-sync --enforce-policy` or inside CI gates:
- The policy engine loads `.minici.yml` with strict schema validation (rejecting any unknown keys).
- If any metric violates policy boundaries, MiniCI logs each violation to stderr and exits with status code `1`.
