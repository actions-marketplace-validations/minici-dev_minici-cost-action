# MiniCI Modular Plugin Subsystem & 8-Pillar Security Architecture

This document serves as the comprehensive architectural reference, implementation breakdown, and security compliance guide for the **MiniCI Core (`minici`) Engine** and its **7 Modular First-Party Tool Repositories**.

---

## 1. Architectural Philosophy: Pure-Std Core + Modular On-Demand Plugins

To guarantee lightning-fast performance across developer laptops, CI pipelines, and resource-constrained environments:

1. **Pure Standard Library Core (`minici` in `minici-cost-action`):**
   - **Binary Size:** ~650 KB (stripped, LTO-enabled release build).
   - **Cold Start Latency:** `< 2.0 ms`.
   - **Dependencies:** 0 heavy external crates (pure `std::*` in `crates/minici/src/plugins.rs`).
   - **Role:** Primary FinOps calculation engine, telemetry ledger, and high-speed dispatcher.
2. **First-Party Modular Repositories (`minici-*`):**
   - Isolated in independent repositories under `/Users/araza/lanch/`.
   - Each tool is implemented in **100% first-party pure Rust** (zero third-party binary wrappers, zero proprietary baggage).
   - Built with strict boundaries (`.github/workflows/boundary.yml`) preventing monolith bloat.

```
                           ┌────────────────────────────────────────────────────────┐
                           │      MiniCI Core Dispatcher (crates/minici/src)        │
                           │       Pure-Std • ~650 KB • <2 ms • 0 Heavy Deps        │
                           └────────────────────────────────────────────────────────┘
                                 │                 │                    │
              ┌──────────────────┴───┐             │                    └─────────────────┐
              ▼                      ▼             ▼                                      ▼
      [minici doctor]       [minici plugin]  [minici shrink]                       [Direct Subcommands]
   Environment Health Check    list/install   --with-fixer                          guard, tia, flaky,
   & Version Verification      Management     Auto-Patcher                          triage, bisector
              │                      │             │                                      │
              └──────────────────────┼─────────────┴──────────────────────────────────────┘
                                     ▼
     ┌──────────────────────────────────────────────────────────────────────────────────┐
     │           Modular On-Demand Tool Repositories (First-Party Rust)                 │
     ├──────────────────────┬─────────────────────────┬─────────────────────────────────┤
     │ minici-yaml-fixer    │ minici-assertion-guard  │ minici-tia                      │
     │ minici-flaky         │ minici-triage           │ minici-bisector                 │
     │ minici-hermit        │                         │                                 │
     └──────────────────────┴─────────────────────────┴─────────────────────────────────┘
```

---

## 2. Source Code Locations & Repository Ownership Map

| Repository Path | Binary Output | Tier & Status | Dispatch Mechanism |
| :--- | :--- | :--- | :--- |
| `/Users/araza/lanch/minici-cost-action` | `minici` | **Core Platform** | Built-in CLI & Plugin Dispatcher |
| `/Users/araza/lanch/minici-yaml-fixer` | `minici-yaml-fixer` | **GA (Free)** | `minici shrink --with-fixer` or standalone CLI |
| `/Users/araza/lanch/minici-assertion-guard` | `minici-assertion-guard` | **GA (Free)** | `minici guard` or Git Pre-Commit Hook |
| `/Users/araza/lanch/minici-tia` | `minici-tia` | **Beta (Enterprise)** | `minici tia` or CI Job Wrapper |
| `/Users/araza/lanch/minici-flaky` | `minici-flaky` | **Beta (Pro)** | `minici flaky` or Pre-Merge Resilience Gate |
| `/Users/araza/lanch/minici-triage` | `minici-triage` | **Beta (Community)** | `minici triage` or Post-Failure Step |
| `/Users/araza/lanch/minici-bisector` | `minici-bisector` | **Beta (Pro)** | `minici bisector` or Speculative Merge Queue |
| `/Users/araza/lanch/minici-hermit` | `minici-hermit` | **Internal** | `minici hermit` (Deterministic Runtime Engine) |

---

## 3. Plugin Discovery, Resolution & Protocol

The dispatcher in `crates/minici/src/plugins.rs` discovers installed plugins using a deterministic search order:

1. Local project overrides: `.minici/bin/<binary-name>`
2. Standard system `$PATH`:
   - `/Users/araza/.local/bin/<binary-name>`
   - `/Users/araza/.cargo/bin/<binary-name>`
   - `/usr/local/bin/<binary-name>`
3. User plugin store: `~/.minici/plugins/<binary-name>`

### Strict Exit Code & Diagnostic Protocol:
* When an optional plugin is invoked but missing, `minici` exits with **Exit Code `2`** and displays actionable installation commands:
  ```text
  ❌ Error: Required plugin 'minici-yaml-fixer' not found or version is below v0.3.0.
  👉 Install it via: minici plugin install yaml-fixer
     Or build from source: cd /Users/araza/lanch/minici-yaml-fixer && cargo build --release
  ```

---

## 4. 8-Pillar Security & Compliance Catalog (`minici-yaml-fixer`)

`minici-yaml-fixer` implements a comprehensive **100-Rule Catalog** mapping directly to **NIST SP 800-218 (SSDF)**, **OWASP CI/CD Top 10**, **GitHub CodeQL**, and **Wiz Threat Model** guidelines:

### Pillar 1: Supply Chain & Action Pinning (NIST SSDF PW.1.1, OWASP CICD-SEC-2)
* **Rule IDs:** `SEC-SUPPLY-CHAIN-001` through `SEC-SUPPLY-CHAIN-010`
* **Trigger:** Third-party actions referencing mutable branch names or version tags (e.g., `actions/checkout@v4`, `@main`).
* **Auto-Patch:** Surgically rewrites action references to their immutable 40-character commit SHA while preserving the original tag in an inline `# comment`:
  ```yaml
  # Before:
  - uses: actions/checkout@v4
  # After:
  - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
  ```

### Pillar 2: Least-Privilege Permissions Gating (NIST SSDF PW.4.1, OWASP CICD-SEC-4)
* **Rule IDs:** `SEC-PERM-011` through `SEC-PERM-020`
* **Trigger:** Workflows missing top-level `permissions:` (inheriting default write-all) or jobs requesting unneeded write scopes.
* **Auto-Patch:** Injects top-level `permissions: contents: read` or `permissions: {}` into the workflow header.

### Pillar 3: Context & Script Injection Protection (OWASP CICD-SEC-1, Wiz T2)
* **Rule IDs:** `SEC-INJECT-021` through `SEC-INJECT-030`
* **Trigger:** Direct template interpolation inside inline shell steps (e.g. `run: echo "${{ github.event.pull_request.title }}"`).
* **Auto-Patch:** Refactors untrusted inputs into safe intermediate environment variables:
  ```yaml
  # Remediated:
  env:
    PR_TITLE: ${{ github.event.pull_request.title }}
  run: echo "PR Title: $PR_TITLE"
  ```

### Pillar 4: Privileged PR Trigger Hijacking (OWASP CICD-SEC-3, Arctiq #1)
* **Rule IDs:** `SEC-TRIGGER-031` through `SEC-TRIGGER-040`
* **Trigger:** Workflows triggered by `pull_request_target` or `workflow_run` that check out untrusted PR head refs (`ref: ${{ github.event.pull_request.head.sha }}`).
* **Action:** Hard CI block with security alert preventing secret exfiltration by malicious forks.

### Pillar 5: Secrets Exfiltration & Masking (OWASP CICD-SEC-6, Wiz T1)
* **Rule IDs:** `SEC-SECRET-041` through `SEC-SECRET-050`
* **Trigger:** Secrets passed into untrusted action inputs or logged in unmasked shell sub-processes.

### Pillar 6: Self-Hosted Runner Hardening (OWASP CICD-SEC-5, Wiz T5)
* **Rule IDs:** `SEC-RUNNER-051` through `SEC-RUNNER-060`
* **Trigger:** Unsandboxed self-hosted runners or raw `/var/run/docker.sock` volume mounts.

### Pillar 7: Artifact & Cache Poisoning (OWASP CICD-SEC-7, NIST SSDF PO.3.2)
* **Rule IDs:** `SEC-CACHE-061` through `SEC-CACHE-070`
* **Trigger:** Overly broad cache keys and unconstrained 90-day artifact retention.
* **Auto-Patch:** Inserts explicit `retention-days: 7` on `actions/upload-artifact`.

### Pillar 8: Resource Exhaustion & Hung-Runner FinOps (NIST SSDF PO.3.1)
* **Rule IDs:** `FINOPS-TIMEOUT-001` through `FINOPS-TIMEOUT-010`
* **Trigger:** Jobs missing `timeout-minutes`, exposing repositories to 360-minute hung runner billing.
* **Auto-Patch:** Inserts `timeout-minutes: 30` on every untimed job.

---

## 5. Command Reference & Usage Guide

```bash
# Diagnostic & Environment Verification
minici doctor

# Modular Plugin Listing & Installation
minici plugin list
minici plugin install yaml-fixer

# FinOps + Security Workflow Optimization
minici shrink --path . --with-fixer
minici shrink --path . --with-fixer --apply

# Pre-Merge AI Test Tampering AST Gate
minici guard --path . --base origin/main --strict

# Smart Test Impact Analysis (TIA)
minici tia select --repo . --diff-files "src/core/engine.rs"

# Flaky Test & Shard Skew Audit
minici flaky audit --path .

# Root-Cause Log Failure Extraction
minici triage analyze --log .minici/ci.log

# Speculative Merge Queue Conflict Check
minici bisector merge-tree-check --repo . --base-branch main

# Deterministic Hermit Execution
minici hermit run --freeze-time "2026-01-01T00:00:00Z" --seed 42 -- cargo test
```
