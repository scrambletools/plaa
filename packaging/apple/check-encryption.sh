#!/bin/bash
# check-encryption.sh APP: fails if the app carries encryption that isn't Apple's.
set -euo pipefail

shared=$("$(dirname "$0")/shared.sh")
"$shared/check-encryption.sh" "$@"
