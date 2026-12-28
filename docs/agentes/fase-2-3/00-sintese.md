# Síntese executável das Fases 2 e 3

As Fases 2 e 3 continuam bloqueadas para fechamento. O checkout observado pelos relatórios está na branch `fase-1`, no commit `601541b`, e tem apenas fatias funcionais de leitura, geração ou renderização. O portão local registrado pelos agentes passou em formatação, clippy, testes do workspace e versão única de `egui`, mas isso não comprova igualdade visual, compatibilidade com Microsoft Office ou LibreOffice, preservação de documentos, acessibilidade, conformidade de terceiros ou empacotamento.

Esta síntese usa `docs/PLANO_DE_FASES.md` como autoridade de sequência. A Fase 2 só começa formalmente depois de a Fase 1 receber `Manter` do Juiz. A Fase 3 depende dos contratos comuns e da matriz de capacidades, mas não deve ser confundida com a Fase 2: a primeira trata das telas e a segunda trata de edição essencial, preservação e testes por recurso.

## Decisões que governam a execução

- Manter Rust 1.95 e as camadas definidas em `AGENTS.md`: `si-theme` sem dependências, serviços sem `egui`, `si-ui` sem `si-db` e os apps como composição.
- Manter os motores Craft como dependências fixadas até que uma mudança de origem, commit ou fork tenha licença, `LICENSE` e `NOTICE` auditados.
- Não ligar um botão diretamente ao motor. Ribbon, menu, atalho e automação devem despachar o mesmo ID de comando estável.
- Não declarar suporte por extensão, por bytes válidos ou por reabertura no mesmo motor. Cada capacidade deve ser classificada como `suportado`, `parcial` ou `não suportado` por extensão e operação.
- Não descartar estrutura, formatação, abas, objetos, metadados ou anotações sem avisar. Quando a preservação não for comprovada, a capacidade permanece parcial ou não suportada.
- Não inventar suporte a ODF, modelos, edição de PDF, bookmarks, anotações, assinatura, formulários, imagens, formas ou gráficos. Primeiro confirmar a API do commit efetivo e depois testar.
- Manter os formatos antigos `.doc`, `.xls` e `.ppt` rejeitados, com mensagem em pt-BR e sem gerar saída.
- Não anunciar recurso inerte. O controle deve ser desabilitado ou apresentar o estado de capacidade e a mensagem correspondente.
- Não usar o modo escuro para recolorir o conteúdo do documento, da planilha, do slide ou da página PDF. O tema afeta apenas o chrome da aplicação.
- Não declarar aprovação de um teste que não foi executado. Logs de rodadas anteriores devem permanecer identificados como evidência anterior.

## Estado consolidado do checkout

| Frente | Estado demonstrado | O que ainda impede o aceite |
|---|---|---|
| Fase 1 | O código abre ou gera fatias simples de DOCX, XLSX, PPTX e PDF. O portão local foi registrado como verde pelos agentes. | Falta evidência registrada de ida e volta no Microsoft Office e no LibreOffice. Sem `Manter` do Juiz, a Fase 2 não abre formalmente. |
| Shell e telas | A tela inicial e quatro módulos existem. Há paleta, fontes e ativos parciais. | Não há protótipos HTML/capturas aprovados no checkout, comparação lado a lado, componentes comuns, i18n completo, comandos estáveis ou acessibilidade demonstrada. |
| SiTexto | DOCX simples pode ser lido como texto corrido e salvo como documento mínimo. | `plain_text` e `Document::from_text` perdem runs, estilos, tabelas e demais estruturas; negrito e itálico são inertes. |
| SiPlanilhas | Há grade fixa, fórmulas básicas localizadas e ida e volta de XLSX simples. | A grade é 8×20, somente a primeira aba é lida, estilos e dados fora do limite são perdidos, e a tradução de fórmula é textual. |
| SiApresentação | Há geração e importação de PPTX simples com título e corpo. | Cada slide vira `(String, String)`; objetos, imagens, geometrias, estilos, layouts, notas e elementos não editados não são preservados. |
| SiPDF | Há validação, criação de PDF textual, renderização e navegação sequencial. | Não há modelo editável, miniaturas, estrutura/bookmarks, anotações persistíveis ou salvamento de edição do PDF aberto. |
| Licenças e terceiros | As dependências efetivas e algumas licenças foram levantadas. | `third_party/` está ausente, commits documentados divergem dos manifests, `NOTICE` é incompleto e `docs/LICENCAS.md` é apenas agregado. |
| Build e distribuição | O workspace compila no ambiente registrado pelos agentes. | CI não cobre fixtures, licenças, ativos, interoperabilidade, Windows, instaladores ou máquina limpa. Não iniciar empacotamento nesta rodada. |

## Dependências e portões prévios

### Portão P0 — manter a Fase 1

Antes de começar os commits de implementação da Fase 2:

1. Registrar o veredito formal do Juiz para a Fase 1.
2. Executar e registrar a ida e volta dos formatos principais no Microsoft Office e no LibreOffice, com versões, arquivos usados, operação e eventuais mensagens de reparo.
3. Separar no laudo o que foi executado em Linux, Office, LibreOffice, inspeção visual e auditoria documental.
4. Se a evidência não existir, o estado é `bloqueado`; não convertê-la em aprovação por causa do `scripts/auditar.sh`.

### Portão P1 — reconciliar terceiros e licenças

Antes de copiar código, fixtures, fontes ou ativos para distribuição:

1. Escolher os commits efetivos dos quatro motores e alinhar `Cargo.toml`, `Cargo.lock`, `docs/THIRD_PARTY.md` e `scripts/importar-bases.sh`.
2. Decidir, em mudança controlada, se os motores permanecem como dependências Git ou se serão espelhados em `third_party/`. O diretório não deve ser criado por cópia informal.
3. Preservar `LICENSE` e `NOTICE` de cada origem e dos transitivos aplicáveis.
4. Regerar o inventário por pacote, versão, origem, licença escolhida, alternativa e presença no artefato. Registrar a escolha permissiva quando a expressão também contiver GPL ou LGPL.
5. Auditar fontes, ícones, SVGs, PNGs, fixtures e o arquivo `hayro-interpret/assets/LICENSE_FOXIT` citado nos relatórios.
6. Retirar do build qualquer referência a GenOffice. O script atual faz `git commit` e adiciona submódulo; ele não deve ser usado automaticamente em CI ou release sem revisão própria.

### Portão P2 — contratos comuns

Antes de conectar ribbon, menu, atalhos ou automação:

1. Aprovar ADR para IDs de comandos, capacidades, erros, abertura/salvamento e política de preservação.
2. Definir um contrato comum de arquivo com abrir, salvar, salvar como, destino existente, escrita segura e erro tipado. Manter a política `create_new` até que o fluxo de sobrescrita esteja especificado e testado.
3. Definir a matriz por sistema, extensão e operação: abrir, editar, salvar, exportar, preservar e limitação.
4. Definir como comandos funcionam sem UI, por serviço e por CLI/MCP quando o ponto de entrada existir.
5. Fixar o comportamento para recursos parciais e não suportados em UI, CLI e automação.

### Portão P3 — referência visual

Antes de afirmar que a Fase 2 está implementada:

1. Disponibilizar o protótipo HTML ou captura aprovada e a resolução, DPI e estado de dados de referência.
2. Registrar em `docs/MARCA.md` ou em diretório de evidências as medidas e decisões que não estejam no guia atual.
3. Produzir captura lado a lado do shell, SiTexto, SiPlanilhas, SiApresentação e SiPDF.
4. Registrar toda divergência por tela, componente, arquivo e decisão. A ausência de comparação impede o aceite visual.

## Ordem segura em pequenos commits

Cada item abaixo deve ser um commit pequeno, reversível e de um único assunto. O portão indicado é uma condição de entrada ou saída; não é uma afirmação de que o teste já foi executado.

### Bloco A — evidência e documentação antes do código

**Commit A1 — registrar o bloqueio da Fase 1**

- Arquivos: `docs/PLANO_DE_FASES.md` ou laudo da fase, mais evidência externa aprovada.
- Conteúdo: resultado real da abertura/salvamento em Office e LibreOffice, ou registro explícito de pendência.
- Saída: decisão do Juiz sobre `Manter`, `Atualizar` ou `Trocar`.
- Portão: sem `Manter`, parar antes da Fase 2.

**Commit A2 — reconciliar origens dos motores**

- Arquivos: `Cargo.toml`, `apps/sioffice/Cargo.toml`, `Cargo.lock`, `docs/THIRD_PARTY.md`, `scripts/importar-bases.sh`.
- Conteúdo: um commit efetivo por origem, sem alterar API por conveniência; script de importação sem commit implícito quando for usado operacionalmente.
- Saída: os commits compilados e os commits documentados coincidem.
- Portão: não adicionar crate nem fixture antes desta conferência.

**Commit A3 — fechar inventário de licenças e ativos**

- Arquivos: `docs/LICENCAS.md`, `NOTICE`, eventualmente `ATTRIBUTION.md`, `docs/THIRD_PARTY.md`, e arquivos `LICENSE`/`NOTICE` das origens auditadas.
- Conteúdo: inventário reproduzível de dependências, fontes, ícones, imagens e fixtures. Registrar a seleção MIT/Apache quando aplicável.
- Saída: distribuição continua bloqueada se faltar aviso ou origem.

**Commit A4 — aprovar contratos e matriz de capacidades**

- Arquivos: novo ADR em `docs/ADR/`, `docs/DECISOES.md`, `docs/ARQUITETURA.md`.
- Conteúdo: IDs, capacidades, erros, preservação, salvamento e fronteiras entre UI e motores.
- Saída: nomes dos crates de adaptador podem ser escolhidos sem inventar API do upstream.

### Bloco B — fundação comum da Fase 2

**Commit B1 — expandir tokens do tema**

- Arquivo principal: `crates/ui/si-theme/src/lib.rs`.
- Conteúdo: tokens semânticos para superfície, borda, separador, texto secundário/desabilitado, hover, pressionado, foco, seleção, erro, aviso, sucesso, ribbon, painéis, miniaturas, canvas e inspetor; dimensões e tipografia somente quando aprovadas pela referência.
- Não fazer: colocar dependência em `si-theme` ou recolorir conteúdo dos documentos.
- Teste planejado: matriz de contraste dos estados reais, incluindo texto, controles e foco.

**Commit B2 — catalogar mensagens e rótulos**

- Arquivo principal: `crates/servicos/si-i18n/src/lib.rs`.
- Conteúdo: abas, comandos, placeholders, estados de arquivo, capacidades, erros, formatos proibidos e nomes acessíveis em pt-BR.
- Não fazer: criar uma falsa tradução para recurso ainda sem comando.
- Teste planejado: cada string de usuário da tela deve vir do catálogo.

**Commit B3 — componentes de UI e comando**

- Arquivo principal: `crates/ui/si-ui/src/lib.rs`.
- Conteúdo: barra de título, ribbon, abas, grupos, separadores, botão com estado, foco, nome/papel/estado, painel lateral, miniaturas, estrutura e inspetor, todos recebendo IDs e estado de capacidade.
- Não fazer: depender de `si-db`, motor de formato ou lógica de negócio.
- Teste planejado: ativação por teclado, foco visível e despacho de ID sem armadilha.

**Commit B4 — contrato de arquivo e composição do shell**

- Arquivos: `apps/sioffice/src/arquivo.rs`, `apps/sioffice/src/main.rs`.
- Conteúdo: erros tipados, validação de extensão, mensagens via i18n, registro de comandos e composição comum. Manter anti-sobrescrita enquanto salvar/salvar como não estiverem definidos.
- Saída: as telas deixam de chamar motores diretamente a partir de botões.

**Commit B5 — recentes e configurações reais**

- Arquivos: `apps/sioffice/src/inicio.rs`, `crates/servicos/si-db/src/lib.rs`, `crates/servicos/si-db/migracoes/0001_inicial.sql` somente se o esquema atual não bastar.
- Conteúdo: consultar e persistir recentes, limite, ordenação, duplicatas e configurações já previstas.
- Não fazer: manter “Nenhum arquivo recente” como estado fixo quando o banco não foi consultado.

### Bloco C — telas da Fase 2

A ordem visual recomendada é shell, ribbons comuns e SiPDF, seguida dos três editores. A implementação deve usar os componentes de B1–B4 e os protótipos aprovados. Recursos ainda ausentes permanecem desabilitados ou com mensagem honesta.

**Commit C1 — shell e tela inicial**

- Arquivos: `apps/sioffice/src/inicio.rs`, `apps/sioffice/src/main.rs`, e evidências visuais.
- Aceite: cartões, navegação, recentes, configurações, foco, teclado, i18n e tokens conforme referência.

**Commit C2 — SiPDF visual**

- Arquivos: `apps/sioffice/src/pdf.rs`, `main.rs`, `si-ui`, `si-theme`, `si-i18n`, e capturas.
- Aceite: chrome `#1E242B`, barra dupla, painel lateral e inspetor conforme protótipo. A página renderizada não muda de cor.
- Não declarar miniaturas, estrutura ou anotações funcionais antes do serviço correspondente.

**Commit C3 — tela do SiTexto**

- Arquivos: `apps/sioffice/src/texto.rs`, `main.rs`, componentes comuns e evidências.
- Aceite: layout, estados, seleção e capacidades honestas. Negrito e itálico permanecem desabilitados até o Bloco D comprovar o serviço.

**Commit C4 — tela do SiPlanilhas**

- Arquivos: `apps/sioffice/src/planilha.rs`, `main.rs`, componentes comuns e evidências.
- Aceite: ribbon, grade, fórmula, abas e estados conforme referência, sem anunciar formatação, múltiplas abas ou colagem antes de existir serviço.

**Commit C5 — tela do SiApresentação**

- Arquivos: `apps/sioffice/src/apresentacao.rs`, `main.rs`, componentes comuns e evidências.
- Aceite: canvas, miniaturas, seleção e estados conforme referência; não prometer formas, imagens, layouts ou notas não comprovados.

**Commit C6 — evidência de acessibilidade e comparação**

- Arquivos: diretório de evidências em `docs/agentes/fase-2-3/`, `docs/MARCA.md` se necessário.
- Conteúdo: capturas, matriz de divergências, logs de teclado, foco, semântica e contraste.
- Portão: Fase 2 só pode ser submetida com todas as diferenças listadas e sem controle aparentemente funcional sem serviço.

### Bloco D — adaptadores e edição essencial da Fase 3

Os quatro módulos devem ter serviço/modelo sem `egui`. Cada frente começa por uma capacidade mínima que possa ser preservada e testada. Extensões adicionais permanecem não suportadas até validação real.

**Commit D1 — serviço comum de comandos e fixtures**

- Arquivos: novo crate de contratos a definir pelo ADR, diretório de fixtures a definir pelo repositório e documentação da matriz.
- Conteúdo: tipos de comando, capacidades, erros e fixtures sintéticas com origem/licença registrada.
- Teste planejado: comandos sem contexto de UI, extensão incompatível e entradas hostis sem pânico.

**Commit D2 — SiTexto: modelo preservável mínimo**

- Arquivos: novo adaptador sem `egui`, `apps/sioffice/src/texto.rs`, `apps/sioffice/Cargo.toml`, `Cargo.toml`.
- Escopo: DOCX com parágrafos/runs, seleção e negrito/itálico na menor fatia comprovável. Preservar propriedades não editadas cobertas pelo contrato.
- Não fazer: declarar ODT, DOTX ou OTT por apenas aceitar a extensão.
- Aceite: fixture licenciada abre, aplica uma alteração, salva, reabre e compara texto, ordem e propriedades cobertas. Office/LibreOffice devem ser usados quando o portão exigir.

**Commit D3 — SiPlanilhas: modelo preservável e dimensões reais**

- Arquivos: novo adaptador sem `egui`, `apps/sioffice/src/planilha.rs`, manifests e documentação da matriz.
- Escopo: dimensões derivadas do workbook, múltiplas abas, valores e fórmulas preserváveis; tradução de fórmulas com tokenização/parser ou tabela segura de funções suportadas.
- Não fazer: afirmar ODS, CSV, XLTX ou OTS antes de validar API, semântica e licença.
- Aceite: fixture com abas, estilos cobertos, células fora de 8×20, números brasileiros e strings com separadores faz round-trip sem truncamento silencioso.

**Commit D4 — SiApresentação: modelo rico e round-trip PPTX**

- Arquivos: novo adaptador sem `egui`, `apps/sioffice/src/apresentacao.rs`, manifests e documentação.
- Escopo: editar texto sem descartar slides, ordem, layouts e objetos não editados que o contrato declarar preserváveis.
- Não fazer: inferir suporte a formas, imagens, notas, ODP, POTX ou OTP pelo nome do crate.
- Aceite: fixture com múltiplos slides/layouts e elementos preserva contagem, ordem e atributos cobertos após editar um texto.

**Commit D5 — SiPDF: serviço de leitura e navegação**

- Arquivos: adaptador/serviço PDF, `apps/sioffice/src/pdf.rs`, manifests apenas após auditoria da API.
- Escopo: separar carga/renderização da UI, contagem de páginas, navegação, miniaturas e estrutura somente quando comprovadas pelo commit do PdfCraft.
- Aceite: fixture multipágina externa, inválida e sem bookmarks retorna estados corretos; uma árvore de estrutura inexistente não é apresentada como real.

**Commit D6 — SiPDF: primeira anotação somente se comprovada**

- Arquivos: ADR PDF, manifests, `Cargo.lock`, adaptador, `pdf.rs`, fixtures e notices.
- Pré-condição: confirmar API, licença e round-trip de `pdfcraft-annot`/XFDF ou caminho equivalente.
- Escopo inicial possível: nota ou marca-texto com página, geometria, conteúdo e estado. Não incluir edição de texto, assinatura ou formulários por consequência da existência do renderer.
- Aceite: salvar cópia, reabrir, conferir coordenadas em escalas/rotações diferentes e preservar o que estiver no contrato. Se a escrita não preservar o documento, marcar como não suportada.

### Bloco E — portões reproduzíveis e integração

**Commit E1 — matrizes, fixtures e entradas hostis**

- Arquivos: `tests/fixtures/` ou convenção aprovada, matrizes por formato e testes dos crates alterados.
- Conteúdo: DOCX com runs/tabela, XLSX com abas/estilos/fórmulas, PPTX com layouts/objetos e PDF multipágina/metadados/bookmarks; ZIP/XML/PDF truncados, vazios, extensão errada, permissão e destino existente.
- Aceite: erro sem pânico, sem saída parcial e com mensagem localizada.

**Commit E2 — ampliar `scripts/auditar.sh` somente para checks existentes**

- Arquivo: `scripts/auditar.sh`.
- Conteúdo: checks reproduzíveis de matriz, formatos proibidos, manifests, notices, fixtures e dependências, apenas depois de esses contratos existirem.
- Não fazer: usar grep para substituir comparação visual, Office/LibreOffice ou inspeção de acessibilidade.

**Commit E3 — CI em PR próprio**

- Arquivo: `.github/workflows/ci.yml`.
- Conteúdo: logs legíveis, jobs separados para portão rápido, fixtures, licenças/ativos e builds que tenham ambiente disponível.
- Restrição: `AGENTS.md` exige PR próprio para mudanças de workflow. Não misturar este commit com comportamento de app.

**Commit E4 — laudo dos portões e decisão do Juiz**

- Arquivos: laudos e evidências em `docs/agentes/fase-2-3/`.
- Conteúdo: comandos realmente executados, versões, resultados, ambientes, itens não executados e matriz final.
- Saída: Carrasco emite laudo; o Juiz julga cada agente. Sem veredito por agente, a fase não fecha.

## Arquivos por frente

| Frente | Arquivos existentes | Novos artefatos possíveis, somente após ADR/contrato |
|---|---|---|
| Contratos e governança | `docs/ARQUITETURA.md`, `docs/DECISOES.md`, `docs/ADR/`, `docs/PLANO_DE_FASES.md` | ADRs de comando, arquivo, capacidades, preservação e PDF |
| Licenças e ativos | `Cargo.toml`, `apps/sioffice/Cargo.toml`, `Cargo.lock`, `docs/THIRD_PARTY.md`, `docs/LICENCAS.md`, `NOTICE`, `scripts/importar-bases.sh` | `third_party/` auditado, `ATTRIBUTION.md`, registros de fixtures/ativos |
| Tema e UI | `crates/ui/si-theme/src/lib.rs`, `crates/ui/si-ui/src/lib.rs` | Componentes comuns apenas sem dependência de motores ou banco |
| Tradução e shell | `crates/servicos/si-i18n/src/lib.rs`, `apps/sioffice/src/main.rs`, `inicio.rs`, `arquivo.rs`, `si-db` | Migração apenas se o esquema de recentes/configuração não bastar |
| SiTexto | `apps/sioffice/src/texto.rs`, manifestos | crate de adaptador/modelo sem `egui`, fixtures DOCX licenciadas |
| SiPlanilhas | `apps/sioffice/src/planilha.rs`, manifestos | crate de workbook/fórmula sem `egui`, fixtures XLSX e casos de fórmula |
| SiApresentação | `apps/sioffice/src/apresentacao.rs`, manifestos | crate de slides sem `egui`, fixtures PPTX licenciadas |
| SiPDF | `apps/sioffice/src/pdf.rs`, manifestos | serviço PDF e dependência de anotação somente após auditoria |
| Qualidade | `scripts/auditar.sh`, diretório de evidências | matriz de capacidades, logs, capturas e testes hostis |
| CI e distribuição | `.github/workflows/ci.yml` somente em PR próprio | `packaging/` apenas depois dos portões das Fases 2–3 e da Fase 4 |

## Critérios de aceite consolidados

### Fase 2 — telas e identidade

- O Juiz manteve a Fase 1 e a evidência externa antecedente está registrada.
- Existe referência aprovada com resolução, DPI e estado de dados para shell e quatro módulos.
- Cada tela tem captura lado a lado e lista de divergências por componente, arquivo e decisão.
- Cores, fontes, dimensões, espaçamentos, bordas, estados e ícones vêm de tokens e ativos aprovados.
- Toda string de usuário passa por `si-i18n` em pt-BR.
- Ribbon, menu, atalho e automação despacham o mesmo ID estável.
- Cada controle tem foco visível, teclado sem armadilha e nome, papel e estado.
- Contraste cobre texto normal, texto grande, controles, indicadores gráficos, foco e desabilitado; seleção, erro e disponibilidade não dependem apenas de cor.
- Recentes e configurações consultam `si-db` e persistem conforme o contrato.
- SiPDF apresenta o chrome escuro, a barra dupla, o painel lateral e o inspetor previstos, sem recolorir os pixels da página.
- Recurso não implementado fica desabilitado ou recebe mensagem explícita e localizada.

### Fase 3 — edição essencial

- A matriz registra cada extensão e operação como `suportado`, `parcial` ou `não suportado`.
- Cada recurso marcado como suportado tem fixture com origem/licença e teste de abrir → editar → salvar → reabrir.
- SiTexto comprova a menor fatia de formatação e preservação, sem achatamento silencioso.
- SiPlanilhas preserva os valores, fórmulas, abas e propriedades de formatação cobertas, inclusive células fora do viewport.
- SiApresentação preserva slides, ordem, layouts e elementos não editados dentro do escopo anunciado.
- SiPDF comprova apenas navegação, estrutura e anotações que o motor realmente suportar; não trata PDF como texto corrido.
- Formatos adicionais não comprovados retornam mensagem de não suporte ou parcial, sem criar arquivo enganoso.
- Arquivos vazios, corrompidos, truncados, com extensão incompatível, sem permissão ou com destino existente retornam erro sem pânico e sem saída parcial.
- Os formatos de escritório exigidos pelo portão abrem em Microsoft Office e LibreOffice sem reparo inesperado, com versões e logs registrados.
- O inventário legal e o artefato de distribuição correspondem aos commits efetivos, fontes, ativos e notices.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `scripts/auditar.sh` passam quando executados na toolchain declarada. O relatório deve registrar o resultado real de cada execução.

## Riscos e respostas

| Risco | Efeito | Resposta de execução |
|---|---|---|
| Fase 1 sem `Manter` | Implementação de Fase 2 sem autorização do plano | Parar no Portão P0 e registrar a pendência. |
| Protótipo ou resolução ausente | Impossibilidade de afirmar igualdade visual | Obter referência aprovada antes das capturas; não substituir por inspeção subjetiva. |
| Perda silenciosa em DOCX, XLSX ou PPTX | Arquivo válido, mas semanticamente empobrecido | Adaptador preservável, matriz por recurso e round-trip com fixture rica. |
| Parser de fórmula por substituição | Alteração de strings, separadores ou referências | Tokenização/parser ou tabela limitada com casos hostis. |
| API alpha dos motores | Plano baseado em capacidade inexistente | Confirmar o commit efetivo, manter adaptador e marcar não suporte quando necessário. |
| Divergência entre Cargo e `THIRD_PARTY.md` | Artefato não auditável | Fixar uma origem, alinhar manifests e preservar notices antes de distribuir. |
| `third_party/` ausente e script com commit implícito | Importação não reproduzível ou histórico alterado | Separar verificação de importação, impedir commit automático e exigir árvore limpa/autorização. |
| Dependência transitiva com alternativa GPL/LGPL | Seleção legal não documentada | Registrar escolha MIT/Apache e falhar auditoria se a escolha não for verificável. |
| Foco e contraste incompletos | Fase 2 visualmente aceitável, mas inacessível | Componentes comuns, matriz WCAG real e testes de teclado/semântica. |
| Botões inertes | Usuário interpreta aparência como capacidade | Desabilitar ou mostrar estado localizado até haver serviço e teste. |
| Sobrescrita/autosave prematuro | Perda ou corrupção do original | ADR de salvar/salvar como, backup e escrita segura antes de ativar. |
| Fixtures sem proveniência | Violação de licença ou distribuição indevida | Preferir fixtures sintéticas e registrar origem/licença por arquivo. |
| CI tratado como prova de compatibilidade | Falso aceite de Office, LibreOffice ou visual | Manter jobs e laudos separados por ambiente; não esconder o que não foi executado. |

## Portões de saída

1. **Saída P0:** Fase 1 mantida pelo Juiz, com ida e volta externa documentada.
2. **Saída P1:** commits, licenças, notices, ativos e política de terceiros reconciliados; distribuição ainda só pode ser liberada após os demais portões.
3. **Saída P2:** contratos de comando, arquivo, capacidades e preservação aprovados em ADR.
4. **Saída P3:** referência visual disponível e comparação reproduzível das cinco telas.
5. **Saída Fase 2:** critérios visuais, i18n, comandos, acessibilidade, recentes e estado honesto atendidos; Carrasco e Juiz emitem vereditos por agente.
6. **Saída Fase 3:** cada recurso publicado tem teste, round-trip e matriz; formatos fora do escopo são rejeitados explicitamente; compatibilidade externa exigida está registrada.
7. **Saída de distribuição:** não pertence a esta síntese. Empacotamento, instaladores e release ficam para a Fase 4, depois de NOTICE, artefatos e máquinas limpas serem tratados em frente própria.

## Evidência desta síntese

Nenhum teste de código, auditoria, build, captura visual ou abertura em aplicativo externo foi executado durante a redação desta síntese. As afirmações sobre o estado atual e os comandos verdes são transcrições consolidadas dos relatórios existentes, que identificam suas próprias datas, comandos e limites. A implementação futura deve registrar novas execuções separadamente e não reutilizar este documento como prova de aprovação.

## Fontes locais consolidadas

- `docs/PLANO_DE_FASES.md`
- `README.md`
- `AGENTS.md`
- `docs/ARQUITETURA.md`
- `docs/DECISOES.md`
- `docs/MARCA.md`
- `docs/FRONTEND.md`
- `docs/THIRD_PARTY.md`
- `docs/LICENCAS.md`
- `scripts/auditar.sh`
- `scripts/importar-bases.sh`
- `docs/agentes/fase-2-3/01-arquitetura.md`
- `docs/agentes/fase-2-3/02-licencas.md`
- `docs/agentes/fase-2-3/03-1-planilhas.md`
- `docs/agentes/fase-2-3/03-2-texto.md`
- `docs/agentes/fase-2-3/03-3-apresentacao.md`
- `docs/agentes/fase-2-3/03-4-pdf.md`
- `docs/agentes/fase-2-3/04-identidade.md`
- `docs/agentes/fase-2-3/05-qa.md`
- `docs/agentes/fase-2-3/06-build.md`
- `docs/agentes/fase-2-3/08-telas.md`
