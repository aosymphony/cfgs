#!/usr/bin/env bash
# The scratch estate every cfgs example starts from: the run's own AO_HOME and
# AO_DATA (never an installation), an empty ao.env, cfgs's own shipped
# catalogue and the fictitious family demo's (fixtures/demo-settings.yaml).
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
: "${AO_HOME:?}" "${AO_DATA:?}"
mkdir -p "${WORK:-$AO_DATA/work}" "$AO_DATA" "${HOME:?}" "$AO_HOME/config" \
         "$AO_HOME/demo/specs/configs" "$AO_HOME/cfgs/specs/configs"
printf '# the roots of the scratch estate\n' > "$AO_HOME/config/ao.env"
cp "$here/demo-settings.yaml" "$AO_HOME/demo/specs/configs/settings.yaml"
# cfgs's own catalogue: from the checkout (specs/example/fixtures → ../../configs) when there is one
own="$here/../../configs/settings.yaml"
[ -f "$own" ] && cp "$own" "$AO_HOME/cfgs/specs/configs/settings.yaml"
exit 0
