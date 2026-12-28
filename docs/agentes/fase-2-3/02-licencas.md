# Agente 2 — licenças, formatos e conformidade

**Escopo da rodada:** levantamento técnico executável das Fases 2 e 3, sem alteração de código compartilhado, sem commit e sem push.

## 1. Parecer executivo

**Status: APROVADO COM RESSALVAS para continuar desenvolvimento; NÃO APROVADO para distribuição comercial ou fechamento das Fases 2/3.**

O código próprio declara Apache-2.0 e as dependências efetivamente resolvidas usadas pelos quatro módulos declaram opções permissivas MIT/Apache-2.0. Não foi encontrada dependência obrigatória com licença GPL/AGPL/LGPL aplicada ao build atual. Porém, a conformidade documental e de redistribuição está incompleta e contraditória:

- `third_party/` não existe no checkout atual, apesar de `docs/THIRD_PARTY.md` e `scripts/importar-bases.sh` afirmarem que os quatro forks Craft estão importados e que o GenOffice está fixado como submódulo;
- o `NOTICE` raiz contém somente SiOffice e não reproduz os avisos dos componentes Craft nem das dependências com `NOTICE` próprio;
- `docs/LICENCAS.md` registra apenas contagens agregadas geradas anteriormente, não uma lista reproduzível por pacote, versão, origem, escolha de licença e aviso exigido;
- há pacotes resolvidos com expressão de licença alternativa contendo GPL (`self_cell: Apache-2.0 OR GPL-2.0-only`) e LGPL (`r-efi: MIT OR Apache-2.0 OR LGPL-2.1-or-later`). Isso não é por si só uma violação quando o consumidor escolhe MIT/Apache, mas exige registrar a escolha permissiva e impedir que uma automação selecione/copiei a alternativa copyleft;
- `apps/sioffice/Cargo.toml` usa commits diferentes dos commits listados para alguns forks na documentação (`wordcraft`, `deckcraft`, `pdfcraft`), portanto a matriz atual não é auditável apenas com os dados de `docs/THIRD_PARTY.md`;
- a matriz de formatos prometida no manual e em `docs/ARQUITETURA.md` é muito maior que o suporte real. O código atual cobre somente fatias de `.docx`, `.xlsx`, `.pptx` e `.pdf`, sem ODF, modelos, CSV, anotações ou edição rica comprovados.

A recomendação é **não copiar código, dados ou ativos para produção** até reconciliar os commits, preservar LICENSE/NOTICE de cada origem, gerar inventário completo e documentar a capacidade real por extensão. Para Fase 2, a conformidade visual e de fontes/ícones deve ser validada junto com o Agente 4/8; para Fase 3, cada formato e recurso deve ter capacidade explícita (`suportado`, `parcial` ou `não suportado`) e teste de round-trip.

## 2. Estado real observado

Checkout em `fase-1`, commit `601541b` (`feat: renderizar páginas PDF no SiPDF`). `git status --short` já apresentava apenas a pasta de relatórios desta rodada não rastreada. O portão local documentado pelo Agente 1 passa em `fmt`, `clippy`, testes e versão única de egui, mas esse portão não verifica licenças, NOTICE, ativos, formatos adicionais ou compatibilidade Office/LibreOffice.

O workspace inclui `apps/sioffice`, `si-i18n`, `si-db`, `si-theme` e `si-ui`; `third_party` está ausente e o workspace declara `exclude = ["third_party"]`. As dependências Craft entram diretamente por URLs Git no manifest do app e no `Cargo.lock`.

### 2.1 Matriz de componentes de origem

| Componente | Uso no checkout | Origem/commit efetivo | Licença declarada | Comercial fechado | Parecer | Obrigações e lacunas |
|---|---|---|---|---|---|---|
| SiOffice próprio | Workspace Rust e app | Código local; `Cargo.toml` workspace | Apache-2.0 | Sim, respeitando Apache-2.0 | Aprovado com ressalva | Distribuir LICENSE; definir titularidade/copyright; NOTICE próprio deve coexistir com avisos de terceiros. |
| WordCraft | `wordcraft-doc`, `wordcraft-docx` em `texto.rs` | `e9eecb18a2bb6430f630fa8cd52a4695115437cc` no manifest; difere de `b7252ea...` documentado para `third_party/wordcraft` | MIT OR Apache-2.0 | Sim, escolhendo e preservando avisos | Aprovado com ressalva | Fixar um único commit por política; guardar LICENSE/NOTICE do commit efetivo; registrar modificações se houver fork/cópia. |
| GridCraft | `gridcraft-calc`, `core`, `model`, `xlsx` em `planilha.rs` | `d9eafe113e208b201d84011b4f2a1b250763a7cf` | MIT OR Apache-2.0 | Sim | Aprovado com ressalva | Incluir LICENSE/NOTICE; auditar módulos transitivos do commit; validar que uso de `craft-libs` segue a mesma escolha. |
| DeckCraft | `deckcraft-model`, `deckcraft-pptx` em `apresentacao.rs` | `abfafff02fcd41fd8309e722e228db94cfff71ff`; difere de `5231add...` documentado para `third_party/deckcraft` | MIT OR Apache-2.0 | Sim | Aprovado com ressalva | Reconciliar commit e origem; incluir avisos do fork e transitivos; não importar imagens/temas sem licença própria. |
| PdfCraft | `pdfcraft-cos`, `create`, `render` em `pdf.rs` | `e3bdf0c41c4050083fde98a28635af46aff26874`; difere de `a6582a...` documentado para `third_party/pdfcraft` | MIT OR Apache-2.0 | Sim | Aprovado com ressalva | Auditar `craft-libs`, em especial fontes/renderização e NOTICE; não reutilizar marcas ou ícones de terceiros. |
| craft-libs / Hayro / Vello | Transitivos dos motores PDF | Vários commits Git; `hayro` e componentes declaram Apache-2.0 OR MIT | Sim, escolhendo MIT/Apache | Aprovado com ressalva | Copiar/gerar notices transitivos. Existe `hayro-interpret/assets/LICENSE_FOXIT`: confirmar se o asset é empacotado no binário e incluir seu aviso/limitações. |
| eframe, egui, egui_extras, image | UI e imagens | crates.io, versões resolvidas no metadata (`0.37.0`, `0.25.10`) | MIT OR Apache-2.0 | Sim | Aprovado com ressalva | Gerar inventário por versão; manter notices conforme política de release. |
| rusqlite | `si-db` | crates.io `0.44.0` | MIT | Sim | Aprovado | Registrar LICENSE do pacote e de recursos SQLite bundled se redistribuídos; verificar upstream/compilação bundled. |
| self_cell | Transitivo resolvido | crates.io `1.3.0` | Apache-2.0 OR GPL-2.0-only | Sim ao escolher Apache-2.0 | Aprovado com ressalva | Registrar explicitamente que a alternativa adotada é Apache-2.0; não distribuir `LICENSE-GPLv2` como licença escolhida sem análise. Verificar se o crate está no artefato final. |
| r-efi | Transitivo resolvido em dois releases | crates.io `5.3.0`, `7.2.0` | MIT OR Apache-2.0 OR LGPL-2.1-or-later | Sim ao escolher MIT/Apache | Aprovado com ressalva | Registrar escolha MIT/Apache e não LGPL; verificar plataforma/feature efetivamente empacotada. |
| GenOffice | Somente referência prevista | `dc8637893e21a0f5d3ee6fbf4e077fe3f5f313f3` documentado, mas submódulo ausente | Apache-2.0 mais licenças de assets | Não entra no build | Substituir se aparecer no build | Manter fora do workspace e não copiar código, TypeScript, Electron, assets ou textos sem auditoria arquivo a arquivo. |
| LibreOffice/dictionaries | Referência futura/dicionários previstos | Não presente no checkout | Licenças por arquivo; Lightproof tem tratamento distinto | Indeterminado até auditoria | Não usar ainda | Antes de embutir pt_BR, registrar licença de cada arquivo em `docs/THIRD_PARTY.md`; gramática só como especificação após checagem. |
| Fontes Inter e Plus Jakarta Sans | Assets UI em `apps/sioffice/assets/fontes` | Arquivos locais | SIL Open Font License 1.1 | Sim, com condições da OFL | Aprovado | Manter os dois LICENSE junto dos arquivos; documentar origem/versão; não renomear fontes reservadas nem misturar fontes não listadas em `docs/ARQUITETURA.md`. |
| Ícones e logos do SiOffice | SVG/PNG locais | `assets/identidade`, `apps/sioffice/assets` | Origem/licença não registrada por ativo nesta rodada | Indeterminado | Aprovado com ressalva | Registrar autoria/origem/licença na mesma mudança; confirmar que não há glifos de marca alheia, especialmente no SiPDF/PDF. |

### 2.2 Observações sobre a matriz existente

`docs/THIRD_PARTY.md` afirma que existem `third_party/wordcraft`, `gridcraft`, `deckcraft`, `pdfcraft` e `genoffice`, mas `find` confirmou que não existe o diretório. O texto também lista commits que não coincidem com os commits efetivamente usados pelo `apps/sioffice/Cargo.toml`. Essa divergência precisa ser corrigida antes de uma auditoria ou release; não se deve simplesmente atualizar a documentação para um commit sem guardar os arquivos de licença correspondentes.

`NOTICE` raiz contém somente:

```text
SiOffice
Copyright 2026 Alexandre Damaceno Lima Santos
```

Isso não satisfaz o plano que exige LICENSE/NOTICE das bases e os avisos de dependências na distribuição. `docs/LICENCAS.md` é útil como fotografia, mas a presença das expressões `MIT OR Apache-2.0 OR LGPL-2.1-or-later` e `Apache-2.0 OR GPL-2.0-only` mostra por que a escolha de licença e os arquivos de aviso precisam ser preservados, e não apenas contabilizados.

## 3. Formatos: conformidade declarada versus suporte real

A regra normativa é a do Manual, ADR-0021 e `docs/ARQUITETURA.md`: somente extensões abertas/universais; `.doc`, `.xls` e `.ppt` não devem ser lidos nem gravados. O código não deve anunciar capacidade apenas por extensão ou por gerar bytes válidos.

| Produto | Extensões declaradas | Estado real no código | Lacuna de conformidade |
|---|---|---|---|
| SiTexto | `.docx`, `.odt`, `.dotx`, `.ott` | `texto.rs` aceita e valida somente `.docx`; lê `plain_text` e salva `Document::from_text`, descartando formatação, estilos, tabelas e demais estruturas | Rotular `.docx` como parcial até preservar o recurso prometido; rejeitar os três formatos restantes com mensagem traduzida e matriz de capacidade. |
| SiPlanilhas | `.xlsx`, `.ods`, `.xltx`, `.ots` | `planilha.rs` lê apenas primeira aba, limita a 8 x 20 células, salva `.xlsx`; sem estilo, múltiplas abas, modelos ou ODS | Adicionar matriz de capacidade e erros explícitos; não declarar ODS/modelos suportados; proteger tradução de fórmulas contra strings/separadores. |
| SiApresentação | `.pptx`, `.odp`, `.potx`, `.otp` | `apresentacao.rs` importa/exporta título/corpo como pares de `String`; não preserva imagens, formas, estilos, layouts completos, notas ou modelos | `.pptx` é parcial; demais extensões não suportadas; round-trip precisa provar elementos não editados. |
| SiPDF | `.pdf` | `pdf.rs` valida, renderiza e cria PDF de texto; possui navegação de páginas, mas não anotações, bookmarks/estrutura, edição, miniaturas ou inspetor | Fase 3 exige lista de recursos por sistema; separar leitura/criação/edição e declarar somente o que PdfCraft comprovadamente suporta. |
| Formatos proibidos | `.doc`, `.xls`, `.ppt` | Não há adaptador dedicado observado | Manter rejeição explícita em UI/CLI/MCP, em português, e adicionar teste para impedir regressão. |

Também há mensagens fixas diretamente nos módulos (`"Use um arquivo .docx."`, `"Arquivo salvo."`, `"Primeira aba aberta, sem formatação"` etc.), em conflito com `AGENTS.md` (textos de usuário passam por `si-i18n`). Isso é principalmente uma lacuna da Fase 2, mas afeta conformidade porque mensagens de formato não suportado devem ser consistentes na interface, CLI e automação.

## 4. Arquivos exatos a alterar

Nenhum arquivo de código foi alterado nesta rodada. Os arquivos abaixo são o plano executável para os responsáveis:

### Prioridade P0 — bloquear release e reconciliar evidência

- `/home/ubuntu/SiOffice/docs/THIRD_PARTY.md`: corrigir commits para os manifests efetivos ou, preferencialmente, fixar uma política de commit único e listar arquivos LICENSE/NOTICE realmente preservados; separar código, fontes, ícones, dados e assets.
- `/home/ubuntu/SiOffice/docs/LICENCAS.md`: substituir a contagem agregada por inventário reproduzível de pacote, versão, origem, licença escolhida, licença alternativa, aviso requerido e presença no artefato final.
- `/home/ubuntu/SiOffice/NOTICE`: incorporar avisos dos quatro motores, `craft-libs`/transitivos com NOTICE, fontes e assets redistribuídos, preservando o aviso próprio.
- `/home/ubuntu/SiOffice/third_party/` (árvore a criar por importação controlada, não por cópia informal): importar apenas commits auditados e manter LICENSE/NOTICE de WordCraft, GridCraft, DeckCraft e PdfCraft; manter GenOffice como referência fora do build se realmente necessário.
- `/home/ubuntu/SiOffice/scripts/importar-bases.sh`: tornar idempotente e coerente com os commits usados pelo Cargo; impedir sucesso quando LICENSE/NOTICE ausentes; não criar commit automaticamente em script operacional.
- `/home/ubuntu/SiOffice/Cargo.toml`, `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml` e `/home/ubuntu/SiOffice/Cargo.lock`: alinhar origens/commits, eliminar dependências não usadas e documentar a seleção MIT/Apache para pacotes com alternativas copyleft.
- `/home/ubuntu/SiOffice/NOTICE` e eventual `ATTRIBUTION.md`: incluir notices transitivos exigidos, sem afirmar aprovação quando inventário não foi executado.

### Prioridade P1 — contrato de formatos e mensagens

- `/home/ubuntu/SiOffice/apps/sioffice/src/texto.rs`: trocar o modelo `String` por modelo rico/adaptador preservável; introduzir matriz explícita para `.docx`, `.odt`, `.dotx`, `.ott`; mensagens via `si-i18n`; fixtures licenciadas.
- `/home/ubuntu/SiOffice/apps/sioffice/src/planilha.rs`: separar parser/tradução de fórmula, remover limite rígido quando o contrato estiver pronto, preservar abas/estilos; declarar ODS/XLT/XLT? (modelos `.xltx`/`.ots`) somente após validar API e licença do fork.
- `/home/ubuntu/SiOffice/apps/sioffice/src/apresentacao.rs`: modelo rico de slide e preservação; matriz de `.pptx`, `.odp`, `.potx`, `.otp`; não copiar assets de temas externos sem licença.
- `/home/ubuntu/SiOffice/apps/sioffice/src/pdf.rs`: capacidade explícita de leitura/renderização/criação/anotação; verificar licença e suporte de fontes/renderizador antes de distribuir.
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`: validador de extensões permitido/proibido, erro tipado, salvar/salvar como sem sobrescrita e mensagem traduzida.
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`: catálogo de rótulos e mensagens de extensão não suportada/parcial, incluindo `.doc`, `.xls`, `.ppt` e todos os modelos.
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md`, `/home/ubuntu/SiOffice/docs/DECISOES.md` e novos ADRs: registrar matriz de capacidades, regra de round-trip, política de licença transitiva e política de ativos.

### Prioridade P2 — portão executável

- `/home/ubuntu/SiOffice/scripts/auditar.sh`: adicionar checagem reproduzível de manifests/licenças, presença de LICENSE/NOTICE de terceiros, ausência do GenOffice no build, formatos proibidos e matriz de capacidades; manter comparação visual fora de um check superficial.
- `/home/ubuntu/SiOffice/.github/workflows/ci.yml`: somente em PR próprio, conforme `AGENTS.md`, incluir etapa de inventário quando o script estiver pronto.
- `/home/ubuntu/SiOffice/apps/sioffice/assets/fontes/LICENSE-Inter.txt`, `LICENSE-PlusJakartaSans.txt`, `/home/ubuntu/SiOffice/assets/identidade/**` e assets do app: adicionar origem/versão/licença por ativo na mesma mudança, ou retirar ativos sem proveniência.

## 5. Dependências e riscos

1. **Dependência de evidência de release:** sem `third_party` e NOTICE completos não há prova de que uma distribuição obedece às condições Apache/MIT, mesmo que o build local compile.
2. **Divergência de commits:** atualizar documentação sem alinhar Cargo pode registrar uma licença de commit diferente da origem efetivamente compilada.
3. **Alternativas copyleft transitivas:** `self_cell` e `r-efi` permitem escolhas permissivas, mas a seleção precisa ser explícita e verificável; mudanças de feature podem alterar o conjunto real.
4. **Assets embutidos:** `hayro-interpret/assets/LICENSE_FOXIT` e fontes/renderizadores podem ter obrigações adicionais; verificar se são empacotados no binário/distribuição.
5. **Dicionários pt_BR:** não adicionar LibreOffice/Lightproof até mapear licença arquivo a arquivo. Dicionário, hifenização, tesauro e gramática não são uma licença única.
6. **Preservação de documentos:** o uso de `plain_text` e `Document::from_text` pode remover dados protegidos, tornando enganosa a alegação de edição/salvamento.
7. **Formatos ODF/modelos:** a documentação declara mais formatos do que o código exerce; risco de violar o requisito de não fingir sucesso.
8. **Round-trip externo:** testes de bytes/ZIP/PDF não comprovam abertura no Microsoft Office ou LibreOffice.
9. **Fontes e ícones:** a OFL das fontes está presente, mas a origem/licença dos SVG/PNG de identidade não está centralizada em registro de ativos.
10. **Script de importação:** `scripts/importar-bases.sh` executa `git commit`, contrariando o modo operacional desta rodada e dificultando automação auditável; deve ser convertido em preparação verificável, deixando commit explícito para operador.

## 6. Critérios de aceite

### Fase 2

- Inventário de ativos contém origem, versão/commit e licença de cada fonte, ícone, SVG, PNG e recurso visual distribuído.
- Nenhuma marca/ícone de terceiro permanece no SiPDF/PDF; símbolos de documento usam apenas o conjunto aprovado.
- Textos de formato e estados passam por `si-i18n`, são consistentes em UI/CLI/MCP e distinguem `suportado`, `parcial` e `não suportado`.
- As telas usam somente tokens de `si-theme`; validação WCAG inclui estados de foco/desabilitado e conteúdo não recolorido.
- Capturas lado a lado e lista de divergências comprovam o portão visual, sem confundir uma tela que compila com uma tela aprovada.

### Fase 3

- Existe matriz por produto, extensão e recurso: importação, edição, exportação, preservação e limitação.
- Cada item marcado suportado tem fixture licenciada e teste de abrir → editar → salvar → reabrir; os formatos OOXML/ODF exigidos passam por Office/LibreOffice quando o portão exigir.
- Formatos proibidos `.doc`, `.xls`, `.ppt` retornam erro localizado sem criar arquivo.
- Arquivos inválidos, ZIP truncado, XML malformado, PDF corrompido, extensão incompatível e caminho sem permissão retornam erro sem pânico.
- O artefato de distribuição contém LICENSE Apache-2.0, LICENSE/NOTICE de cada fork e transitivo exigido, OFL das fontes e notices dos ativos aplicáveis.
- A auditoria reproduz o inventário a partir de `Cargo.lock`/metadata e falha se surgir GPL/AGPL/LGPL sem escolha permissiva documentada.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `scripts/auditar.sh` passam; nenhum resultado não executado é declarado aprovado.

## 7. Testes planejados

1. `cargo metadata --format-version 1` em ambiente limpo, salvando nome, versão, source, license e manifest de cada pacote; comparar com `docs/LICENCAS.md`.
2. Teste do portão que falha quando dependência usada contém apenas GPL/AGPL/LGPL ou quando uma expressão alternativa copyleft não possui escolha MIT/Apache registrada.
3. Teste de presença e hash/commit dos LICENSE/NOTICE em `third_party`; verificar que commits do Cargo e da documentação são iguais.
4. Auditoria de conteúdo do NOTICE final, incluindo `craft-image-codecs`, `hayro`/assets, Vello, fontes OFL, e qualquer aviso que os projetos upstream exigirem.
5. Teste que GenOffice não aparece no grafo Cargo nem no artefato final.
6. Testes de extensão: cada extensão do Manual; principais entram no adaptador, adicionais retornam capacidade correta; `.doc`, `.xls`, `.ppt` sempre são rejeitados.
7. SiTexto: fixture DOCX com negrito, itálico, estilos, tabela, acentos e conteúdo desconhecido; verificar preservação e rejeição clara de ODT/modelos enquanto não implementados.
8. SiPlanilhas: fixture XLSX com múltiplas abas, estilos, números brasileiros, fórmulas, strings com vírgula/ponto-e-vírgula e células fora da grade; testar round-trip e tradução sem alterar aspas.
9. SiApresentação: fixture PPTX com layouts, formas, imagens e texto; verificar contagem/ordem/atributos não editados; testar status dos formatos ODP/POTX/OTP.
10. SiPDF: fixtures de múltiplas páginas, metadados, bookmarks, PDF inválido e anotações; separar o que é suportado pelo PdfCraft do que deve retornar “não suportado”.
11. Testes de interface/mensagens em pt-BR para formato não suportado, extensão incorreta, arquivo corrompido, arquivo existente e modo somente leitura.
12. Testes externos de abertura no Microsoft Office e LibreOffice para os formatos do portão da Fase 1 e para os recursos de Fase 3.
13. Validação de assets: script que procura marcas proibidas, confirma arquivos LICENSE das fontes e exige registro de origem para cada SVG/PNG empacotado.
14. Rodar `./scripts/auditar.sh`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace` na toolchain declarada (`rust-toolchain.toml`), registrando versões efetivamente usadas.

## 8. Arquivos revisados

- `/home/ubuntu/SiOffice/docs/PLANO_DE_FASES.md`
- `/home/ubuntu/SiOffice/docs/agentes/MANUAL.md`
- `/home/ubuntu/SiOffice/AGENTS.md`
- `/home/ubuntu/SiOffice/docs/LICENCAS.md`
- `/home/ubuntu/SiOffice/docs/THIRD_PARTY.md`
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md`
- `/home/ubuntu/SiOffice/docs/DECISOES.md`
- `/home/ubuntu/SiOffice/docs/ADR/0018-licenca-apache.md`
- `/home/ubuntu/SiOffice/docs/ADR/0021-sem-formatos-binarios-antigos.md`
- `/home/ubuntu/SiOffice/Cargo.toml`
- `/home/ubuntu/SiOffice/Cargo.lock`
- `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml`
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/texto.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/planilha.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/apresentacao.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/pdf.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`
- `/home/ubuntu/SiOffice/scripts/importar-bases.sh`
- `/home/ubuntu/SiOffice/scripts/auditar.sh`
- `/home/ubuntu/SiOffice/LICENSE`
- `/home/ubuntu/SiOffice/NOTICE`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/01-arquitetura.md`
- assets em `/home/ubuntu/SiOffice/assets/identidade/` e `/home/ubuntu/SiOffice/apps/sioffice/assets/`

## 9. Evidências executadas nesta rodada

- `git status --short`: checkout com a pasta de relatórios desta rodada não rastreada; nenhum código compartilhado alterado.
- `git log --oneline -8`: HEAD `601541b` em `fase-1`.
- `find`: não encontrou `third_party/`.
- `cargo metadata --format-version 1`: confirmou licenças MIT/Apache nos motores e identificou `self_cell` (`Apache-2.0 OR GPL-2.0-only`) e `r-efi` (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`) como expressões alternativas transitivas.
- Busca nos checkouts Cargo: confirmou LICENSE/NOTICE adicionais, inclusive `hayro-interpret/assets/LICENSE_FOXIT`; esses avisos não estão refletidos no `NOTICE` raiz.
- Não foi executado novamente o portão completo nesta rodada; o relatório do Agente 1 registra a execução anterior como verde. Isso não é evidência de conformidade de licenças, formatos ou distribuição.
