#!/usr/bin/env sh
# Refreshes the RHO fixtures. Needs the proxy running locally (cd apps/molecular-clock/proxy && npm run dev).
set -eu

proxy="${PROXY:-http://127.0.0.1:8787}"
out="$(dirname "$0")/../apps/molecular-clock/tests/fixtures"
species="homo_sapiens pan_troglodytes macaca_mulatta mus_musculus rattus_norvegicus canis_lupus_familiaris bos_taurus monodelphis_domestica gallus_gallus danio_rerio"
prune=$(printf 'prune_species=%s;' $species)

curl -sf "$proxy/v1/orthologs/RHO?set=vertebrates" > "$out/rho_orthologs.json"
curl -sf -H "Accept: text/x-nh" \
  "https://rest.ensembl.org/genetree/member/symbol/homo_sapiens/RHO?nh_format=simple;${prune}" \
  > "$out/rho_ensembl_genetree.nwk"

echo "wrote $out/rho_orthologs.json and $out/rho_ensembl_genetree.nwk"
