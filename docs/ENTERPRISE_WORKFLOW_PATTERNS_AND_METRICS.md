# Enterprise CI/CD Workflow Patterns & Consolidated Master Metrics

This reference documents the industry standard CI/CD delivery metrics, mathematical formulas, performance benchmarks, and world-scale workflow archetypes derived from leading technology organizations (including **Uber, Anthropic, Hugging Face, PyTorch, Kubernetes, and LinearB**).

---

## 1. Consolidated Master Metrics Reference

```
+========================================================================================================+
| 5-PILLAR METRICS ARCHITECTURE: DELIVERY FLOW, TRUNK HEALTH, FINOPS, AI CODING & SURVEY PULSE           |
+========================================================================================================+
```

### Pillar 1: Delivery & Flow (DORA & LinearB APEX)

| Metric | Formula / Mathematical Definition | Reference Benchmark / Standard |
| :--- | :--- | :--- |
| **Deployment Frequency** | $\frac{\text{Production Deployments}}{\text{Time Window (Day / Week / Month)}}$ | **Elite:** Multiple per day<br>**High:** Daily to weekly |
| **Lead Time (LinearB Cycle Time)** | $T_{\text{prod\_deploy}} - T_{\text{first\_commit}}$ | **Elite:** $< 1$ day<br>**High:** $1 - 7$ days |
| • **Coding Time** | $T_{\text{PR\_creation}} - T_{\text{first\_commit}}$ | **Elite:** $< 4$ hours (prevents massive unreviewed diffs) |
| • **Pickup Time** | $T_{\text{first\_review}} - T_{\text{PR\_creation}}$ | **Elite:** $< 2$ hours (keeps PR context fresh) |
| • **Review Time** | $T_{\text{PR\_merge}} - T_{\text{first\_review}}$ | **Elite:** $< 4$ hours (prevents review starvation during AI PR surges) |
| • **Deployment Time** | $T_{\text{prod\_deploy}} - T_{\text{PR\_merge}}$ | **Elite:** $< 30$ minutes (automated CD pipelines) |
| **Change Failure Rate** | $\frac{\text{Failed Production Releases}}{\text{Total Production Releases}} \times 100\%$ | **Elite:** $< 5\%$<br>**High:** $5\% - 10\%$ |
| **Mean Time to Restore (MTTR)** | $T_{\text{service\_recovered}} - T_{\text{incident\_detected}}$ | **Elite:** $< 1$ hour<br>**High:** $< 1$ day |
| **LinearB APEX Benchmark** | Composite 75th percentile flow, predictability, and efficiency index | $\ge 75\text{th}$ percentile |
| **Linear Cycle Capacity** | $\text{Average issues / story points completed across last 3 cycles}$ | Stable velocity $\pm 10\%$ |

---

### Pillar 2: Trunk (main) Health & Merge Queue (Kubernetes, Bors, Uber)

| Metric | Formula / Mathematical Definition | Reference Benchmark / Standard |
| :--- | :--- | :--- |
| **Trunk Failure Rate** | $\frac{\text{Main commits failing first required CI run}}{\text{Total tested main commits with a result}} \times 100\%$ | **Target:** $< 2\%$ |
| **Post-Push Main Green Rate** | $1.0 - \text{Trunk Failure Rate}$ | **Target:** $> 98\%$ |
| **Trunk Restore Time (P90)** | $T_{\text{checks\_green\_again}} - T_{\text{failure\_detected}}$ (P90 percentile) | **Target:** $< 15$ minutes |
| **PR Revert Rate** | $\frac{\text{Merged PRs reverted in window (e.g., 7d)}}{\text{Total merged PRs in window}} \times 100\%$ | **Target:** $< 1\%$ |
| **Queue Removal Rate** | $\frac{\text{Attempts dropped (failure / timeout / conflict)}}{\text{Total finished attempts in same batch}} \times 100\%$ | **Target:** $< 5\%$ |
| **Speculative Batch First-Try Success** | $\frac{\text{Speculative batches passing on first attempt}}{\text{Total speculative batches}} \times 100\%$ | **Target:** $> 80\%$ ($< 60\%$ flags flakes or oversized batches) |

---

### Pillar 3: CI Speed, Cost & Reliability (Uber & Reddit)

| Metric | Formula / Mathematical Definition | Reference Benchmark / Standard |
| :--- | :--- | :--- |
| **Build-to-Changes Ratio (Uber)** | $\frac{\text{Total CI builds triggered}}{\text{Code changes submitted}}$ | **Target:** $\le 1.2\times$ (monitored alongside weekly CPU hours) |
| **Queue Wait Time (P95)** | $T_{\text{job\_start}} - T_{\text{job\_queued}}$ (P95 percentile) | **Target:** $< 30$ seconds (prevents runner starvation) |
| **Pipeline & Step Duration** | Total workflow wall-clock time $+$ per-step duration breakdown | **Target:** $< 10$ minutes (fast feedback loop) |
| **Incidents per 1,000 Changes (Uber)** | $\left(\frac{\text{Production Incidents}}{\text{Total Code Changes}}\right) \times 1,000$ | **Target:** $< 1.0$ (CD rollout safety gate) |
| **Security & Hygiene Violations** | $\sum (\text{Unpinned Actions} + \text{Unmasked Secrets} + \text{Root Tokens})$ | **Target:** $0$ violations (NIST SSDF compliant) |
| **Post-Deploy Functional Checks** | Automated synthetic post-deploy checks (API assertions, record counts) | **Target:** $100\%$ pass rate |

---

### Pillar 4: AI Coding Contribution & Automation (Anthropic & Uber)

| Metric | Formula / Mathematical Definition | Reference Benchmark / Standard |
| :--- | :--- | :--- |
| **AI-Matched PRs & Commits** | Merged PRs / commits matched to AI agent sessions (e.g. Claude Code) | Trend tracking for productivity evaluation |
| **AI Activity & Spend (Anthropic)** | $\text{Accepted lines}, \text{Suggestion accept rate \%}, \text{DAU}, \text{Daily spend (\$)}$ | Monitor ROI per engineering squad |
| **Feature Velocity (Uber)** | Shipped customer capabilities paired with flow efficiency and low PR complexity | Prevents raw PR count gaming |
| **R&D Automation Index (Anthropic)** | Task complexity scored on Autonomy Levels ($\text{AL0}$ to $\text{AL5}$) | **Target:** Shift routine tasks from AL1/2 to AL4/5 |

> **Anthropic Autonomy Levels:**
> - `AL0`: No AI involvement.
> - `AL1`: AI code completion / search assistant.
> - `AL2`: Interactive multi-file generation with manual steering.
> - `AL3`: Agent-driven implementation with close human direction.
> - `AL4`: Supervised end-to-end task execution (PR authored & verified).
> - `AL5`: Full autonomous self-healing, bug discovery, and remediation.

---

### Pillar 5: Developer Survey Pulse

1. **Trunk Confidence Prompt (1–5 Scale):**
   - Bi-weekly pulse question: *"In the past 2 weeks, how often did you merge to main without hitting a broken trunk, a revert, or a queue ejection?"*
   - **Target:** $\ge 4.5 / 5.0$.
2. **Sanity-Check Safety Drift Rule:**
   - Plot weekly survey sentiment alongside merged PR volume and Post-Push Main Green Rate.
   - **Warning Trigger:** If merged PR volume rises while Main Green Rate and Survey scores fall, throughput is outrunning integration safety.

---

## 2. World-Scale Enterprise Workflow Topologies (Top 10 Repositories)

Enterprise and world-scale open-source projects adopt specific workflow architectures to manage thousands of contributors, massive test suites, and strict release requirements.

```mermaid
flowchart TD
    subgraph Topologies["World-Scale Enterprise Workflow Topologies"]
        A["1. Hardware Matrix & TIA<br>(PyTorch / Hugging Face)"]
        B["2. Merge Queue & Speculative Batching<br>(Kubernetes / Rust Compiler)"]
        C["3. Ephemeral Previews & Web Vitals<br>(Next.js / React / Vercel)"]
        D["4. AI Eval Gates & Prompt Regression<br>(OpenAI Evals / Anthropic)"]
        E["5. Hardened Supply Chain SLSA L3<br>(Sigstore / OpenSSF)"]
    end
```

### 1. PyTorch & Hugging Face (`pytorch/pytorch`, `huggingface/transformers`)
- **Core Pattern:** Multi-Architecture Hardware Matrix & Dynamic Test Impact Analysis (TIA).
- **Topology:**
  - Fast lint & static checks run in $< 60$s.
  - Matrix dynamically shards across hardware accelerators: NVIDIA CUDA, AMD ROCm, Apple Silicon (MPS), and AWS Graviton ARM64.
  - TIA filters test runs so only tests touching modified operators or kernel dispatchers execute.
  - eBPF-based crash interceptors capture GPU segfaults and CUDA memory dumps automatically.

### 2. Kubernetes & Rust (`kubernetes/kubernetes`, `rust-lang/rust`)
- **Core Pattern:** Merge Queue (Prow/Tide / Bors) with Speculative Batching.
- **Topology:**
  - Developers never push directly to `main`.
  - PRs enter a speculative merge queue where batches (e.g. 4 PRs) are tested together against the latest trunk tip.
  - If a batch fails, a binary search bisector isolates the culprit PR, ejects it from the queue, and merges the remaining green PRs without human intervention.
  - Eliminates merge races and keeps Post-Push Main Green Rate at $> 99\%$.

### 3. Next.js & React (`vercel/next.js`, `facebook/react`)
- **Core Pattern:** Ephemeral Branch Previews & Web Vital Performance Budgets.
- **Topology:**
  - Every PR spins up an isolated edge preview environment.
  - Automated bundle-size diff bot calculates gzip/brotli size impact per route and blocks PRs that breach budget thresholds.
  - Cross-browser Playwright matrix runs headless on Ubuntu slim runners with automated video capture for failure triage.

### 4. AI & Foundation Models (`openai/evals`, `anthropics/claude-code`)
- **Core Pattern:** Synthetic AI Benchmark & Prompt Regression Gates.
- **Topology:**
  - Changes to system prompts or agent tool schemas trigger synthetic evaluation matrices.
  - Runs parallelized deterministic multi-turn conversations evaluating accuracy, hallucination rate, and token efficiency.
  - Non-deterministic outputs are scored via model-graded rubric evaluators before merging.

### 5. Sigstore & OpenSSF (`sigstore/cosign`, `slsa-framework/slsa-github-generator`)
- **Core Pattern:** SLSA Level 3 Immutable Supply Chain & Keyless Provenance.
- **Topology:**
  - 100% of third-party GitHub Actions pinned to 40-character commit SHAs.
  - GitHub OIDC token minting without long-lived static secrets.
  - Cryptographic artifact signing via Sigstore Cosign with automated Software Bill of Materials (SBOM) generation (SPDX/CycloneDX).

---

## 3. CLI & MiniCI Tooling Integration

All metrics and enterprise workflow patterns are scanned and reported natively in pure Rust via `minici-assessment`:

```bash
# Print the full 5-pillar consolidated metric reference catalog
minici assess --metrics

# Audit a repository against enterprise topologies and DORA scorecard
minici assess --repo ./my-service --perspective executive --slack

# Generate structured JSON for dashboard export
minici assess --repo ./my-service --format json
```
