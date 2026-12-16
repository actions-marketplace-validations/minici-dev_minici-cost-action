# Locked 17-Repository Golden Baseline: KPIs, 24 Unified CI/CD Cost Models & 3-Mode Latency (`v0.9.0`)

**Locked Version:** `minici 0.9.0` (`tag: v0.9.0`)  
**Total Repositories Locked:** `17` (`7` Primary + `10` Fresh World-Scale OSS)  
**Execution Modes Verified on Every Repo:** `Mode 1: CLI` • `Mode 2: GitHub Action Workflow` • `Mode 3: MCP JSON-RPC 2.0 (7 Tools) + Shift-Left Hook`  
**Machine-Readable Companion Lock:** [`tests/golden_baseline_10_repos.json`](../tests/golden_baseline_10_repos.json)

## How to Re-Verify Zero Deviation in Future Sessions

```bash
# Run the 17-repository parallel verification gate (< 3s):
bash scripts/validate_minici_cost_10_repos.sh

# Or invoke the verifier directly:
python3 tools/verify_10_repos_all_modes.py
```

If any commit alters job expansion, 1-minute ceiling rounding, SKU pricing, or any of the 24 unified CI/CD cost models (`6` invoice components + `5` hidden payroll/pipeline models + `5` team-stage & pipeline-shape models + `4` multi-vendor calculator & stack intelligence models + `4` unit economics, anomaly/timeout, container registry & fleet SLA models) on any of the 17 repositories, `verify_10_repos_all_modes.py` exits non-zero and prints the exact field delta.

---

## Part 1: 7 Primary Repositories — Core KPIs & 3-Mode Performance

| Repository | Category | WF / Def / Exp Jobs | Billed Mins/Run | Gross Monthly Compute | Free-Tier Burn % | Monthly Dev Wait (`$65/hr`) | Engine (`ms`) | CLI (`ms`) | Workflow (`ms`) | MCP 4-RPC (`ms`) |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **`astral-sh/uv`** | Fresh OSS (Rust/Python Packaging) | `47` / `220` / `243` | `724.74m` | **`$323.71/mo`** | `2713.8%` | `$2,157.78/mo` (`24.01m`) | `36.66` | `43.80` | `48.12` | `299.03` |
| **`denoland/deno`** | Fresh OSS (JS/TS Runtime) | `11` / `51` / `162` | `1551.00m` | **`$10,109.35/mo`** | `85498.6%` | `$6,606.57/mo` (`35.21m`) | `20.35` | `26.92` | `22.72` | `125.70` |
| **`ggml-org/llama.cpp`** | Fresh OSS (C++ LLM Inference) | `62` / `121` / `148` | `839.40m` | **`$3,226.86/mo`** | `22027.0%` | `$3,020.90/mo` (`18.3m`) | `24.22` | `31.30` | `35.64` | `177.59` |
| **`immich-app/immich`** | Fresh OSS (Photo/Video Cloud) | `27` / `74` / `85` | `250.00m` | **`$983.13/mo`** | `6752.6%` | `$2,007.68/mo` (`10.7m`) | `8.93` | `14.40` | `14.64` | `105.30` |
| **`langgenius/dify`** | Fresh OSS (Agentic AI Platform) | `41` / `82` / `117` | `341.51m` | **`$306.41/mo`** | `954.0%` | `$2,523.67/mo` (`13.45m`) | `17.28` | `22.61` | `26.83` | `141.47` |
| **`open-webui/open-webui`** | Fresh OSS (AI Web Interface) | `7` / `13` / `18` | `74.00m` | **`$187.10/mo`** | `1559.2%` | `$3,489.98/mo` (`18.6m`) | `2.87` | `8.21` | `11.21` | `77.23` |
| **`mendableai/firecrawl`** | Fresh OSS (AI Web Scraper) | `36` / `71` / `82` | `570.72m` | **`$1,763.61/mo`** | `1234.1%` | `$13,560.26/mo` (`72.27m`) | `14.92` | `23.71` | `18.23` | `100.07` |

### Part 1B: 7 Primary Repositories — 6 Core CI/CD Invoice Components (`$/mo`)

| Repository | C1: Rounding Tax | C2: Self-Hosted EC2 (`Spot $/mo`) | C3: Artifact (`90d` -> `S3 14d`) | C4: Parallelism Tax | C5: Log Profile (`External 90d`) | C6: Egress (`NAT Worst` -> `VPC+Cache`) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **`astral-sh/uv`** | `$46.47` | `c5.4xlarge (16 vCPU / 32 GB)` (`$89.82`) | `$2.25` -> `$0.03` | `$510.00` | Rust / cargo test (0.6-2.0 MB/build) (`$0.00`) | `$181.22` -> `$8.63` |
| **`denoland/deno`** | `$399.62` | `c5.4xlarge (16 vCPU / 32 GB)` (`$3,128.65`) | `$237.68` -> `$2.66` | `$510.00` | Rust / cargo test (0.6-2.0 MB/build) (`$0.00`) | `$1,813.04` -> `$86.34` |
| **`ggml-org/llama.cpp`** | `$248.64` | `c5.4xlarge (16 vCPU / 32 GB)` (`$881.58`) | `$213.38` -> `$2.39` | `$510.00` | iOS / xcodebuild (2.0-8.0 MB/build) (`$0.00`) | `$941.35` -> `$44.83` |
| **`immich-app/immich`** | `$88.59` | `m6g.xlarge (Arm 4 vCPU / 16 GB)` (`$226.38`) | `$243.56` -> `$2.73` | `$100.00` | iOS / xcodebuild (2.0-8.0 MB/build) (`$0.00`) | `$0.00` -> `$0.00` |
| **`langgenius/dify`** | `$13.35` | `m5.xlarge (4 vCPU / 16 GB)` (`$107.96`) | `$73.22` -> `$0.82` | `$0.00` | Python / pytest (0.3-1.2 MB/build) (`$0.00`) | `$0.00` -> `$0.00` |
| **`open-webui/open-webui`** | `$15.47` | `t3.medium (2 vCPU / 4 GB)` (`$64.26`) | `$162.38` -> `$1.82` | `$0.00` | Python / pytest (0.3-1.2 MB/build) (`$0.00`) | `$0.00` -> `$0.00` |
| **`mendableai/firecrawl`** | `$35.12` | `m6g.xlarge (Arm 4 vCPU / 16 GB)` (`$535.71`) | `$243.56` -> `$2.73` | `$100.00` | Rust / cargo test (0.6-2.0 MB/build) (`$0.00`) | `$0.00` -> `$0.00` |

### Part 1C: 7 Primary Repositories — 5 Hidden Payroll & Pipeline Hygiene Cost Models (`$/mo`)

| Repository | H1: 40% Context-Switch Payroll Loss | H2: Rerun Flake Cost (`12%`) | H3: Cache Coverage (`Unrealized Savings`) | H4: Combined Flake Tax (`+ Triage`) | H5: Missing `cancel-in-progress` Waste | H5: Missing Path-Filter Savings |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **`astral-sh/uv`** | `$2,157.78/mo` | `$411.02/mo` | `63/243` (`$128.91/mo`) | `$1,233.06/mo` | `4` wf (`$3.51/mo`) | `4` wf (`$9.35/mo`) |
| **`denoland/deno`** | `$6,606.57/mo` | `$1,498.31/mo` | `130/162` (`$14.71/mo`) | `$4,494.93/mo` | `1` wf (`$0.39/mo`) | `2` wf (`$4,032.96/mo`) |
| **`ggml-org/llama.cpp`** | `$3,020.90/mo` | `$733.59/mo` | `77/148` (`$430.37/mo`) | `$2,200.77/mo` | `8` wf (`$203.75/mo`) | `5` wf (`$4.16/mo`) |
| **`immich-app/immich`** | `$2,007.68/mo` | `$484.29/mo` | `13/85` (`$107.57/mo`) | `$1,452.87/mo` | `10` wf (`$11.30/mo`) | `17` wf (`$222.74/mo`) |
| **`langgenius/dify`** | `$2,523.67/mo` | `$409.10/mo` | `53/117` (`$47.18/mo`) | `$1,227.30/mo` | `9` wf (`$6.14/mo`) | `6` wf (`$63.86/mo`) |
| **`open-webui/open-webui`** | `$3,489.98/mo` | `$197.70/mo` | `1/18` (`$31.70/mo`) | `$593.10/mo` | `2` wf (`$2.34/mo`) | `4` wf (`$62.35/mo`) |
| **`mendableai/firecrawl`** | `$13,560.26/mo` | `$571.01/mo` | `28/82` (`$109.06/mo`) | `$1,713.03/mo` | `30` wf (`$71.47/mo`) | `2` wf (`$508.48/mo`) |

### Part 1D: 7 Primary Repositories — 5 Dynamic Team-Stage & Pipeline-Shape Cost Models

| Repository | S1: Inferred Team Stage (`Devs` • `Mac mini Payback`) | S2: Recoverable Waste (`Platform Eng ROI %`) | S3: Compliance Controls (`Residency` • `1yr SIEM`) | S4: Pipeline Shape (`Units` • `Tool` • `Affected Savings`) | S5: Setup Share (`Shared Base Savings` • `Unpinned`) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`astral-sh/uv`** | `scaleup (25-100 devs)` (`34` devs • `0.00m`) | `$1,140.37/mo` (`6.91%`) | `3` (`1.00x` • `$59.79/mo`) | `monorepo` (`5` • `path-filters-only` • `$113.30/mo`) | `45.0%` (`$87.40/mo` • `0`) |
| **`denoland/deno`** | `enterprise (250+ devs)` (`396` devs • `0.12m`) | `$6,974.41/mo` (`42.27%`) | `2` (`1.00x` • `$39.86/mo`) | `single-service` (`0` • `none` • `$0.00/mo`) | `13.7%` (`$831.59/mo` • `0`) |
| **`ggml-org/llama.cpp`** | `scaleup (25-100 devs)` (`194` devs • `0.79m`) | `$2,118.43/mo` (`12.84%`) | `1` (`1.00x` • `$148.98/mo`) | `multi-service-microservices` (`2` • `path-filters-only` • `$0.00/mo`) | `23.8%` (`$460.41/mo` • `0`) |
| **`immich-app/immich`** | `scaleup (25-100 devs)` (`61` devs • `2.96m`) | `$1,321.19/mo` (`8.01%`) | `3` (`1.00x` • `$85.56/mo`) | `monorepo` (`20` • `path-filters-only` • `$344.10/mo`) | `45.0%` (`$265.45/mo` • `2`) |
| **`langgenius/dify`** | `scaleup (25-100 devs)` (`37` devs • `0.00m`) | `$1,220.28/mo` (`7.40%`) | `1` (`1.00x` • `$19.63/mo`) | `monorepo` (`67` • `path-filters-only` • `$107.24/mo`) | `44.6%` (`$81.96/mo` • `0`) |
| **`open-webui/open-webui`** | `scaleup (25-100 devs)` (`20` devs • `0.00m`) | `$1,286.41/mo` (`7.80%`) | `3` (`1.00x` • `$3.02/mo`) | `multi-service-microservices` (`0` • `none` • `$0.00/mo`) | `45.0%` (`$50.52/mo` • `1`) |
| **`mendableai/firecrawl`** | `scaleup (25-100 devs)` (`150` devs • `0.00m`) | `$5,153.56/mo` (`31.23%`) | `2` (`1.00x` • `$20.18/mo`) | `monorepo` (`16` • `path-filters-only` • `$617.26/mo`) | `18.4%` (`$194.70/mo` • `0`) |

### Part 1E: 7 Primary Repositories — 4 Calculator & Stack Intelligence Pillars (`P17–P20`)

| Repository | P17: Cheapest Vendor TCO (`2x Migration Rule`) | P18: Best First Phase (`Reducible $/mo`) | P19: Compute Profile (`Larger` • `ARM64 Savings` • `Best Tier`) | P20: Stack Archetype (`Stack Savings $/mo`) |
| :--- | :---: | :---: | :---: | :---: |
| **`astral-sh/uv`** | `aws-codebuild` (`$288.12/mo` • 2x:`False`) | `dependency_install` (`$117.96/mo`) | `compile-heavy` (`10` • `$53.02/mo` • `larger-8-core`) | `rust-cargo` (`$48.56/mo`) |
| **`denoland/deno`** | `azure-pipelines` (`$3,400.00/mo` • 2x:`False`) | `clone_checkout` (`$4,264.33/mo`) | `compile-heavy` (`1` • `$369.13/mo` • `larger-4-core`) | `rust-cargo` (`$4,549.21/mo`) |
| **`ggml-org/llama.cpp`** | `azure-pipelines` (`$1,680.00/mo` • 2x:`False`) | `dependency_install` (`$1,051.50/mo`) | `compile-heavy` (`12` • `$252.90/mo` • `larger-4-core`) | `cpp-cmake-ninja` (`$580.83/mo`) |
| **`immich-app/immich`** | `azure-pipelines` (`$520.00/mo` • 2x:`False`) | `dependency_install` (`$400.18/mo`) | `compile-heavy` (`4` • `$79.35/mo` • `larger-8-core`) | `flutter-dart-mobile` (`$344.10/mo`) |
| **`langgenius/dify`** | `github-actions-team` (`$244.47/mo` • 2x:`False`) | `dependency_install` (`$129.99/mo`) | `io-bound` (`0` • `$18.84/mo` • `larger-4-core`) | `python-uv-pytest` (`$76.60/mo`) |
| **`open-webui/open-webui`** | `aws-codebuild` (`$155.42/mo` • 2x:`False`) | `dependency_install` (`$87.13/mo`) | `test-heavy` (`0` • `$31.18/mo` • `larger-16-core`) | `python-uv-pytest` (`$46.78/mo`) |
| **`mendableai/firecrawl`** | `github-actions-team` (`$730.09/mo` • 2x:`False`) | `dependency_install` (`$681.01/mo`) | `compile-heavy` (`0` • `$24.68/mo` • `larger-8-core`) | `rust-cargo` (`$793.62/mo`) |

### Part 1F: 7 Primary Repositories — 4 FinOps Unit Economics, Anomaly/Timeout, Registry & Fleet SLA Models (`M21–M24`)

| Repository | M21: Cost / Merged PR (`$/Dev/Mo`) | M22: Projected EOM (`Missing Timeouts`) | M23: Container Images (`Registry $/mo`) | M24: Est. P95 Queue (`Idle Warm Pool $/mo`) |
| :--- | :---: | :---: | :---: | :---: |
| **`astral-sh/uv`** | `$2.99` (`$9.52/dev`) | `$323.71/mo` (`79` jobs) | `7` (`$47.64/mo`) | `115.0s` (`$0.00/mo`) |
| **`denoland/deno`** | `$93.39` (`$25.53/dev`) | `$10,109.35/mo` (`10` jobs) | `0` (`$0.00/mo`) | `589.0s` (`$0.00/mo`) |
| **`ggml-org/llama.cpp`** | `$29.81` (`$16.63/dev`) | `$3,226.86/mo` (`118` jobs) | `9` (`$61.28/mo`) | `523.0s` (`$420.82/mo`) |
| **`immich-app/immich`** | `$9.08` (`$16.12/dev`) | `$983.13/mo` (`74` jobs) | `10` (`$68.10/mo`) | `235.0s` (`$0.00/mo`) |
| **`langgenius/dify`** | `$2.83` (`$8.28/dev`) | `$306.41/mo` (`61` jobs) | `9` (`$61.28/mo`) | `0.0s` (`$0.00/mo`) |
| **`open-webui/open-webui`** | `$1.73` (`$9.36/dev`) | `$187.10/mo` (`8` jobs) | `11` (`$74.92/mo`) | `0.0s` (`$0.00/mo`) |
| **`mendableai/firecrawl`** | `$16.29` (`$11.76/dev`) | `$1,763.61/mo` (`69` jobs) | `6` (`$40.82/mo`) | `37.0s` (`$0.00/mo`) |

---

## Part 2: 10 Fresh World-Scale GitHub Repositories — Core KPIs & 3-Mode Performance

| Repository | Category | WF / Def / Exp Jobs | Billed Mins/Run | Gross Monthly Compute | Free-Tier Burn % | Monthly Dev Wait (`$65/hr`) | Engine (`ms`) | CLI (`ms`) | Workflow (`ms`) | MCP 4-RPC (`ms`) |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **`microsoft/vscode`** | World-Scale OSS (VS Code IDE) | `17` / `87` / `90` | `256.66m` | **`$707.95/mo`** | `1286.1%` | `$2,720.68/mo` (`36.49m`) | `21.23` | `27.05` | `36.44` | `474.46` |
| **`flutter/flutter`** | World-Scale OSS (Flutter SDK) | `26` / `29` / `29` | `63.00m` | **`$168.57/mo`** | `1404.6%` | `$769.30/mo` (`4.1m`) | `8.60` | `13.59` | `11.76` | `467.42` |
| **`ollama/ollama`** | World-Scale OSS (Local LLM Runner) | `7` / `29` / `74` | `275.00m` | **`$2,323.53/mo`** | `13521.3%` | `$2,551.81/mo` (`13.6m`) | `6.67` | `15.24` | `11.82` | `446.37` |
| **`huggingface/transformers`** | World-Scale OSS (ML Transformers) | `60` / `155` / `203` | `922.44m` | **`$1,810.17/mo`** | `4738.0%` | `$5,499.53/mo` (`29.31m`) | `40.39` | `48.11` | `31.08` | `308.50` |
| **`vercel/next.js`** | World-Scale OSS (Next.js Framework) | `29` / `53` / `54` | `154.00m` | **`$553.56/mo`** | `2035.5%` | `$2,943.97/mo` (`15.69m`) | `16.87` | `26.13` | `26.92` | `290.45` |
| **`langchain-ai/langchain`** | World-Scale OSS (Agentic Framework) | `27` / `41` / `43` | `111.00m` | **`$89.27/mo`** | `743.9%` | `$1,238.38/mo` (`17.1m`) | `13.85` | `21.18` | `17.98` | `297.74` |
| **`n8n-io/n8n`** | World-Scale OSS (Workflow Automation) | `115` / `209` / `248` | `821.10m` | **`$987.75/mo`** | `4837.9%` | `$2,893.31/mo` (`22.9m`) | `85.53` | `91.70` | `49.88` | `186.94` |
| **`supabase/supabase`** | World-Scale OSS (Postgres Cloud) | `60` / `74` / `83` | `173.33m` | **`$482.61/mo`** | `655.2%` | `$2,287.25/mo` (`12.19m`) | `40.92` | `50.03` | `23.15` | `161.42` |
| **`home-assistant/core`** | World-Scale OSS (Home Automation) | `19` / `73` / `87` | `383.00m` | **`$499.97/mo`** | `4189.3%` | `$6,075.57/mo` (`40.39m`) | `35.09` | `44.59` | `38.02` | `185.83` |
| **`pydantic/pydantic`** | World-Scale OSS (Python Validation) | `10` / `58` / `158` | `657.10m` | **`$3,232.95/mo`** | `26766.6%` | `$2,533.05/mo` (`13.5m`) | `7.13` | `13.00` | `28.65` | `154.98` |

### Part 2B: 10 Fresh World-Scale Repositories — 6 Core CI/CD Invoice Components (`$/mo`)

| Repository | C1: Rounding Tax | C2: Self-Hosted EC2 (`Spot $/mo`) | C3: Artifact (`90d` -> `S3 14d`) | C4: Parallelism Tax | C5: Log Profile (`External 90d`) | C6: Egress (`NAT Worst` -> `VPC+Cache`) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **`microsoft/vscode`** | `$115.09` | `c5.2xlarge (8 vCPU / 16 GB)` (`$153.73`) | `$83.39` -> `$0.93` | `$510.00` | Rust / cargo test (0.6-2.0 MB/build) (`$0.00`) | `$228.69` -> `$10.89` |
| **`flutter/flutter`** | `$42.31` | `m5.xlarge (4 vCPU / 16 GB)` (`$62.03`) | `$243.56` -> `$2.73` | `$0.00` | Node / npm / Vitest (0.2-0.8 MB/build) (`$0.00`) | `$0.00` -> `$0.00` |
| **`ollama/ollama`** | `$188.22` | `c5.4xlarge (16 vCPU / 32 GB)` (`$686.95`) | `$243.56` -> `$2.73` | `$510.00` | iOS / xcodebuild (2.0-8.0 MB/build) (`$0.00`) | `$0.00` -> `$0.00` |
| **`huggingface/transformers`** | `$98.28` | `c5.2xlarge (8 vCPU / 16 GB)` (`$533.32`) | `$137.53` -> `$1.54` | `$510.00` | Python / pytest (0.3-1.2 MB/build) (`$0.00`) | `$866.22` -> `$41.25` |
| **`vercel/next.js`** | `$106.02` | `c5.4xlarge (16 vCPU / 32 GB)` (`$126.56`) | `$171.17` -> `$1.92` | `$0.00` | Rust / cargo test (0.6-2.0 MB/build) (`$132.85`) | `$0.00` -> `$0.00` |
| **`langchain-ai/langchain`** | `$15.41` | `t3.medium (2 vCPU / 4 GB)` (`$44.72`) | `$0.75` -> `$0.01` | `$0.00` | Python / pytest (0.3-1.2 MB/build) (`$0.00`) | `$0.00` -> `$0.00` |
| **`n8n-io/n8n`** | `$74.09` | `c5.4xlarge (16 vCPU / 32 GB)` (`$250.65`) | `$64.32` -> `$0.72` | `$100.00` | Python / pytest (0.3-1.2 MB/build) (`$0.00`) | `$0.00` -> `$0.00` |
| **`supabase/supabase`** | `$14.83` | `c5.2xlarge (8 vCPU / 16 GB)` (`$163.91`) | `$243.56` -> `$2.73` | `$0.00` | Node / npm / Vitest (0.2-0.8 MB/build) (`$0.00`) | `$0.00` -> `$0.00` |
| **`home-assistant/core`** | `$59.98` | `m6g.xlarge (Arm 4 vCPU / 16 GB)` (`$117.98`) | `$108.28` -> `$1.21` | `$100.00` | Python / pytest (0.3-1.2 MB/build) (`$0.00`) | `$0.00` -> `$0.00` |
| **`pydantic/pydantic`** | `$246.23` | `m5.xlarge (4 vCPU / 16 GB)` (`$909.48`) | `$243.56` -> `$2.73` | `$510.00` | Rust / cargo test (0.6-2.0 MB/build) (`$0.00`) | `$1,249.21` -> `$59.49` |

### Part 2C: 10 Fresh World-Scale Repositories — 5 Hidden Payroll & Pipeline Hygiene Cost Models (`$/mo`)

| Repository | H1: 40% Context-Switch Payroll Loss | H2: Rerun Flake Cost (`12%`) | H3: Cache Coverage (`Unrealized Savings`) | H4: Combined Flake Tax (`+ Triage`) | H5: Missing `cancel-in-progress` Waste | H5: Missing Path-Filter Savings |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **`microsoft/vscode`** | `$2,720.68/mo` | `$453.71/mo` | `31/90` (`$30.19/mo`) | `$1,361.13/mo` | `5` wf (`$60.48/mo`) | `3` wf (`$137.52/mo`) |
| **`flutter/flutter`** | `$769.30/mo` | `$196.72/mo` | `3/29` (`$6.52/mo`) | `$590.16/mo` | `12` wf (`$19.36/mo`) | `7` wf (`$14.55/mo`) |
| **`ollama/ollama`** | `$2,551.81/mo` | `$310.14/mo` | `43/74` (`$342.94/mo`) | `$930.42/mo` | `4` wf (`$219.01/mo`) | `1` wf (`$263.61/mo`) |
| **`huggingface/transformers`** | `$5,499.53/mo` | `$576.18/mo` | `5/203` (`$275.29/mo`) | `$1,728.54/mo` | `29` wf (`$251.90/mo`) | `31` wf (`$717.81/mo`) |
| **`vercel/next.js`** | `$2,943.97/mo` | `$436.56/mo` | `22/54` (`$9.83/mo`) | `$1,309.68/mo` | `0` wf (`$0.00/mo`) | `2` wf (`$90.41/mo`) |
| **`langchain-ai/langchain`** | `$1,238.38/mo` | `$192.55/mo` | `7/43` (`$13.25/mo`) | `$577.65/mo` | `6` wf (`$3.51/mo`) | `7` wf (`$28.06/mo`) |
| **`n8n-io/n8n`** | `$2,893.31/mo` | `$484.80/mo` | `124/248` (`$64.35/mo`) | `$1,454.40/mo` | `29` wf (`$82.23/mo`) | `18` wf (`$72.35/mo`) |
| **`supabase/supabase`** | `$2,287.25/mo` | `$428.67/mo` | `48/83` (`$13.79/mo`) | `$1,286.01/mo` | `13` wf (`$8.43/mo`) | `13` wf (`$29.53/mo`) |
| **`home-assistant/core`** | `$6,075.57/mo` | `$430.60/mo` | `21/87` (`$50.23/mo`) | `$1,291.80/mo` | `0` wf (`$0.00/mo`) | `0` wf (`$0.00/mo`) |
| **`pydantic/pydantic`** | `$2,533.05/mo` | `$358.01/mo` | `64/158` (`$628.72/mo`) | `$1,074.03/mo` | `4` wf (`$384.78/mo`) | `6` wf (`$1,292.11/mo`) |

### Part 2D: 10 Fresh World-Scale Repositories — 5 Dynamic Team-Stage & Pipeline-Shape Cost Models

| Repository | S1: Inferred Team Stage (`Devs` • `Mac mini Payback`) | S2: Recoverable Waste (`Platform Eng ROI %`) | S3: Compliance Controls (`Residency` • `1yr SIEM`) | S4: Pipeline Shape (`Units` • `Tool` • `Affected Savings`) | S5: Setup Share (`Shared Base Savings` • `Unpinned`) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`microsoft/vscode`** | `scaleup (25-100 devs)` (`29` devs • `0.00m`) | `$1,412.70/mo` (`8.56%`) | `2` (`1.00x` • `$22.14/mo`) | `monorepo` (`6` • `path-filters-only` • `$247.78/mo`) | `45.0%` (`$191.15/mo` • `0`) |
| **`flutter/flutter`** | `startup-seed-series-a (6-15 devs)` (`13` devs • `16.16m`) | `$424.15/mo` (`2.57%`) | `0` (`1.00x` • `$0.00/mo`) | `monorepo` (`3` • `path-filters-only` • `$59.00/mo`) | `45.0%` (`$45.52/mo` • `0`) |
| **`ollama/ollama`** | `scaleup (25-100 devs)` (`74` devs • `0.49m`) | `$1,716.61/mo` (`10.40%`) | `3` (`1.00x` • `$74.49/mo`) | `multi-service-microservices` (`2` • `path-filters-only` • `$0.00/mo`) | `38.1%` (`$531.58/mo` • `0`) |
| **`huggingface/transformers`** | `scaleup (25-100 devs)` (`194` devs • `0.00m`) | `$3,080.77/mo` (`18.67%`) | `3` (`1.00x` • `$34.06/mo`) | `monorepo` (`3` • `path-filters-only` • `$633.56/mo`) | `45.0%` (`$488.75/mo` • `30`) |
| **`vercel/next.js`** | `scaleup (25-100 devs)` (`31` devs • `0.00m`) | `$1,365.33/mo` (`8.27%`) | `2` (`1.00x` • `$13.28/mo`) | `monorepo` (`5` • `turborepo` • `$0.00/mo`) | `45.0%` (`$149.46/mo` • `0`) |
| **`langchain-ai/langchain`** | `startup-seed-series-a (6-15 devs)` (`10` devs • `0.00m`) | `$563.12/mo` (`3.41%`) | `2` (`1.00x` • `$7.21/mo`) | `monorepo` (`5` • `custom-affected-graph` • `$0.00/mo`) | `45.0%` (`$24.10/mo` • `0`) |
| **`n8n-io/n8n`** | `scaleup (25-100 devs)` (`85` devs • `0.00m`) | `$1,488.01/mo` (`9.02%`) | `5` (`1.00x` • `$41.61/mo`) | `monorepo` (`15` • `turborepo` • `$0.00/mo`) | `41.3%` (`$244.76/mo` • `0`) |
| **`supabase/supabase`** | `scaleup (25-100 devs)` (`37` devs • `0.00m`) | `$1,117.56/mo` (`6.77%`) | `1` (`1.00x` • `$9.28/mo`) | `monorepo` (`21` • `path-filters-only` • `$168.91/mo`) | `45.0%` (`$130.30/mo` • `0`) |
| **`home-assistant/core`** | `scaleup (25-100 devs)` (`53` devs • `0.00m`) | `$2,255.87/mo` (`13.67%`) | `5` (`1.00x` • `$14.60/mo`) | `multi-service-microservices` (`0` • `none` • `$0.00/mo`) | `45.0%` (`$134.99/mo` • `0`) |
| **`pydantic/pydantic`** | `scaleup (25-100 devs)` (`172` devs • `0.46m`) | `$2,824.40/mo` (`17.12%`) | `2` (`1.00x` • `$38.88/mo`) | `monorepo` (`3` • `none` • `$2,343.89/mo`) | `45.0%` (`$872.90/mo` • `0`) |

### Part 2E: 10 Fresh World-Scale Repositories — 4 Calculator & Stack Intelligence Pillars (`P17–P20`)

| Repository | P17: Cheapest Vendor TCO (`2x Migration Rule`) | P18: Best First Phase (`Reducible $/mo`) | P19: Compute Profile (`Larger` • `ARM64 Savings` • `Best Tier`) | P20: Stack Archetype (`Stack Savings $/mo`) |
| :--- | :---: | :---: | :---: | :---: |
| **`microsoft/vscode`** | `azure-pipelines` (`$280.00/mo` • 2x:`False`) | `dependency_install` (`$303.27/mo`) | `compile-heavy` (`21` • `$153.03/mo` • `larger-8-core`) | `rust-cargo` (`$318.58/mo`) |
| **`flutter/flutter`** | `aws-codebuild` (`$151.52/mo` • 2x:`False`) | `dependency_install` (`$74.56/mo`) | `compile-heavy` (`0` • `$19.15/mo` • `larger-8-core`) | `flutter-dart-mobile` (`$59.00/mo`) |
| **`ollama/ollama`** | `azure-pipelines` (`$640.00/mo` • 2x:`False`) | `dependency_install` (`$806.33/mo`) | `compile-heavy` (`2` • `$53.27/mo` • `larger-8-core`) | `cpp-cmake-ninja` (`$418.24/mo`) |
| **`huggingface/transformers`** | `github-actions-team` (`$1,349.08/mo` • 2x:`False`) | `dependency_install` (`$824.23/mo`) | `compile-heavy` (`1` • `$94.76/mo` • `larger-8-core`) | `cpp-cmake-ninja` (`$814.58/mo`) |
| **`vercel/next.js`** | `azure-pipelines` (`$280.00/mo` • 2x:`False`) | `clone_checkout` (`$107.87/mo`) | `compile-heavy` (`7` • `$152.06/mo` • `larger-8-core`) | `rust-cargo` (`$83.03/mo`) |
| **`langchain-ai/langchain`** | `aws-codebuild` (`$73.89/mo` • 2x:`False`) | `dependency_install` (`$43.57/mo`) | `test-heavy` (`0` • `$14.88/mo` • `larger-16-core`) | `python-uv-pytest` (`$22.32/mo`) |
| **`n8n-io/n8n`** | `azure-pipelines` (`$760.00/mo` • 2x:`False`) | `dependency_install` (`$272.82/mo`) | `io-bound` (`0` • `$91.70/mo` • `standard-2-core`) | `python-uv-pytest` (`$246.94/mo`) |
| **`supabase/supabase`** | `github-actions-team` (`$208.63/mo` • 2x:`False`) | `dependency_install` (`$184.13/mo`) | `io-bound` (`0` • `$13.10/mo` • `larger-4-core`) | `node-typescript-vitest` (`$144.78/mo`) |
| **`home-assistant/core`** | `aws-codebuild` (`$418.43/mo` • 2x:`False`) | `dependency_install` (`$202.85/mo`) | `io-bound` (`0` • `$83.67/mo` • `larger-4-core`) | `python-uv-pytest` (`$124.99/mo`) |
| **`pydantic/pydantic`** | `azure-pipelines` (`$1,480.00/mo` • 2x:`False`) | `dependency_install` (`$1,160.63/mo`) | `compile-heavy` (`0` • `$215.22/mo` • `larger-4-core`) | `rust-cargo` (`$484.94/mo`) |

### Part 2F: 10 Fresh World-Scale Repositories — 4 FinOps Unit Economics, Anomaly/Timeout, Registry & Fleet SLA Models (`M21–M24`)

| Repository | M21: Cost / Merged PR (`$/Dev/Mo`) | M22: Projected EOM (`Missing Timeouts`) | M23: Container Images (`Registry $/mo`) | M24: Est. P95 Queue (`Idle Warm Pool $/mo`) |
| :--- | :---: | :---: | :---: | :---: |
| **`microsoft/vscode`** | `$6.54` (`$24.41/dev`) | `$707.95/mo` (`67` jobs) | `0` (`$0.00/mo`) | `67.0s` (`$232.95/mo`) |
| **`flutter/flutter`** | `$1.56` (`$12.97/dev`) | `$168.57/mo` (`27` jobs) | `0` (`$0.00/mo`) | `0.0s` (`$0.00/mo`) |
| **`ollama/ollama`** | `$21.46` (`$31.40/dev`) | `$2,323.53/mo` (`28` jobs) | `7` (`$47.64/mo`) | `241.0s` (`$0.00/mo`) |
| **`huggingface/transformers`** | `$16.72` (`$9.33/dev`) | `$1,810.17/mo` (`155` jobs) | `34` (`$231.77/mo`) | `379.0s` (`$208.61/mo`) |
| **`vercel/next.js`** | `$5.11` (`$17.86/dev`) | `$553.56/mo` (`47` jobs) | `3` (`$20.36/mo`) | `0.0s` (`$0.00/mo`) |
| **`langchain-ai/langchain`** | `$0.82` (`$8.93/dev`) | `$89.27/mo` (`30` jobs) | `0` (`$0.00/mo`) | `0.0s` (`$0.00/mo`) |
| **`n8n-io/n8n`** | `$9.12` (`$11.62/dev`) | `$987.75/mo` (`140` jobs) | `49` (`$334.07/mo`) | `181.0s` (`$0.00/mo`) |
| **`supabase/supabase`** | `$4.46` (`$13.04/dev`) | `$482.61/mo` (`63` jobs) | `7` (`$47.64/mo`) | `0.0s` (`$0.00/mo`) |
| **`home-assistant/core`** | `$4.62` (`$9.43/dev`) | `$499.97/mo` (`51` jobs) | `5` (`$34.00/mo`) | `49.0s` (`$0.00/mo`) |
| **`pydantic/pydantic`** | `$29.87` (`$18.80/dev`) | `$3,232.95/mo` (`55` jobs) | `0` (`$0.00/mo`) | `649.0s` (`$91.24/mo`) |
