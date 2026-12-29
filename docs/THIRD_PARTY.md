# Código e dependências de terceiros

Estado auditado em 29/12/2026, branch `fase-1`, antes do commit desta reconciliação.

Este arquivo descreve as origens efetivamente resolvidas pelo Cargo. Ele não afirma que os repositórios foram copiados para `third_party/`: esse diretório não existe neste checkout. Nenhum código, licença ou aviso de terceiros foi copiado nesta atualização.

## Motores diretos

| Pacotes usados | Origem efetiva | Commit efetivo | Licença declarada no manifest | Estado documental |
|---|---|---|---|---|
| `wordcraft-doc`, `wordcraft-docx` | `https://github.com/storytold/wordcraft` | `e9eecb18a2bb6430f630fa8cd52a4695115437cc` | MIT OR Apache-2.0 | Licença/NOTICE do commit ainda não preservados no repositório |
| `gridcraft-calc`, `gridcraft-core`, `gridcraft-model`, `gridcraft-xlsx` | `https://github.com/storytold/gridcraft` | `d9eafe113e208b201d84011b4f2a1b250763a7cf` | MIT OR Apache-2.0 | Licença/NOTICE do commit ainda não preservados no repositório |
| `deckcraft-model`, `deckcraft-pptx` | `https://github.com/storytold/deckcraft` | `abfafff02fcd41fd8309e722e228db94cfff71ff` | MIT OR Apache-2.0 | Licença/NOTICE do commit ainda não preservados no repositório |
| `pdfcraft-cos`, `pdfcraft-create`, `pdfcraft-render` | `https://github.com/storytold/pdfcraft` | `e3bdf0c41c4050083fde98a28635af46aff26874` | MIT OR Apache-2.0 | Licença/NOTICE do commit ainda não preservados no repositório |

Os manifests e o `Cargo.lock` também resolvem módulos transitivos da família `craft-libs` em quatro commits distintos: `c09cc994ba803972cbf7ae7f0c911035a6f43ce4`, `c7f3ca30aba60683533097983e3a3a18eace6348`, `d525cf04982a102cd219b437c96f4823b831d436` e `7c33613bb36839aa0d4a471174e29d14babd4b26`. Os pacotes Git observados declaram MIT OR Apache-2.0, ou Apache-2.0 OR MIT, nos manifests efetivos. A licença e os avisos de cada commit ainda precisam ser preservados antes de qualquer distribuição.

## Dependências com alternativas copyleft

A metadata efetiva registra escolhas permissivas disponíveis, mas o projeto ainda não possui um arquivo de política que torne essa escolha verificável no artefato:

- `self_cell`: `Apache-2.0 OR GPL-2.0-only`; usar somente a alternativa Apache-2.0.
- `r-efi`: `MIT OR Apache-2.0 OR LGPL-2.1-or-later`; usar somente MIT ou Apache-2.0.

A presença dessas expressões não foi tratada como aprovação de distribuição. Uma futura auditoria deve verificar a árvore de features e o artefato final.

## Itens fora do build

- GenOffice (`genspark-ai/genoffice`) não aparece no grafo Cargo e não está presente como submódulo neste checkout. Não copiar código, assets ou textos dele.
- Dicionários, gramática, fixtures, ícones, SVGs e PNGs de terceiros não foram adicionados. Não incorporar dados do LibreOffice/Lightproof sem licença por arquivo.

## Pendências obrigatórias antes de distribuição

1. Escolher, em mudança controlada, entre dependências Git e espelhamento auditado em `third_party/`.
2. Preservar `LICENSE` e `NOTICE` dos quatro motores, dos commits efetivos de `craft-libs` e dos transitivos que exigirem aviso.
3. Reconciliar qualquer atualização de commit entre manifests, `Cargo.lock` e este arquivo.
4. Gerar inventário por pacote, versão, origem, licença escolhida e presença no artefato; registrar fontes e ativos separadamente.
5. `scripts/importar-bases.sh` agora usa os commits efetivos dos manifests, não adiciona GenOffice e não executa `git commit`; a preservação de LICENSE/NOTICE ainda precisa ser concluída antes de distribuição.

A evidência desta atualização foi obtida com `cargo metadata --format-version 1 --locked`, inspeção de `Cargo.toml`, `apps/sioffice/Cargo.toml`, `Cargo.lock` e verificação da ausência de `third_party/`.
