#!/usr/bin/env bash
# Fails if any OpenSpec scenario has no test that uses its name.
# Usage: ./check-scenarios.sh [tests-folder]
set -euo pipefail
tests="${1:-tests}"
[ -d "$tests" ] || { echo "No tests folder: $tests"; exit 1; }

names="$(find openspec/specs openspec/changes -name spec.md -not -path '*/archive/*' \
  -exec sed -n 's/^#### Scenario: *//p' {} + | tr -d '\r' | sed 's/ *$//' | sort)"
[ -n "$names" ] || { echo "No scenarios found"; exit 1; }

missing=0
while IFS= read -r name; do
  grep -rqF -- "$name" "$tests" || { echo "NO TEST: $name"; missing=1; }
done <<< "$(echo "$names" | uniq)"

[ "$missing" -eq 0 ] && echo "All $(echo "$names" | uniq | wc -l | tr -d ' ') scenarios have a named test"
exit "$missing"
