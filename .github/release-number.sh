#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Run from the repository root. Read the base from the same commit as the count.
set -euo pipefail
if [[ "$(git rev-parse --is-shallow-repository)" != false ]]; then
    echo "A release needs the full commit history." >&2
    exit 1
fi
base="$(git show HEAD:.github/release-base)"
count="$(git rev-list --count HEAD)"
if [[ ! "$base" =~ ^(0|[1-9][0-9]{0,8})$ || ! "$count" =~ ^[1-9][0-9]{0,8}$ ]]; then
    echo "Invalid release base or commit count." >&2
    exit 1
fi
echo "$((base + count))"
