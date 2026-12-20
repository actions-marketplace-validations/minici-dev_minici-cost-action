#!/usr/bin/env bash
# tools/lint_public_copy.sh — Lint public documentation and web copy for banned phrases
set -euo pipefail

BANNED_PHRASES=(
  "Switch-free"
  "Switch-powered"
  "guaranteed"
  "accurate to your bill"
  "cicdcost.com"
  "Infracost Cloud Delegated"
  "\\[IC\\]"
  "\\[Infracost\\]"
)

TARGET_DIRS=(
  "docs"
  "web"
  "README.md"
)

ERRORS=0

echo "Running public copy linter..."

for pattern in "${BANNED_PHRASES[@]}"; do
  for target in "${TARGET_DIRS[@]}"; do
    if [ -e "$target" ]; then
      matches=$(grep -rnI -E "$pattern" "$target" 2>/dev/null || true)
      if [ -n "$matches" ]; then
        echo "::error::Banned phrase '$pattern' found in $target:"
        echo "$matches"
        ERRORS=$((ERRORS + 1))
      fi
    fi
  done
done

if [ "$ERRORS" -gt 0 ]; then
  echo "Copy lint failed with $ERRORS violation(s)."
  exit 1
fi

echo "Copy lint passed: All scanned targets are clean."
exit 0
