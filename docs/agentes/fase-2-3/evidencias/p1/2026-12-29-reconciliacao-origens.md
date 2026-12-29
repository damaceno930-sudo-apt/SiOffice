# Portão P1 — reconciliação de origens A2

**Data:** 29/12/2026  
**Branch:** `fase-1`  
**Escopo:** alinhar `Cargo.toml`, `Cargo.lock`, `docs/THIRD_PARTY.md` e `scripts/importar-bases.sh` sem copiar código ou alterar upstream.

## Commits efetivos no Cargo

| Motor | Pacotes usados | Origem | Commit |
|---|---|---|---|
| WordCraft | `wordcraft-doc`, `wordcraft-docx` | `https://github.com/storytold/wordcraft` | `e9eecb18a2bb6430f630fa8cd52a4695115437cc` |
| GridCraft | `gridcraft-calc`, `gridcraft-core`, `gridcraft-model`, `gridcraft-xlsx` | `https://github.com/storytold/gridcraft` | `d9eafe113e208b201d84011b4f2a1b250763a7cf` |
| DeckCraft | `deckcraft-model`, `deckcraft-pptx` | `https://github.com/storytold/deckcraft` | `abfafff02fcd41fd8309e722e228db94cfff71ff` |
| PdfCraft | `pdfcraft-cos`, `pdfcraft-create`, `pdfcraft-render` | `https://github.com/storytold/pdfcraft` | `e3bdf0c41c4050083fde98a28635af46aff26874` |

A verificação foi feita por inspeção de `apps/sioffice/Cargo.toml`, `Cargo.lock`, `docs/THIRD_PARTY.md` e `cargo metadata`. Os quatro motores permanecem como dependências Git; não foi criada uma árvore `third_party/` nesta mudança.

## Correções aplicadas

- `scripts/importar-bases.sh` passou a usar os mesmos commits efetivos do Cargo.
- O script deixou de executar `git commit` implicitamente.
- O script deixou de adicionar GenOffice como submódulo.
- O script agora não substitui um destino `third_party/<motor>` já existente.
- GenOffice continua apenas como fallback de interoperabilidade documentado e fora do build.
- `docs/THIRD_PARTY.md` foi atualizado para registrar o estado reconciliado e as pendências de LICENSE/NOTICE.

## Limitações que permanecem abertas

- LICENSE/NOTICE dos commits efetivos e dos transitivos ainda não foram copiados/preservados no repositório.
- A escolha formal entre dependências Git e espelhamento em `third_party/` ainda não foi encerrada para distribuição.
- A auditoria de ativos, fontes, ícones, fixtures e `hayro-interpret/assets/LICENSE_FOXIT` permanece pendente.
- Esta evidência não fecha o Portão P1 nem o P0; ela conclui apenas a correção documental/operacional A2.
