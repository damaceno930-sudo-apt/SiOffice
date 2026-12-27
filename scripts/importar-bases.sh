#!/usr/bin/env bash
# Importa as bases do SiOffice. Rodar na raiz do repositório, com a árvore limpa e ao menos um commit.
# Commits conferidos no GitHub em 27/12/2026.
set -euo pipefail

# Família Craft (MIT OU Apache-2.0): código-base dos motores. Histórico comprimido (--squash).
importar() {
  git subtree add --prefix="third_party/$1" "https://github.com/storytold/$1" "$2" --squash
}
importar wordcraft b7252ea969027055ec357c0830c8fba2eb28cda4
importar gridcraft d9eafe113e208b201d84011b4f2a1b250763a7cf
importar deckcraft 5231addccf8a7b4d8b04e660adb9ff1748145231
importar pdfcraft  a6582a6916b92f26bf3511aab6063d964f52177a

# GenOffice (Apache-2.0): só referência de produto e de IA (TypeScript/Electron).
# Entra como submódulo para não inchar o repositório; não faz parte do workspace Cargo.
git submodule add https://github.com/genspark-ai/genoffice third_party/genoffice
git -C third_party/genoffice checkout dc8637893e21a0f5d3ee6fbf4e077fe3f5f313f3
git add .gitmodules third_party/genoffice
git commit -m "chore: fixa o GenOffice como referência (somente leitura)"
