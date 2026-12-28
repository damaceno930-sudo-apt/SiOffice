#!/usr/bin/env bash
# Portão de fase: o Carrasco só aprova se tudo aqui passar. Rodar na raiz.
set -uo pipefail
falhas=0
checar() {
  if "${@:2}" >/dev/null 2>&1; then echo "OK    $1"; else echo "FALHA $1"; falhas=$((falhas+1)); fi
}
checar "formatação" cargo fmt --all --check
checar "clippy" cargo clippy --workspace --all-targets -- -D warnings
checar "testes" cargo test --workspace
checar "uma só versão do egui" bash -c '[ "$(grep -c "^name = \"egui\"$" Cargo.lock)" = 1 ]'
echo "Falhas: $falhas"
exit $((falhas > 0))
