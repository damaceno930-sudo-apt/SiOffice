# Código de terceiros (third_party)

Atualizado em 27/12/2026.

| Pasta | Origem | Commit fixado | Licença | Papel |
|---|---|---|---|---|
| third_party/wordcraft | storytold/wordcraft | b7252ea969027055ec357c0830c8fba2eb28cda4 | MIT ou Apache-2.0 | motor do SiTexto |
| third_party/gridcraft | storytold/gridcraft | d9eafe113e208b201d84011b4f2a1b250763a7cf | MIT ou Apache-2.0 | motor do SiPlanilhas |
| third_party/deckcraft | storytold/deckcraft | 5231addccf8a7b4d8b04e660adb9ff1748145231 | MIT ou Apache-2.0 | motor do SiApresentação |
| third_party/pdfcraft | storytold/pdfcraft | a6582a6916b92f26bf3511aab6063d964f52177a | MIT ou Apache-2.0 | motor do SiPDF |
| third_party/genoffice | genspark-ai/genoffice | dc8637893e21a0f5d3ee6fbf4e077fe3f5f313f3 | Apache-2.0, mais licenças de assets | referência (submódulo) |

## Regras
- Manter os arquivos LICENSE e NOTICE de cada projeto dentro da pasta.
- Marca ArtCraft (nome e logos) não é licenciada: remover nos forks (ADR-08).
- Alterações em arquivos de terceiros devem trazer aviso de modificação (Apache-2.0, seção 4b).
- Atualizar um upstream: `git subtree pull --prefix=third_party/<nome> <url> <novo-commit> --squash`.
- O GenOffice não entra no build; só se lê. Não copiar código dele sem checar a licença do arquivo.
- Os forks dependem de craft-i18n, craft-fonts, craft-pdf e craft-libs. Espelhá-los em third_party/ ao validar o build.
