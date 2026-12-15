#!/usr/bin/env bash
# Run inside tools/dev/develop. Do not stage files during inventory collection.
set -euo pipefail
here=$(dirname "$0")
sha256sum --quiet -c "$here/source.sha256"
sha256sum --quiet -c "$here/inputs.sha256"
before=$(git ls-files --stage -z | sha256sum)
echo "git index before $before"
tools/dev/heavy cargo nextest run --workspace --profile full --status-level fail
after=$(git ls-files --stage -z | sha256sum)
echo "git index after $after"
test "$before" = "$after"
sha256sum --quiet -c "$here/source.sha256"
sha256sum --quiet -c "$here/inputs.sha256"
