# TASK 004 + 005: Site claims acceptance criteria

Scope: edit only `web/` files and `README.md`, plus `tests/site_claims_test.py` and this file.

- A1. No `minici notify` command appears in `web/` or `README.md`. The command does not exist in `crates/minici/src/main.rs`.
- A2. The text "Dry-Run Only" does not appear next to `shrink`, `accelerate`, or `migrate`. Real behavior is `--write` / `--apply` gated.
- A3. Paid prices are only `$1/mo` (Starter), `$10/mo` (Pro), `$30/mo` (Team). No `$29`, `$40`, or other paid price in `web/` or `README.md`. Source: `minici-launch-hq/docs/03_COMMERCIAL_PACKAGING_PRICING_AND_ROI.md`.
- A4. Pro-only, Labs, or unmerged tools (tia, hermit, assertion-guard, flaky, triage, bisector, yaml-fixer) are not listed as paid Enterprise features in the pricing table. They may appear under a "Labs / Roadmap" heading.
- A5. Hardcoded live-demo dollar or minute figures on the home page (`+$402.69`, `ENG-842`, `$814.20`, `-$1,240/mo`) are removed or backed by a repo file that produces them. Removed items get a neutral phrase, not a new number.
- A6. `tests/site_claims_test.py` (python3 unittest, stdlib only) asserts A1 to A5 by reading the files. It fails before the change and passes after.
