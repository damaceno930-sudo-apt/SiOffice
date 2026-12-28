# Agente 1 — arquitetura e mapa de reaproveitamento

**Escopo da rodada:** levantamento técnico executável das Fases 2 e 3, sem alteração de código compartilhado, sem commit e sem push.

## Conclusão executiva

O checkout está em `fase-1`, no commit `601541b` (`feat: renderizar páginas PDF no SiPDF`), com o portão técnico local passando. A base funcional ainda é um único aplicativo Rust em `apps/sioffice`; os quatro módulos são submódulos do mesmo binário e usam diretamente dependências Git da família Craft. Não existem crates de motor próprios nem os diretórios `third_party/` descritos na documentação no checkout atual.

A Fase 2 pode começar pela consolidação do shell já parcialmente desenhado, mas ainda não atende ao portão de “telas iguais aos protótipos”. A tela inicial existe e possui ativos visuais, enquanto as telas dos editores são esqueletos funcionais com ribbon estática. A Fase 3 tem apenas fatias demonstráveis: texto simples em DOCX, grade limitada em XLSX, slides de título/tópicos em PPTX e criação/visualização de PDF. Formatação preservada, ODF, modelos, anotações PDF, edição PDF, gráficos, layouts de slides, histórico de comandos e integração dos serviços ainda não estão entregues.

A estratégia recomendada é preservar os motores Craft como dependências permissivas fixadas, mover contratos de arquivo e comandos para crates sem `egui`, e manter `si-ui` como adaptador visual. O primeiro ciclo deve fechar o shell e os contratos comuns; depois cada módulo deve ampliar seu modelo sem misturar lógica de negócio com widgets.

## Evidências e estado do checkout

- Branch: `fase-1`, alinhada a `origin/fase-1`; `git status --short` estava limpo antes da criação deste relatório.
- Commit atual: `601541b`, precedido por commits que adicionaram abertura de PPTX e PDF.
- `./scripts/auditar.sh`: passou em `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e verificação de uma única versão de `egui`.
- Workspace: `apps/sioffice`, `crates/servicos/si-i18n`, `crates/servicos/si-db`, `crates/ui/si-theme` e `crates/ui/si-ui`.
- O workspace declara `exclude = ["third_party"]`; as dependências Craft entram por Git no `apps/sioffice/Cargo.toml` e no `Cargo.lock`.
- O diretório `third_party/` não está presente neste checkout, embora `docs/THIRD_PARTY.md` e `scripts/importar-bases.sh` o tratem como árvore importada. Isso precisa ser resolvido antes de distribuição, auditoria de NOTICE ou alteração local dos forks.
- GenOffice é documentado como referência de produto e IA, não como código de build. Não deve ser conectado ao workspace.

## Arquitetura efetivamente implementada

### Camadas existentes

| Camada | Estado real | Reaproveitamento e decisão |
|---|---|---|
| Tema | `crates/ui/si-theme/src/lib.rs` define cores, módulos, modos e contraste | Manter como fonte única de tokens; remover cores diretas que surgirem em novas telas. |
| UI comum | `crates/ui/si-ui/src/lib.rs` converte `Tema` em `egui::Visuals` | Ampliar com componentes de ribbon, comandos, foco e acessibilidade; não colocar persistência ou motores aqui. |
| Serviços | `si-i18n` e `si-db` existem; `si-db` guarda recentes, configuração e FTS5 | Ligar ao shell por interfaces próprias; criar depois serviços de arquivo/comandos sem dependência de `egui`. |
| Shell/app | `apps/sioffice/src/main.rs` controla início, módulo aberto e editor | Manter como composição temporária; extrair shell, registro de módulos e despacho de comandos conforme a Fase 2 avançar. |
| Arquivos | `apps/sioffice/src/arquivo.rs` cria arquivo novo sem sobrescrever | Reaproveitar a política de gravação segura, mas evoluir para abrir/salvar/salvar como, caminho validado, erro tipado e autosave. |
| Motores | Chamadas diretas a `wordcraft-*`, `gridcraft-*`, `deckcraft-*`, `pdfcraft-*` dentro dos módulos UI | Extrair adaptadores por módulo. Os motores não devem depender de `egui` nem de texto de interface. |

### Mapa por produto

#### SiTexto / WordCraft

Reaproveitável agora: `wordcraft_doc::Document`, `StoryRef`, `wordcraft_docx::read` e `write`. `apps/sioffice/src/texto.rs` comprova leitura do texto corrido e geração de um DOCX novo.

Limite atual: o documento é reduzido a `String`; o salvamento recria `Document::from_text`, portanto descarta formatação, estilos, tabelas, cabeçalhos e demais estruturas do arquivo original. Só `.docx` é aceito. `.odt`, `.dotx` e `.ott` não têm caminho implementado.

Destino arquitetural: um adaptador `si-texto`/motor de documento deve expor modelo rico, operações de seleção/formatação e importação/exportação. A UI deve emitir comandos estáveis, como aplicar negrito e itálico, e nunca editar o motor diretamente.

#### SiPlanilhas / GridCraft

Reaproveitável agora: `Workbook`, `Cell`, `Formula`, `CellRef`, `Value`, `Calc`, `gridcraft_xlsx::read_xlsx` e `write_xlsx`. `apps/sioffice/src/planilha.rs` já traduz parte das fórmulas para português e faz ida e volta de uma grade.

Limite atual: a UI fixa 8 colunas por 20 linhas e lê somente a primeira aba. Formatação de célula, múltiplas abas, estilos, gráficos, CSV, ODS, XLTX e OTS não estão implementados. A tradução de fórmulas usa substituições textuais simples e exige uma suíte de casos hostis para separadores, strings e nomes de funções.

Destino arquitetural: separar modelo/serviço de workbook, localização de fórmulas e adaptador XLSX da grade egui. A grade deve consultar valores calculados, preservar fórmulas e encaminhar comandos de edição, colagem, formatação e inserção de linhas/colunas.

#### SiApresentação / DeckCraft

Reaproveitável agora: `defaults::blank_presentation`, layouts padrão, `defaults::new_slide`, `TextBody`, `deckcraft_pptx::import` e `export`. O teste atual comprova título e corpo simples.

Limite atual: a UI representa cada slide como `(String, String)`. Imagens, formas, layouts completos, notas, temas, transições, edição visual e ODP/POTX/OTP não têm caminho funcional. A leitura agrega textos de todas as formas e pode perder posição, estilo e semântica.

Destino arquitetural: preservar o modelo DeckCraft em um adaptador de slides rico; separar canvas, painel de miniaturas e comandos de edição. A fase 3 deve começar com texto, formas, imagens e layouts que o motor realmente suporte, cada qual com teste de ida e volta.

#### SiPDF / PdfCraft

Reaproveitável agora: `pdfcraft_create::from_text`, `pdfcraft_cos::write_full`, `source_kind` e `pdfcraft_render::PageRenderer`. `apps/sioffice/src/pdf.rs` cria PDF a partir de texto, valida bytes e renderiza uma página por vez.

Limite atual: o módulo é visualizador/criador de texto. Não há miniaturas, bookmarks/estrutura, anotações, edição de texto, formas, assinatura ou formulários. A tela não possui o layout completo com painel lateral e inspetor previsto no manual.

Destino arquitetural: criar um serviço PDF com leitura/renderização separadas das telas; preservar bytes e metadados do arquivo; adicionar comandos de anotação e navegação quando o motor oferecer suporte. Não prometer edição que o motor não suporte.

## Lacunas da Fase 2 — telas iguais aos protótipos

O portão exige comparação lado a lado e nenhuma diferença não listada. O código atual atende apenas parte da tela inicial. `inicio.rs` desenha uma tela baseada no protótipo e usa imagens incluídas, mas vários itens são apenas hover com “Ainda não implementado”. Nos editores, `main.rs` monta uma barra de título e duas linhas de botões; os comandos não têm comportamento comum, os rótulos estão fixos no código e o SiPDF não tem barra dupla, miniaturas nem inspetor.

Entregas necessárias:

1. Definir em `si-theme` todos os tokens usados pela tela inicial e pelos quatro editores, incluindo estados hover, pressionado, desabilitado, foco, separadores, dimensões e tipografia.
2. Adicionar no `si-i18n` os rótulos da ribbon, mensagens de estado e nomes acessíveis. Os textos atualmente fixos em `main.rs`, `inicio.rs`, `texto.rs`, `planilha.rs`, `apresentacao.rs` e `pdf.rs` violam o contrato de tradução.
3. Criar componentes de ribbon e barra de título em `si-ui`, com foco de teclado, nome/papel/estado acessíveis e comandos identificados por IDs estáveis.
4. Refazer as telas de cada módulo a partir dos protótipos aprovados em `docs/MARCA.md` e dos ativos existentes. Registrar capturas na pasta de evidências da fase, em vez de considerar a aparência por inspeção subjetiva.
5. Implementar o shell de recentes e configurações usando `si-db`. Hoje a tela inicial exibe sempre “Nenhum arquivo recente” e não consulta `Banco`.
6. Fazer o SiPDF respeitar o layout escuro técnico previsto no manual, sem recolorir o conteúdo renderizado do documento.
7. Validar contraste dos estados reais, inclusive texto apagado e anel de foco. O teste atual cobre combinações de `Tema`, mas não todos os componentes da tela inicial.

## Lacunas da Fase 3 — edição essencial

O portão exige uma lista de recursos por sistema e um teste para cada recurso. A lista mínima executável deve ser aprovada antes de ampliar escopo.

| Sistema | Já há evidência | Entrega essencial pendente | Teste mínimo de aceite |
|---|---|---|---|
| SiTexto | Texto simples em DOCX | Negrito, itálico e preservação de formatação; depois estilos/tabelas e ODT/modelos | Abrir fixture formatada, aplicar comandos, salvar, reabrir e comparar propriedades; confirmar no Office e LibreOffice quando disponível. |
| SiPlanilhas | Fórmulas básicas e XLSX simples | Formatação de células, fórmulas localizadas sem corromper strings, mais de uma aba e preservação de dados | Fixture com números, texto, fórmula, separadores e estilos; ida e volta, valor calculado e conteúdo preservado. |
| SiApresentação | Import/export de título e corpo em PPTX | Edição essencial de slides, layouts, texto/imagem/forma e preservação de elementos não editados | Fixture com dois layouts e elementos; abrir, alterar texto, salvar, reabrir e verificar quantidade/ordem/atributos. |
| SiPDF | Criação, validação e renderização | Miniaturas, estrutura/bookmarks, anotações e edição básica conforme capacidade real do motor | PDF fixture com múltiplas páginas; abrir, navegar, anotar, salvar quando suportado e conferir renderização/estrutura. |

Os formatos adicionais do manual (`.odt`, `.dotx`, `.ott`, `.ods`, `.csv`, `.xltx`, `.ots`, `.odp`, `.potx`, `.otp`) não devem ser declarados como concluídos só porque o formato principal funciona. Cada adaptador precisa indicar explicitamente `suportado`, `parcial` ou `não suportado`, com mensagem em português na UI, CLI e automação.

## Arquivos exatos a alterar por ordem

### Primeiro ciclo: contratos e shell

- `Cargo.toml`: adicionar os novos crates de núcleo/formatos/motores somente após definir dependências e manter as regras de camadas.
- `crates/servicos/si-i18n/Cargo.toml` e `crates/servicos/si-i18n/src/lib.rs`: catálogo de mensagens e rótulos da UI.
- `crates/servicos/si-db/src/lib.rs` e `crates/servicos/si-db/migracoes/0001_inicial.sql`: leitura de recentes/configurações pelo shell; criar migração apenas se o esquema atual não cobrir o caso.
- `crates/ui/si-theme/src/lib.rs`: tokens semânticos e estados de controle; retirar qualquer dependência de valores ad hoc.
- `crates/ui/si-ui/src/lib.rs`: componentes comuns de ribbon, barra, comando, foco e acessibilidade.
- `apps/sioffice/src/main.rs`: composição de shell, registro de comandos e integração com banco/i18n; reduzir lógica visual inline.
- `apps/sioffice/src/inicio.rs`: recentes reais, navegação do launcher, ações de abrir/configurações e tokens.
- `apps/sioffice/src/arquivo.rs`: contrato comum de abertura/salvamento e mensagens traduzidas; manter a regra anti-sobrescrita até existir fluxo explícito de salvar.

### Segundo ciclo: adaptadores e Fase 3

- `apps/sioffice/Cargo.toml`: trocar dependências diretas por crates de adaptador quando estes existirem; manter commits fixados dos Craft.
- `apps/sioffice/src/texto.rs`: extrair modelo rico e comandos de formatação; adicionar fixtures DOCX/ODF somente com licença registrada.
- `apps/sioffice/src/planilha.rs`: retirar limite rígido da grade, separar tradução de fórmula, preservar abas/estilos e adicionar ODS/CSV somente após validar suporte no fork.
- `apps/sioffice/src/apresentacao.rs`: separar modelo de slide da tela, preservar formas/ordem/estilos e conectar canvas/miniaturas.
- `apps/sioffice/src/pdf.rs`: separar carregamento/renderização da UI e implementar navegação estrutural/anotações apenas conforme API comprovada do PdfCraft.
- `docs/THIRD_PARTY.md`, `docs/LICENCAS.md`, `NOTICE` e árvore `third_party/`: alinhar o estado documentado com o checkout antes de incorporar forks ou dados.
- `docs/ARQUITETURA.md`, `docs/DECISOES.md` e novos ADRs: registrar contratos de comando, formato, preservação e limites de edição.
- `scripts/auditar.sh`: ampliar somente quando houver testes de portão reproduzíveis; não substituir comparação visual por um check superficial.

## Dependências e pré-condições

1. O Juiz deve manter a Fase 1 antes de abrir formalmente a Fase 2, conforme `docs/PLANO_DE_FASES.md`.
2. O portão da Fase 1 exige ida e volta em Microsoft Office e LibreOffice. O código atual não demonstra essa evidência; os testes unitários de bytes não substituem abertura nos aplicativos.
3. Agente 2 deve fechar a matriz de licenças e NOTICE dos forks e dependências antes de copiar código para `third_party/` ou embutir dicionários/ativos.
4. A capacidade real de ODF, modelos, edição de PDF, anotações e preservação deve ser confirmada no commit fixado dos forks. `docs/ARQUITETURA.md` registra esses pontos como pendentes.
5. Os protótipos HTML aprovados e capturas na mesma resolução precisam estar disponíveis para o Agente 8. Os ativos existentes não comprovam medidas nem comportamento.
6. O fluxo de comandos deve ser definido antes de ligar menus, ribbon, atalhos ou automação. Um clique não deve chamar diretamente o motor.
7. O ambiente de validação deve incluir Rust 1.95, pois o histórico registra testes anteriores com versão mais nova.
8. A arquitetura deve manter `si-theme` sem dependências, serviços sem `egui`, `si-ui` sem `si-db` e apps como ponto de composição, conforme ADR-0020 e `AGENTS.md`.

## Riscos técnicos e mitigação

- **Preservação de documentos:** converter tudo para `String` perde propriedades. Mitigação: modelo rico ou edição mínima sobre estruturas preserváveis; fixtures com round-trip.
- **Dependências alpha:** a família Craft pode mudar APIs e ter cobertura incompleta. Mitigação: commits fixados, adaptadores próprios e testes contra fixtures reais.
- **Checkout inconsistente de terceiros:** documentação aponta `third_party`, mas o checkout depende de URLs Git. Mitigação: reconciliar importação/subtree e NOTICE antes de distribuição.
- **Escopo visual misturado ao motor:** widgets hoje criam e serializam documentos. Mitigação: contratos de serviço e comandos; UI somente despacha e apresenta estado.
- **Falsa conclusão por testes unitários:** gerar bytes válidos não prova compatibilidade com Office/LibreOffice. Mitigação: corpus versionado e testes de integração externos documentados.
- **Tradução de fórmulas por substituição textual:** pode alterar texto entre aspas, nomes compostos e separadores. Mitigação: tokenização/parser ou tabela de funções suportadas com testes hostis.
- **Acessibilidade incompleta:** contraste do tema não garante foco, nome e teclado. Mitigação: testes de estado e inspeção manual por teclado.
- **Conflito de planejamento:** `PLANO_DE_FASES.md` define Fase 2 como telas e Fase 3 como edição; `ROADMAP.md` usa números para outro recorte (shell e nuvem). Mitigação: adotar o plano por fases como autoridade desta rodada e abrir ADR para renomear o roadmap legado.
- **Sobrescrita e autosave:** `arquivo::criar` recusa arquivos existentes. Mitigação: definir explicitamente salvar, salvar como, backup e recuperação antes de anunciar autosave.
- **Segurança de arquivos:** entradas corrompidas podem provocar falhas em parsers. Mitigação: testes de entradas hostis e retorno de erro sem pânico, conforme `AGENTS.md`.

## Critérios de aceite propostos

### Fase 2

- Cada tela dos quatro módulos e do shell é comparada lado a lado com o protótipo na mesma resolução.
- Toda divergência fica registrada com arquivo, componente e decisão; não há diferença sem justificativa.
- Cores, fontes, espaçamentos, estados e ícones vêm dos tokens/ativos aprovados.
- Ribbon, menu e atalhos usam os mesmos IDs de comando.
- Navegação por teclado não prende o foco; cada controle expõe nome, papel e estado.
- Textos da interface passam por `si-i18n` em pt-BR.
- Recentes e configurações usam `si-db` e sobrevivem a reinício local.
- SiPDF apresenta tema escuro técnico, miniaturas/estrutura conforme o protótipo e não altera as cores do conteúdo do PDF.

### Fase 3

- Cada recurso publicado tem uma entrada na matriz de recursos e um teste automatizado ou de integração.
- Os quatro módulos abrem, editam e salvam ao menos seus formatos principais sem perda do recurso coberto.
- Formatos não cobertos retornam aviso explícito em português e não fingem sucesso.
- Round-trip é verificado em bytes/modelo e, para formatos de escritório, em Microsoft Office e LibreOffice quando o portão exigir.
- Arquivos corrompidos, vazios, com extensão incorreta e recursos não suportados retornam erro sem pânico.
- Comandos de edição funcionam fora da interface por CLI/MCP quando o ponto de entrada estiver disponível.
- `cargo fmt`, `cargo clippy`, `cargo test` e `scripts/auditar.sh` permanecem verdes.

## Testes planejados

1. Rodar `./scripts/auditar.sh` a cada lote, além dos testes específicos dos crates alterados.
2. Criar testes de contrato para IDs de comandos, estado habilitado/desabilitado, execução sem UI e mensagens traduzidas.
3. Criar testes do `si-db` para recentes/configurações consumidos pelo shell, incluindo reabertura e limite.
4. Adicionar testes de contraste para cada estado de controle e foco, não apenas para `Tema::para`.
5. SiTexto: fixtures DOCX com negrito, itálico, estilos, tabela, acentos e conteúdo desconhecido; abrir, editar, salvar e reabrir.
6. SiPlanilhas: fixtures com múltiplas abas, números brasileiros, fórmulas, strings contendo vírgula/ponto-e-vírgula, valores booleanos e células fora da grade; verificar resultado e preservação.
7. SiApresentação: fixtures com vários slides, layouts, formas, imagens e texto; verificar ordem, contagem e elementos não editados após round-trip.
8. SiPDF: fixtures com múltiplas páginas, metadados, bookmarks e conteúdo inválido; verificar validação, contagem, renderização e comportamento das anotações suportadas.
9. Testes de integração com arquivos reais no Office e LibreOffice para as extensões do portão da Fase 1 e para cada recurso da Fase 3.
10. Testes visuais capturados na resolução dos protótipos para shell, ribbon dos três editores e layout do SiPDF.
11. Testes de entradas hostis: ZIP truncado, XML malformado, PDF vazio/corrompido, extensão incompatível e caminho sem permissão.
12. Validar a toolchain declarada em `rust-toolchain.toml` e registrar versão efetivamente usada nos laudos.

## Ordem de implementação recomendada

1. Fechar evidência da Fase 1 e reconciliar `third_party`/licenças.
2. Definir ADR de comandos, contratos de arquivo e matriz de capacidades.
3. Extrair i18n, tokens e componentes comuns; ligar recentes/configurações ao shell.
4. Implementar e comparar as telas da Fase 2, começando por shell, ribbon e SiPDF.
5. Extrair adaptadores de WordCraft, GridCraft, DeckCraft e PdfCraft sem alterar upstream sem licença/NOTICE.
6. Entregar a matriz mínima da Fase 3 por módulo, começando por SiTexto e SiPlanilhas, depois SiApresentação e SiPDF.
7. Rodar testes de round-trip, corpus real, Office/LibreOffice e portão completo.
8. Encaminhar laudo ao Carrasco e aguardar sentença do Juiz antes da próxima fase.

## Arquivos revisados nesta rodada

- `/home/ubuntu/SiOffice/docs/PLANO_DE_FASES.md`
- `/home/ubuntu/SiOffice/docs/agentes/MANUAL.md`
- `/home/ubuntu/SiOffice/AGENTS.md`
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md`
- `/home/ubuntu/SiOffice/docs/DECISOES.md`
- `/home/ubuntu/SiOffice/docs/FRONTEND.md`
- `/home/ubuntu/SiOffice/docs/THIRD_PARTY.md`
- `/home/ubuntu/SiOffice/docs/LICENCAS.md`
- `/home/ubuntu/SiOffice/docs/ROADMAP.md`
- `/home/ubuntu/SiOffice/docs/HISTORICO.md`
- `/home/ubuntu/SiOffice/docs/MARCA.md`
- `/home/ubuntu/SiOffice/docs/ADR/0001-nucleo-rust-egui.md`
- `/home/ubuntu/SiOffice/docs/ADR/0018-licenca-apache.md`
- `/home/ubuntu/SiOffice/docs/ADR/0019-banco-sqlite.md`
- `/home/ubuntu/SiOffice/docs/ADR/0020-front-end-e-back-end.md`
- `/home/ubuntu/SiOffice/docs/ADR/0021-sem-formatos-binarios-antigos.md`
- `/home/ubuntu/SiOffice/Cargo.toml`
- `/home/ubuntu/SiOffice/Cargo.lock`
- `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml`
- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/inicio.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/texto.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/planilha.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/apresentacao.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/pdf.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-db/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`
- `/home/ubuntu/SiOffice/scripts/auditar.sh`
- `/home/ubuntu/SiOffice/scripts/importar-bases.sh`
- ativos em `/home/ubuntu/SiOffice/assets/identidade/` e `/home/ubuntu/SiOffice/apps/sioffice/assets/`

## Evidência de validação

O comando executado foi:

```text
./scripts/auditar.sh
OK    formatação
OK    clippy
OK    testes
OK    uma só versão do egui
Falhas: 0
```

Esse resultado valida a base atual. Ele não aprova os portões visuais da Fase 2 nem a matriz de recursos e round-trip da Fase 3.
