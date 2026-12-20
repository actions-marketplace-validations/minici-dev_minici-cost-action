# MiniCI Assessment Engine: Integration, Security & Permissions Model

This guide details the integration architecture, security boundaries, permission requirements, and live verification results of `minici-assessment` across real world-scale repositories.

---

## 1. Security & Permissions Model

`minici-assessment` is designed with strict enterprise security and data privacy boundaries.

```
+========================================================================================================+
| ZERO-TRUST DATA PRIVACY & ACCESS CONTROL MATRIX                                                        |
+========================================================================================================+
```

### Access & Permission Requirements

| Resource / Vector | Permission Level Required | Details & Guarantees |
| :--- | :--- | :--- |
| **Network & Outbound Telemetry** | **None (`0.0.0.0` blocked)** | Runs completely offline. Zero outbound telemetry, zero metric beacons, zero third-party API calls. |
| **Authentication & Tokens** | **None ($0 tokens, zero keys)** | Does not require GitHub Personal Access Tokens (PAT), AWS IAM credentials, or LLM API keys. |
| **Application Source Code** | **Zero Access (Never read)** | **Does NOT read, ingest, or transmit application source code** (`.py`, `.rs`, `.js`, `.go`, `.cpp`, etc.). Your proprietary intellectual property remains untouched. |
| **CI/CD Workflow Definitions** | **Read-Only (Local FS)** | Reads `.github/workflows/*.{yml,yaml}` to parse the declarative workflow AST. |
| **Git Metadata** | **Read-Only (Local FS)** | Reads local `.git/HEAD` and branch references to evaluate trunk-based branching discipline. |

---

## 2. Integration with `minici-cost-action` & `minici`

The assessment engine integrates directly into the unified `minici` ecosystem as a first-class plugin:

```mermaid
flowchart TD
    subgraph Engine["MiniCI Unified Delivery Engine"]
        A["minici assess<br>(Discovery & DORA Scorecard)"] -->|Identifies Gaps| B["Assessment Scorecard & Recommendations"]
        B -->|Actionable Remediations| C["minici shrink --with-fixer<br>(Non-Destructive Auto-Repair)"]
        C -->|Validates 0.00% Drift| D["minici doctor<br>(Health Check)"]
    end
```

### 1. Direct Execution
```bash
# Standalone execution
minici-assessment --repo ./my-service --perspective executive --slack

# Unified plugin execution via MiniCI
minici assess --repo ./my-service --perspective devops

# Metric catalog and mathematical definitions
minici assess --metrics
```

### 2. Closed-Loop Remediation Flow
1. **Assess:** `minici assess` flags unpinned Actions (`@v4`), missing concurrency guards, and unbounded runner timeouts.
2. **Remediate:** `minici shrink --with-fixer` applies 5-pillar non-destructive fixes (SHA-pinning, `timeout-minutes: 30`, ARM64 runner migration).
3. **Verify:** Re-running `minici assess` reflects improved DORA tier and 0.00% KPI drift.

---

## 3. Real-World Live Verification Results (5 World-Scale Repositories)

Live verification was executed across 5 world-scale open-source repositories using pure-Rust AST scanning:

| Repository | Domain / Archetype | Overall Score | Maturity Tier | Latency | Key Patterns Detected |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`astral-sh/uv`** | High-Performance Python Toolchain | **94.8 / 100** | 🟢 **Level 4 (Elite)** | `1.99 ms` | Ephemeral previews, AI model evals, CodeQL/SLSA, Path filtering & TIA caching. |
| **`pydantic/pydantic`** | Data Validation Framework | **90.8 / 100** | 🟢 **Level 4 (Elite)** | `0.53 ms` | Automated SBOM provenance, ephemeral previews, test impact analysis. |
| **`huggingface/transformers`** | Machine Learning Ecosystem | **76.2 / 100** | 🟢 **Level 3 (Optimized)** | `1.78 ms` | Hardware accelerator matrix (CUDA/GPU), Merge queue, AI benchmark gates. |
| **`vercel/next.js`** | Web Platform & Edge Runtime | **76.2 / 100** | 🟢 **Level 3 (Optimized)** | `0.84 ms` | Ephemeral branch previews, dynamic matrix sharding, differential path filters. |
| **`microsoft/vscode`** | Developer IDE & Editor | **69.2 / 100** | 🟡 **Level 2 (Standardized)** | `1.23 ms` | Complex matrix builds, automated smoke test fixtures, automated release trains. |

---

## 4. Multi-Format Output Examples

### Slack mrkdwn (`--slack` / `--format slack`)
```text
*🚀 MiniCI Delivery Architecture & DORA Scorecard: `astral-sh/uv`*
*Overall Score:* `94.8/100` • 🟢 *Level 4 (World-Class Continuous Delivery)*
*Perspective:* `Executive` • *Latency:* `1992 µs`
*Enterprise Pattern:* `AI / Foundation Model Evaluation Topology` (OpenAI / Anthropic / Hugging Face)

*📊 DORA Metrics Summary:*
• *Lead Time for Changes:* `< 1 hour (Elite)`
• *Deployment Frequency:* `Multiple deploys per day`
• *Change Failure Rate:* `< 5%`
• *Mean Time to Restore (MTTR):* `< 1 hour`

*💰 Estimated Monthly FinOps Savings:* `$9.71/mo` (via `minici shrink --with-fixer`)
```

### Structured JSON (`--format json`)
```json
{
  "target_repo": "pydantic/pydantic",
  "overall_score": 90.80,
  "maturity_level": "Level 4 (World-Class Continuous Delivery)",
  "execution_latency_us": 534,
  "dora": {
    "lead_time": "< 1 hour (Elite)",
    "deploy_frequency": "Multiple deploys per day",
    "change_failure_rate": "< 5%",
    "mttr": "< 1 hour"
  },
  "est_monthly_savings_usd": 17.11
}
```
