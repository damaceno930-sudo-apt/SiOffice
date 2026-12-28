# Sentença técnica de preparação — Fases 2 e 3

**Data da auditoria:** 28/12/2026  
**Checkout:** `/home/ubuntu/SiOffice`  
**Branch:** `fase-1`  
**HEAD:** `601541b` (`feat: renderizar páginas PDF no SiPDF`)

## Sentença

As frentes têm base técnica reaproveitável, mas nenhuma demonstrou os critérios de aceite da Fase 2 ou da Fase 3. O veredito desta rodada é **Atualizar** para os Agentes 1, 2, 3.1, 3.2, 3.3, 3.4, 4, 5, 6 e 8. Não há evidência que justifique **Trocar** os motores Craft ou a direção arquitetural. Também não há evidência que permita **Manter** qualquer frente como entregue.

A Fase 2 não pode avançar formalmente. `docs/PLANO_DE_FASES.md` exige `Manter` da Fase 1 antes de iniciar a fase seguinte. O laudo P0 existente classifica a Fase 1 como bloqueada porque não há round-trip documentado no Microsoft Office e no LibreOffice.

## Evidência do checkout e dos checks locais

A árvore contém alterações locais em `NOTICE`, `crates/ui/si-theme/src/lib.rs`, `crates/ui/si-ui/src/lib.rs`, `docs/DECISOES.md`, `docs/LICENCAS.md` e `docs/THIRD_PARTY.md`, além do ADR-0022 e dos relatórios desta rodada. Não foram feitas alterações de código nesta auditoria.

Foram executados nesta sentença, na toolchain declarada:

| Verificação | Resultado observado |
|---|---|
| `rustc --version` | `1.95.0 (59807616e 2026-04-14)` |
| `cargo --version` | `1.95.0 (f2d3ce0bd 2026-03-21)` |
| `cargo fmt --all --check` | Passou |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passou, com avisos de patches `hayro-cmap`, `hayro-postscript`, `kurbo` e `linesweeper` não usados |
| `cargo test --workspace` | Passou: testes locais do workspace concluídos sem falha |
| `bash -n scripts/auditar.sh` | Passou |
| `git diff --check` | Passou |
| `./scripts/auditar.sh` | Não foi usado como nova decisão de aceite; o script oculta a saída dos comandos. A execução individual acima é a evidência desta sentença |

O relatório `06-build.md` registra uma falha anterior em `si-ui::testes::pdf_escuro_usa_grafite`. A execução atual não reproduziu essa falha, pois o teste passou com a implementação local presente. Isso corrige o estado factual do check local, mas não aprova interoperabilidade, preservação, acessibilidade ou comparação visual.

## Julgamento por frente

| Frente | Veredito | Evidência real | Determinação |
|---|---|---|---|
| Agente 1 — arquitetura | **Atualizar** | A separação desejada está documentada, mas `apps/sioffice` ainda concentra UI, I/O, transformação e serialização. Os módulos chamam diretamente WordCraft, GridCraft, DeckCraft e PdfCraft. | Manter a direção de adaptadores/serviços sem `egui`; extrair os contratos antes de ligar comandos e motores. |
| Agente 2 — licenças e terceiros | **Atualizar** | `third_party/` não existe; os commits documentados divergem dos manifests para WordCraft, DeckCraft e PdfCraft; `NOTICE` não contém os avisos das dependências; `self_cell` e `r-efi` têm alternativas GPL/LGPL que exigem escolha verificável. | Reconciliar manifests, lockfile, commits, `THIRD_PARTY.md`, `LICENCAS.md`, `NOTICE`, fontes, ativos e notices transitivos. Distribuição permanece bloqueada. |
| Agente 3.1 — SiPlanilhas | **Atualizar** | O código usa grade fixa de 8×20, lê apenas a primeira aba, recria workbook mínimo e traduz fórmulas por substituição textual. Os três testes existentes cobrem somente casos simples do próprio motor. | Manter GridCraft como hipótese de motor; criar serviço preservável, dimensões reais, múltiplas abas, testes hostis e round-trip externo. |
| Agente 3.2 — SiTexto | **Atualizar** | `plain_text` e `Document::from_text` achatam DOCX em `String`; runs, estilos, tabelas e propriedades não editadas não são preservados. Negrito e itálico são rótulos sem comando e sem seleção semântica. | Confirmar a API efetiva do WordCraft e implementar o menor modelo preservável de parágrafos/runs antes de habilitar formatação. |
| Agente 3.3 — SiApresentação | **Atualizar** | O modelo local é `Vec<(String, String)>`; a importação agrega textos e a exportação reconstrói apresentação nova. Objetos, layouts, imagens, formas e atributos não editados são perdidos. | Manter DeckCraft como dependência candidata; substituir o achatamento por adaptador/modelo rico e provar round-trip de PPTX. |
| Agente 3.4 — SiPDF | **Atualizar** | Há validação, renderização e navegação sequencial. Não há modelo mutável, miniaturas, estrutura, anotações persistíveis ou salvar edição do PDF aberto; “Editar Texto”, “Marca-texto” e “Assinar” são inertes. | Manter a fatia de leitura/renderização; separar serviço PDF da UI e só adicionar anotações/estrutura após API, licença e round-trip comprovados. |
| Agente 4 — identidade e acessibilidade | **Atualizar** | A paleta e alguns testes de contraste existem. Faltam tokens semânticos usados pelas telas, foco verificável, nome/papel/estado, teclado, i18n completo e origem por ativo. | Manter a paleta aprovada; completar tokens, componentes, i18n, WCAG real e inventário de ativos. |
| Agente 5 — QA | **Atualizar** | O checklist identifica corretamente os bloqueios, mas não há fixtures licenciadas, logs externos, hashes, entradas hostis executadas ou round-trip Office/LibreOffice. | Manter o checklist como critério; executar e arquivar cada evidência, sem converter teste local em prova externa. |
| Agente 6 — build/CI | **Atualizar** | O workspace e o portão local passam. O CI só executa o portão mínimo Linux, oculta logs detalhados e não cobre fixtures, licenças, ativos, Office/LibreOffice, Windows ou instaladores. | Manter Rust 1.95 e o portão rápido; ampliar CI somente em mudança própria depois dos contratos e fixtures. Não empacotar. |
| Agente 8 — telas | **Atualizar** | Não há protótipos HTML aprovados, resolução/DPI de referência ou capturas lado a lado. A ribbon é estática; SiPDF não tem barra dupla, painel lateral ou inspetor; recentes são exibidos como estado fixo. | Manter o shell inicial como ponto de partida; obter referência aprovada e produzir comparação visual, comandos, i18n e acessibilidade antes do aceite. |

## Alterações desta rodada

O ADR-0022 é uma boa base normativa: define IDs estáveis, estados `suportado`/`parcial`/`não suportado`, erros semânticos, preservação, salvamento seguro e a fronteira UI–serviço–adaptador. Ele permanece **proposto** e não prova implementação. A matriz nele contida deve continuar refletindo o estado parcial atual.

`si-theme` ampliou tokens e adicionou testes de contraste. Isso é uma atualização válida, mas os tokens ainda não estão demonstrados nas telas reais. `si-ui` adicionou `CommandId`, `Capacidade`, `BotaoComando` e ribbon de composição. Isso reduz o risco de acoplamento visual, mas não implementa despacho comum para menu, atalho, automação ou CLI/MCP, nem fornece evidência de acessibilidade.

As alterações de `NOTICE`, `docs/LICENCAS.md` e `docs/THIRD_PARTY.md` melhoram a honestidade documental ao declarar lacunas. Elas não fecham conformidade: os notices de origem continuam ausentes e `third_party/` continua inexistente. O código e a documentação não devem anunciar distribuição aprovada.

## Pendências que impedem o próximo portão

1. Produzir fixtures sintéticas ou licenciadas de DOCX, XLSX, PPTX e PDF, com origem, licença e hash.
2. Executar abrir → editar → salvar como cópia → reabrir e comparar modelo normalizado por capacidade.
3. Executar e registrar o round-trip no LibreOffice, com versão, arquivo, operação, resultado e reparos.
4. Executar o mesmo corpus no Microsoft Office em ambiente autorizado, com versão, operação, resultado e reparos.
5. Reconciliar commits efetivos, lockfile, documentação de terceiros, LICENSE/NOTICE e ativos.
6. Migrar mensagens para `si-i18n`, desabilitar ações inertes e testar comandos fora da UI quando houver ponto de entrada.
7. Disponibilizar protótipos aprovados e capturas lado a lado com resolução, DPI e estado de dados fixados.
8. Executar casos hostis e salvamento seguro sem pânico, saída parcial ou sobrescrita implícita.

## P0 — estado final desta sentença

**P0: BLOQUEADO.** A ausência de Office/LibreOffice round-trip documentado impede o fechamento da Fase 1 e impede a abertura formal da Fase 2. O portão local verde não substitui essa evidência. Esta sentença não declara P0 fechado, não emite `Manter` para a Fase 1 e não autoriza implementação de Fase 2 como fase liberada.
