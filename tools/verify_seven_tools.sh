#!/usr/bin/env bash
# ==============================================================================
# MiniCI 7-Companion Reliability Tools Verification Suite (`verify_seven_tools.sh`)
# ==============================================================================
set -u

SEVEN_ROOT="${SEVEN_ROOT:-/Users/araza/personal}"
REPOS=(
  "minici-yaml-fixer"
  "minici-assertion-guard"
  "minici-tia"
  "minici-flaky"
  "minici-triage"
  "minici-bisector"
  "minici-hermit"
)

FAIL_COUNT=0

echo "================================================================================"
echo " MINICI 7-COMPANION CRATE VERIFICATION SUITE"
echo "================================================================================"

for repo in "${REPOS[@]}"; do
  dir="${SEVEN_ROOT}/${repo}"
  if [ ! -d "$dir" ]; then
    printf "%-25s %-10s %s\n" "$repo" "MISSING" "(Directory not found)"
    FAIL_COUNT=$((FAIL_COUNT + 1))
    continue
  fi

  cd "$dir"
  TEST_COUNT=0
  STATUS="PASSED"

  # Find Cargo.toml in root or crates/
  CARGO_MANIFEST=""
  if [ -f "Cargo.toml" ]; then
    CARGO_MANIFEST="Cargo.toml"
  else
    CANDIDATE=$(find crates -maxdepth 2 -name "Cargo.toml" 2>/dev/null | head -1 || true)
    if [ -n "$CANDIDATE" ]; then
      CARGO_MANIFEST="$CANDIDATE"
    fi
  fi

  if [ -n "$CARGO_MANIFEST" ]; then
    OUT=$(cargo test --manifest-path "$CARGO_MANIFEST" --quiet 2>&1)
    CODE=$?
    if [ $CODE -ne 0 ]; then
      STATUS="FAILED"
      FAIL_COUNT=$((FAIL_COUNT + 1))
    else
      PASSED_NUM=$(echo "$OUT" | grep -oE '[0-9]+ passed' | head -1 | awk '{print $1}')
      TEST_COUNT=${PASSED_NUM:-1}
    fi
  elif [ -f "pyproject.toml" ] || [ -d "tests" ]; then
    if [ -d ".venv" ]; then
      OUT=$(.venv/bin/pytest -q 2>&1)
    else
      OUT=$(pytest -q 2>&1)
    fi
    CODE=$?
    if [ $CODE -ne 0 ]; then
      STATUS="FAILED"
      FAIL_COUNT=$((FAIL_COUNT + 1))
    else
      PASSED_NUM=$(echo "$OUT" | grep -oE '[0-9]+ passed' | head -1 | awk '{print $1}')
      TEST_COUNT=${PASSED_NUM:-1}
    fi
  fi

  printf "%-25s %-10s %s tests\n" "$repo" "$STATUS" "$TEST_COUNT"
done

echo "================================================================================"
if [ $FAIL_COUNT -eq 0 ]; then
  echo "✅ ALL 7 REPOSITORIES VERIFIED (0 failures)"
  exit 0
else
  echo "❌ ${FAIL_COUNT} REPOSITORIES FAILED VERIFICATION"
  exit "$FAIL_COUNT"
fi
