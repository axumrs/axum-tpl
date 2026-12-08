#!/usr/bin/env bash
set -euo pipefail

use_embed={{ use_embed }}
use_askama={{ use_askama }}

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$script_dir"

if [[ "$use_embed" != "true" ]]; then
    rm -rf ./assets ./src/asset.rs
fi

if [[ "$use_askama" != "true" ]]; then
    rm -rf ./templates
fi

rm -rf ./.cargo-generate-hooks ./cleanup.*