#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

failed=()
for script in */build.sh; do
    mod="$(dirname "$script")"
    echo "== $mod"
    if ! "./$script"; then
        failed+=("$mod")
    fi
done

if (( ${#failed[@]} )); then
    echo "failed: ${failed[*]}" >&2
    exit 1
fi
