#!/usr/bin/env bash
# Importa as bases do SiOffice. Rodar na raiz do repositório, com a árvore limpa.
# Os commits abaixo devem permanecer alinhados aos manifests efetivos do Cargo.
set -euo pipefail

# Família Craft (MIT OU Apache-2.0): código-base dos motores. Histórico comprimido (--squash).
importar() {
  local destino="third_party/$1"
  if [[ -e "$destino" ]]; then
    echo "já existe: $destino" >&2
    return 0
  fi
  git subtree add --prefix="$destino" "https://github.com/storytold/$1" "$2" --squash
}
importar wordcraft e9eecb18a2bb6430f630fa8cd52a4695115437cc
importar gridcraft d9eafe113e208b201d84011b4f2a1b250763a7cf
importar deckcraft abfafff02fcd41fd8309e722e228db94cfff71ff
importar pdfcraft  e3bdf0c41c4050083fde98a28635af46aff26874

# GenOffice é apenas fallback de interoperabilidade documentado; não entra no
# workspace, no build, em third_party nem como submódulo deste repositório.
# O script nunca executa git commit automaticamente.
