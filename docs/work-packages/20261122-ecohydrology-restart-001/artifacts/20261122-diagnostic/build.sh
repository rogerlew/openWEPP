#!/usr/bin/env bash
set -euo pipefail
package_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
source_dir=/workdir/.cache/openwepp/heat-receipt-validation-20261014/b-runtime-preparation-20261018-203300/successor
export OPENWEPP_B01_SOURCE_SHA256=e2a91400b7abd5091a4f50f550dcefd5f1eacfc2797543ca333a8998762c3795
(cd "$source_dir" && sha256sum --quiet -c "$package_dir/source-inputs.sha256")
cd /workdir/openWEPP-ecohydrology-restart
"$source_dir/tools/dev/develop" cargo build --offline --locked --manifest-path "$package_dir/driver/Cargo.toml"
(cd "$source_dir" && sha256sum --quiet -c "$package_dir/source-inputs.sha256")
