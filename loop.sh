#!/usr/bin/env bash
# One factory loop: act, check, retry, stop.
# Usage: ./loop.sh task.md
set -euo pipefail

task="$(cat "$1")"
max_tries=3
mkdir -p runs
log="runs/$(date +%Y%m%d-%H%M%S)"

# The agent may read the specs and checks, but not change them.
fingerprint() {
  { ls check.sh check-scenarios.sh openspec/config.yaml 2>/dev/null || true
    find openspec -name spec.md 2>/dev/null || true
  } | sort | while IFS= read -r f; do echo "$f $(git hash-object "$f")"; done
}

[ -z "$(git status --porcelain -- . ':!runs')" ] || { echo "Commit your work first."; exit 2; }
before="$(fingerprint)"
feedback=""

for try in $(seq 1 "$max_tries"); do
  echo "--- try $try of $max_tries"
  omp -p --max-time 600 "$task

Run ./check.sh before you finish. Do not edit the specs, openspec/config.yaml or the check scripts. If a spec looks wrong, say so and stop.
$feedback" > "$log-try$try.agent.txt" 2>&1 || echo "agent exited with an error; checking anyway"

  [ "$(fingerprint)" = "$before" ] || { echo "STOPPED: the agent changed a spec or a check"; exit 3; }

  if ./check.sh > "$log-try$try.check.txt" 2>&1; then
    echo "PASSED on try $try. Review it with: git add -N . && git diff"
    exit 0
  fi
  feedback="The last attempt failed this check:
$(tail -n 40 "$log-try$try.check.txt")"
done

echo "GAVE UP after $max_tries tries. A person should look at $log-try$max_tries.check.txt"
exit 1
