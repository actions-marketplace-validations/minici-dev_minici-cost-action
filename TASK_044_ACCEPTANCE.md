# TASK-044 Acceptance: Boundary CI Workflow

## Objective
Establish an automated CI workflow (`.github/workflows/boundary.yml`) enforcing strict repository boundary hygiene on pull requests and pushes to `main`.

## Verification Gate
- Scans `crates`, `tools`, `web`, `action.yml`, `worker.js`, and root manifests.
- Fails immediately if internal workspace names or non-public repository identifiers (`cicd-casestudy`, `software-delivery-assessment`) are present.
- Passes cleanly against the current repository state.
