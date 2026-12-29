# Inventário de licenças

Estado auditado em 29/12/2026, branch `fase-1`, após a reconciliação A2.

Este documento registra somente o que foi comprovado no checkout. Ele não substitui os arquivos `LICENSE`/`NOTICE` das origens e não libera distribuição.

## Código próprio

| Escopo | Licença comprovada | Evidência |
|---|---|---|
| Workspace e crates locais (`sioffice`, `si-i18n`, `si-db`, `si-theme`, `si-ui`) | Apache-2.0 | `Cargo.toml` raiz, `LICENSE` e `license.workspace = true`/`license = "Apache-2.0"` nos manifests |

## Dependências Git efetivas

| Família | Pacotes observados | Commit/origem | Licença declarada | Escolha documentada |
|---|---|---|---|---|
| WordCraft | `wordcraft-doc`, `wordcraft-docx`, `wordcraft-geom` | `storytold/wordcraft` @ `e9eecb18a2bb6430f630fa8cd52a4695115437cc` | MIT OR Apache-2.0 | Apache-2.0, pendente de preservar aviso da origem |
| GridCraft | `gridcraft-*` usados pelo app | `storytold/gridcraft` @ `d9eafe113e208b201d84011b4f2a1b250763a7cf` | MIT OR Apache-2.0 | Apache-2.0, pendente de preservar aviso da origem |
| DeckCraft | `deckcraft-*` usados pelo app | `storytold/deckcraft` @ `abfafff02fcd41fd8309e722e228db94cfff71ff` | MIT OR Apache-2.0 | Apache-2.0, pendente de preservar aviso da origem |
| PdfCraft | `pdfcraft-*` usados pelo app | `storytold/pdfcraft` @ `e3bdf0c41c4050083fde98a28635af46aff26874` | MIT OR Apache-2.0 | Apache-2.0, pendente de preservar aviso da origem |
| Craft libs/Hayro/Vello | Transitivos Git no `Cargo.lock` | quatro commits `craft-libs` registrados em `docs/THIRD_PARTY.md` | MIT OR Apache-2.0 ou Apache-2.0 OR MIT | Escolher Apache-2.0, pendente de auditoria de notices/assets |

## Expressões com alternativa copyleft

A metadata efetiva também registra:

- `self_cell`: `Apache-2.0 OR GPL-2.0-only`; a alternativa pretendida é Apache-2.0.
- `r-efi`: `MIT OR Apache-2.0 OR LGPL-2.1-or-later`; a alternativa pretendida é MIT ou Apache-2.0.

Essas escolhas ainda precisam ser transformadas em política verificável do artefato. Não há evidência, neste arquivo, de que uma distribuição tenha sido montada.

## Fontes e outros ativos

As fontes locais possuem arquivos de licença próprios em `apps/sioffice/assets/fontes/LICENSE-Inter.txt` e `LICENSE-PlusJakartaSans.txt`. Foram enumerados 34 ativos em `assets/` e `apps/sioffice/assets/`, com hash SHA-256 no inventário `docs/agentes/fase-2-3/evidencias/p1/2026-12-29-inventario-licencas.tsv`. Origem, versão e licença dos demais SVG/PNG/ícones não estão centralizadas; ficam pendentes antes de empacotar.

Não há dicionários pt_BR, fixtures externas ou cópias de repositórios em `third_party/` neste checkout.

## Método e limites

Comandos executados: `cargo metadata --format-version 1 --locked`, busca de `LICENSE*`/`NOTICE*`/`COPYING*` nos checkouts Git e enumeração com SHA-256 dos ativos. O inventário reproduzível contém 498 linhas de pacotes e 34 ativos. O resultado detalhado está em `docs/agentes/fase-2-3/evidencias/p1/2026-12-29-inventario-licencas.tsv`; os arquivos de licença e notices das origens ainda não foram preservados localmente.

## Pendências

1. Preservar `LICENSE`/`NOTICE` de cada motor, dos módulos `craft-libs` aplicáveis e dos transitivos que exigirem atribuição; a busca local não encontrou esses arquivos nos checkouts Git.
2. Gerar inventário completo por pacote, versão, source, licença escolhida, aviso requerido e presença no artefato.
3. Auditar `hayro-interpret/assets/LICENSE_FOXIT` e qualquer outro asset embutido.
4. Registrar a proveniência/licença de cada fonte, ícone, SVG, PNG e fixture distribuído.
5. Manter o GenOffice fora do build e sem cópia de código, assets ou textos.
6. Só considerar conformidade de distribuição após reconciliar manifests, lockfile, notices e artefato final.
