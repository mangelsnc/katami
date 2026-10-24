#!/bin/sh
# Vitest exits 0 when a name pattern matches nothing, which would let a DoD
# criterion pass without running a single test (ADR 0017). The run is only a
# success when the report says a test actually matched and passed.
set -eu

test -n "${1:-}" || { echo "usage: run-one-test.sh <test name>"; exit 2; }

report=$(mktemp)
trap 'rm -f "$report"' EXIT

npx vitest run --testNamePattern "$1" --reporter=json --outputFile="$report" || true

node --input-type=commonjs -e '
const report = JSON.parse(require("node:fs").readFileSync(process.argv[1], "utf8"));
if (report.numFailedTests > 0) {
  console.error(`${report.numFailedTests} test(s) failed`);
  process.exit(1);
}
if (report.numPassedTests === 0) {
  console.error(`no test matched "${process.argv[2]}"`);
  process.exit(1);
}
console.log(`${report.numPassedTests} test(s) matched "${process.argv[2]}" and passed`);
' "$report" "$1"
