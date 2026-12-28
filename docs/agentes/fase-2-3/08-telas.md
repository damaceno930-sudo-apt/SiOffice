# Agente 8 — comparação das telas com os protótipos

**Identificador:** `agente-8-telas`  
**Data do levantamento:** 28/12/2026  
**Checkout observado:** branch `fase-1`, HEAD `601541b` (`feat: renderizar páginas PDF no SiPDF`)  
**Escopo:** levantamento técnico executável das telas, sem alterar código compartilhado, sem commit e sem push.

## 1. Parecer executivo

**Status: PARCIAL / NÃO APROVAR O FECHAMENTO DA FASE 2 OU DA FASE 3.**

O binário Rust já exibe uma tela inicial e quatro módulos no mesmo aplicativo, com paleta e fontes parcialmente alinhadas à identidade visual. A tela inicial é desenhada manualmente em `inicio.rs` e usa os PNGs incluídos; os editores exibem uma barra de título, uma faixa de abas e uma segunda linha de botões. Porém, o checkout não contém os protótipos HTML aprovados nem capturas de referência com resolução oficial. Portanto não é possível afirmar igualdade visual, medidas, espaçamentos ou comportamento lado a lado, que são o portão explícito da Fase 2.

Mesmo sem a referência HTML, há divergências objetivas no código: a ribbon é estática, os botões da segunda linha são desabilitados e não despacham comandos, os textos não passam por `si-i18n`, a tela inicial mostra recentes fictícios e os itens laterais não têm ação real. O SiPDF não implementa a barra dupla, miniaturas/estrutura e inspetor exigidos pelo manual. O `si-theme` fornece apenas tema/cores básicos, e `si-ui` somente converte o tema para `egui::Visuals`; não há componentes comuns de ribbon, foco, acessibilidade ou comandos.

A Fase 3 também está apenas em fatias demonstráveis: texto simples em DOCX, grade limitada e fórmulas em XLSX, título/corpo simples em PPTX e criação/validação/renderização de PDF. Os recursos anunciados pela interface não podem ser tratados como entregues sem matriz de capacidades, estados honestos e testes de round-trip.

## 2. Evidência de estado real

- `git log` mostra a sequência de abertura de PPTX (`5910141`), abertura de PDF (`ae0eb28`) e renderização de PDF (`601541b`).
- `./scripts/auditar.sh` foi executado nesta rodada e passou: `OK formatação`, `OK clippy`, `OK testes`, `OK uma só versão do egui`, `Falhas: 0`.
- A verificação acima é um portão técnico de compilação/lint/testes. Não é evidência de comparação visual, de abertura em Microsoft Office/LibreOffice, de acessibilidade de widgets nem de recursos de edição.
- `git status --short` já apresentava somente a pasta de relatórios desta rodada como não rastreada; este relatório é o único artefato produzido pelo agente.
- Não há arquivo `sioffice_inicio_v2.html` nem outro protótipo HTML no checkout. O comentário em `inicio.rs` menciona esse nome, mas o arquivo não está disponível para comparação.
- `docs/MARCA.md` contém apenas diretrizes, paleta, tipografia e descrição textual da interface; não define as dimensões completas das telas.

## 3. Comparação técnica por tela

### 3.1 Shell/tela inicial

**Implementado:** `apps/sioffice/src/inicio.rs` desenha fundo, lateral, marca, navegação, quatro cartões de criação e uma seção de arquivos recentes. Os cartões são clicáveis e abrem `Modulo::Texto`, `Planilhas`, `Apresentacao` ou `Pdf`. `instalar_fontes` carrega Inter e Plus Jakarta Sans. A janela nasce em 1280x720 em `main.rs`.

**Divergências/lacunas verificáveis:**

1. As dimensões são números locais (`248`, `296`, `193`, `24`, `38` etc.), não tokens de `si-theme`; sem protótipo HTML não há como confirmar se são as medidas aprovadas.
2. Os itens “Abrir arquivo local”, “Modelos”, “Agente IA”, “Configurações” e “Sobre” apenas recebem `Sense::hover()` e exibem “Ainda não implementado”; não têm navegação, estado de foco ou comando.
3. A tela sempre imprime “Nenhum arquivo recente.” e não consulta `si-db`, embora `Banco::listar_recentes` exista.
4. O texto “Nuvens” e demais rótulos estão fixos em código, contrariando a exigência de `si-i18n`.
5. A tela inicial usa um conjunto de cores próprio (`si_theme::inicio`) em vez de um sistema semântico completo de tokens para superfícies, bordas, estados e foco.
6. Não há captura comparativa nem registro de diferenças na pasta de evidências.

**Arquivos a alterar na implementação futura:**
`apps/sioffice/src/inicio.rs`, `apps/sioffice/src/main.rs`, `crates/ui/si-theme/src/lib.rs`, `crates/ui/si-ui/src/lib.rs`, `crates/servicos/si-i18n/src/lib.rs`, e integração com `crates/servicos/si-db/src/lib.rs`/`migracoes/0001_inicial.sql` apenas se o esquema não bastar.

### 3.2 Shell/ribbon comum dos editores

`apps/sioffice/src/main.rs:42-135` monta todas as telas. A barra de título usa o destaque do módulo; o botão “Início” retorna ao shell. As abas e comandos são arrays de `&str` escolhidos por `match` do módulo.

**Divergências/lacunas verificáveis:**

1. As quatro ribbons são uma sequência de botões, não uma composição de abas, grupos, separadores, ícones, estados e dimensões comprovados contra protótipo.
2. A segunda linha é chamada com `ligado = false`; os controles aparecem desabilitados e nenhum comando é enviado ao motor.
3. Não existem IDs estáveis de comando compartilhados por ribbon, menu, atalho ou automação.
4. O botão “Início” e todos os rótulos são literais; não passam por `si-i18n`.
5. `si-ui` não fornece componente de ribbon, barra de título, busca de comandos, indicador “Salvo localmente”, foco visível ou metadados de nome/papel/estado acessível.
6. Os editores aplicam o tema durante `editor`, mas o conteúdo, dimensões e estados não são derivados de tokens semânticos completos.
7. Não há protótipo/captura na mesma resolução para verificar largura, altura, alinhamento, wrapping, ícones e estados.

**Arquivos prioritários:**
`apps/sioffice/src/main.rs`, `crates/ui/si-ui/src/lib.rs`, `crates/ui/si-theme/src/lib.rs`, `crates/servicos/si-i18n/src/lib.rs` e, para política comum de abrir/salvar/mensagens, `apps/sioffice/src/arquivo.rs`.

### 3.3 SiTexto

`apps/sioffice/src/texto.rs` oferece campo de caminho, Abrir, Salvar como, aviso e `TextEdit` multiline. Só aceita `.docx`; abre `plain_text` e salva um documento novo a partir de `String`.

**Lacunas da Fase 2:** a ribbon comum de `main.rs` mostra “Negrito”, “Itálico”, “Estilos” e “Localizar”, mas esses controles estão desabilitados e não têm comando. A tela própria não tem editor rico, estados de seleção/formatação, indicador de salvamento ou mensagens traduzidas. O campo usa largura literal `420`, área de texto largura `640` e margem `48`, sem comprovação contra protótipo.

**Lacunas da Fase 3 que impactam a tela:** não há seleção semântica ligada a runs, negrito, itálico, preservação de estilos/tabelas, ODT ou modelos `.dotx`/`.ott`. A interface precisa declarar a capacidade como parcial e não anunciar ações inertes como funcionais.

**Arquivos prioritários:** `apps/sioffice/src/texto.rs`, `apps/sioffice/src/main.rs`, `apps/sioffice/src/arquivo.rs`, `crates/ui/si-theme/src/lib.rs`, `crates/ui/si-ui/src/lib.rs`, `crates/servicos/si-i18n/src/lib.rs`; o modelo/adaptador rico deve ser um novo crate sem `egui`, definido por ADR antes de ligar os botões.

### 3.4 SiPlanilhas

`apps/sioffice/src/planilha.rs` monta uma grade fixa de 8 colunas x 20 linhas, mostra resultados calculados sem foco e fórmula com foco, lê apenas a primeira aba e gera XLSX mínimo. Fórmulas em português são convertidas por substituições textuais.

**Lacunas da Fase 2:** o shell usa ribbon estática com “Colar”, “Copiar”, “Mesclar”, “Moeda (R$)” e “AutoSoma”, todos desabilitados. A grade usa dimensões ad hoc (`95x20`, espaçamento `[2,2]`) e não há estados visuais de seleção, erro, foco, desabilitado e abas comparáveis ao protótipo. O aviso “Primeira aba aberta, sem formatação” é uma limitação funcional não traduzida.

**Lacunas da Fase 3:** sem formatação de células, múltiplas abas, gráficos, preservação de workbook, ODS, modelos `.xltx`/`.ots` ou matriz de capacidades. A tradução textual pode alterar separadores/números em strings e precisa de casos hostis.

**Arquivos prioritários:** `apps/sioffice/src/planilha.rs`, `apps/sioffice/src/main.rs`, `apps/sioffice/src/arquivo.rs`, `crates/ui/si-theme/src/lib.rs`, `crates/ui/si-ui/src/lib.rs`, `crates/servicos/si-i18n/src/lib.rs`; o serviço de workbook/fórmula deve ser extraído sem `egui` antes do refinamento da grade.

### 3.5 SiApresentação

`apps/sioffice/src/apresentacao.rs` representa cada slide como `(String, String)`, com campos de título/corpo e seleção textual “Slide N”. Há abrir/salvar PPTX, adicionar slide e teste unitário de round-trip do modelo simplificado.

**Lacunas da Fase 2:** a ribbon usa abas estáticas (“Arquivo”, “Início”, “Inserir”, “Design”, “Transições”, “Exibir”) e comandos desabilitados (“Colar”, “Novo Slide”, “Layout”, “Organizar”). Não existe canvas visual, miniaturas laterais, painel de propriedades, estados de seleção ou layout de slide conforme protótipo. Os campos usam larguras literais e placeholders que não estão no catálogo de tradução.

**Lacunas da Fase 3:** imagens, formas, estilos, layouts, notas, transições e preservação de elementos não editados não estão implementados; `.odp`, `.potx` e `.otp` não têm caminho funcional. A importação agrega textos de formas e perde posição/semântica.

**Arquivos prioritários:** `apps/sioffice/src/apresentacao.rs`, `apps/sioffice/src/main.rs`, `crates/ui/si-theme/src/lib.rs`, `crates/ui/si-ui/src/lib.rs`, `crates/servicos/si-i18n/src/lib.rs`; o adaptador rico de slides deve ser separado da tela.

### 3.6 SiPDF

`apps/sioffice/src/pdf.rs` valida PDF, cria PDF simples a partir de texto e renderiza uma página por vez com navegação anterior/próxima. `main.rs` força `Modo::Escuro` para o módulo.

**Divergências/lacunas verificáveis:**

1. O Manual exige tema escuro técnico `#1E242B`, barra de ferramentas dupla, painel lateral de miniaturas/estrutura e inspetor à direita. O código tem apenas a barra genérica e uma faixa única de comandos.
2. A ribbon exibe “Editar Texto”, “Marca-texto” e “Assinar”, mas todos os comandos aparecem desabilitados/inertes; a tela não informa uma matriz de capacidade.
3. Não há miniaturas, bookmarks/estrutura, inspetor, anotações, assinatura, edição de conteúdo ou seleção estrutural.
4. O PDF renderizado é mostrado como textura; ainda não há evidência visual de que o chrome fique escuro sem recolorir os pixels da página.
5. A navegação é sequencial; não há seleção por miniatura nem zoom/rotação/estado de página do protótipo.
6. Não há captura comparativa na resolução alvo.

**Arquivos prioritários:** `apps/sioffice/src/pdf.rs`, `apps/sioffice/src/main.rs`, `crates/ui/si-theme/src/lib.rs`, `crates/ui/si-ui/src/lib.rs`, `crates/servicos/si-i18n/src/lib.rs`; o serviço PDF deve ser separado da UI antes de anotações/estrutura.

## 4. Identidade visual e ativos

Pontos positivos observados:

- `si-theme` centraliza a paleta oficial: `#1E3A5F`, `#1E40AF`, `#047857`, `#C2410C`, `#991B1B`, `#F4F6F9` e `#1E242B`.
- `inicio.rs` registra Inter e Plus Jakarta Sans.
- Existem SVGs para símbolo `S`, aplicativos, documentos e modelos em `assets/identidade/`.
- `apps/sioffice/assets` possui PNGs para cartões, navegação e ícones de aplicativo.
- Os testes de `si-theme` verificam pares básicos de contraste.

Lacunas/riscos:

- O tema ainda não modela semanticamente borda, separador, hover, pressionado, foco, seleção de página, erro, desabilitado, superfícies de painéis e tipografia/dimensões.
- Os testes de contraste cobrem `Tema::para`, não cada componente/estado real da tela; `egui::Visuals` sozinho não comprova anel de foco, nome, papel e estado acessíveis.
- A proveniência/licença de cada ativo visual não está demonstrada no uso efetivo; deve ser registrada conforme `AGENTS.md` e `docs/THIRD_PARTY.md`/`ATTRIBUTION.md`.
- Os PNGs têm dimensões de arquivo conhecidas (cartões 312x256, navegação 36x36, símbolo 68x68 e ícones de app 109x109 ou 200x200), mas isso não prova a escala aprovada no protótipo.
- A busca de texto em ativos não encontrou referências textuais a marcas de terceiros, mas a auditoria de marca deve verificar a renderização efetiva dos cabeçalhos, janela e documentos PDF.

## 5. Arquivos exatos a alterar, por prioridade

### P0 — bloqueios de evidência e contratos

1. Adicionar/obter os protótipos HTML aprovados e registrar resolução oficial; sem isso o Agente 8 não consegue emitir comparação de igualdade.
2. `docs/MARCA.md` ou diretório de evidências: fixar medidas, estados, textos e decisões dos protótipos, sem copiar textos ilustrativos.
3. Novo ADR/atualização de `docs/DECISOES.md`: IDs de comando, contrato de capacidade (`suportado`, `parcial`, `não suportado`), comportamento de ações inertes e política de captura visual.
4. `crates/servicos/si-i18n/src/lib.rs`: catálogo de abas, comandos, placeholders, avisos, erros e nomes acessíveis.
5. `crates/ui/si-theme/src/lib.rs`: tokens semânticos de medidas, fontes, bordas, espaçamentos, estados e painéis PDF.
6. `crates/ui/si-ui/src/lib.rs`: componentes comuns de barra de título, ribbon, botão com estado, foco acessível e indicador de capacidade.

### P1 — shell e telas

1. `apps/sioffice/src/main.rs`: reduzir arrays/strings inline; compor shell/ribbon por componentes e IDs; conectar comandos e estados.
2. `apps/sioffice/src/inicio.rs`: recentes do banco, ações honestas para itens não implementados, foco/teclado e tokens.
3. `apps/sioffice/src/arquivo.rs`: mensagens traduzidas e contrato comum de abrir/salvar/salvar como; manter anti-sobrescrita até existir fluxo explícito.
4. `apps/sioffice/src/texto.rs`, `planilha.rs`, `apresentacao.rs` e `pdf.rs`: expor à UI somente estado/capacidades e comandos, sem inventar recursos.
5. `crates/servicos/si-db/src/lib.rs` e migração apenas para completar persistência de recentes/configurações; a API existente já suporta listar recentes.

### P2 — dependências da Fase 3 que alteram as telas

1. Novos crates de adaptador/modelo sem `egui` para documento rico, workbook, slides e PDF.
2. `apps/sioffice/Cargo.toml` para dependências aprovadas e fixadas; nenhuma dependência nova sem licença compatível e registro.
3. Fixtures reais/licenciadas e matriz de capacidades por extensão/operação.
4. `scripts/auditar.sh` somente quando houver checks visuais/reprodutíveis; não substituir comparação lado a lado por compilação.

## 6. Dependências e riscos

- **Bloqueio formal:** `PLANO_DE_FASES.md` exige veredito “Manter” da Fase 1 antes de começar a Fase 2. O checkout não traz evidência de ida e volta em Microsoft Office e LibreOffice.
- **Referência ausente:** sem protótipos HTML aprovados e resolução fixa, qualquer “igual” seria subjetivo; os PNGs de ativos não bastam.
- **Mistura UI/motor:** os módulos leem, transformam e salvam formatos dentro de funções que também desenham widgets; isso impede comandos comuns, testes sem UI e estados honestos.
- **Falsa promessa:** botões de formatação, edição PDF e operações de slide aparecem no chrome embora não executem nada. Devem ser implementados, removidos ou marcados explicitamente como não suportados.
- **i18n incompleto:** o catálogo atual só tem formatação monetária; mover todos os textos fixos exige API/catalogação e pode impactar todos os módulos.
- **Acessibilidade:** contraste de tokens não garante foco, teclado, nome/papel/estado e sinal que não dependa só de cor.
- **Preservação:** os modelos atuais reduzem documentos a `String`, grade limitada ou título/corpo, descartando recursos não editados.
- **Formatos:** ODT/ODS/ODP e modelos continuam não demonstrados; não declarar suporte pela extensão do arquivo.
- **PDF:** capacidade do PdfCraft para bookmarks, anotações e edição precisa ser confirmada no commit fixado antes de desenhar controles funcionais.
- **Ativos/licenças:** registrar origem, licença e alterações de fontes, ícones, SVGs e fixtures antes de distribuição.
- **Teste visual instável:** capturas precisam de resolução, escala de DPI, fonte carregada e estado de dados determinísticos; caso contrário diferenças de ambiente serão confundidas com regressões.

## 7. Critérios de aceite

### Fase 2 — tela

1. Protótipo HTML aprovado/captura e aplicação na mesma resolução, DPI e estado de dados para shell, SiTexto, SiPlanilhas, SiApresentação e SiPDF.
2. Comparação lado a lado arquivada para cada tela; toda divergência tem componente, arquivo, decisão e status.
3. Nenhuma cor, dimensão, fonte, espaçamento, borda ou estado novo é literal na tela; tudo provém de `si-theme`/ativos aprovados.
4. Ribbon, menu, atalho e automação chamam os mesmos IDs estáveis de comando.
5. Controles têm foco visível, navegação por teclado sem armadilha e nome/papel/estado; cor não é o único sinal.
6. Textos e mensagens estão no catálogo pt-BR de `si-i18n`.
7. Recentes/configurações persistem pelo `si-db` e sobrevivem a reinício local.
8. SiPDF exibe chrome grafite técnico, barra dupla, painel lateral e inspetor conforme referência; pixels renderizados do PDF não são recoloridos.
9. Recursos não suportados aparecem desabilitados ou com estado/mensagem honesta, nunca como operação aparentemente bem-sucedida.

### Fase 3 — recursos que a tela anuncia

1. Existe matriz por sistema, extensão e operação: abrir, editar, salvar, preservar, exportar e limitações.
2. Cada linha publicada tem teste automatizado ou de integração correspondente.
3. SiTexto comprova negrito/itálico e preservação de propriedades não editadas na fixture.
4. SiPlanilhas comprova fórmulas, formatação coberta, múltiplas abas/dados conforme escopo e preservação.
5. SiApresentação comprova alteração de texto e preservação de slides/elementos não editados conforme escopo.
6. SiPDF comprova navegação, renderização e somente as anotações/estrutura realmente suportadas.
7. Formatos fora do escopo retornam aviso em português sem criar arquivo enganoso.
8. Round-trip é verificado no modelo/bytes e, para formatos de escritório, em Office/LibreOffice quando o portão exigir.
9. `cargo fmt`, `cargo clippy`, `cargo test` e `scripts/auditar.sh` continuam verdes.

## 8. Testes planejados

1. Fixar a resolução do protótipo e capturar shell, cada ribbon, grade/editor/canvas e SiPDF em estado determinístico; gerar montagem lado a lado e lista de divergências.
2. Testar snapshots/medidas de componentes de `si-ui` e tokens semânticos de `si-theme`, incluindo normal, hover, pressionado, foco, seleção, erro e desabilitado.
3. Testar teclado: tabulação, ativação, retorno ao shell, foco visível e ausência de armadilha.
4. Testar nomes, papéis e estados acessíveis dos controles; validar contraste de texto >= 4,5:1 e controles/foco >= 3:1.
5. Testar que todos os rótulos e mensagens são resolvidos por `si-i18n` e que recursos parciais/não suportados são comunicados.
6. Testar `si-db`: registrar recente ao abrir, ordenar, limitar, atualizar duplicata e restaurar após reinício.
7. SiTexto: fixture DOCX com negrito, itálico, estilos, tabela, acentos e conteúdo desconhecido; abrir, editar, salvar e reabrir; verificar que recursos não editados não desaparecem.
8. SiPlanilhas: fixture com várias abas, estilos, números brasileiros, fórmulas, strings com vírgula/ponto-e-vírgula, booleanos e células fora da grade; verificar cálculo e preservação.
9. SiApresentação: fixture com vários slides, layouts, texto, imagem e forma; alterar um texto e verificar ordem, quantidade e atributos não editados.
10. SiPDF: fixture multipágina com metadados/bookmarks e PDF inválido; validar contagem, renderização, navegação, estados das ferramentas e anotações somente se suportadas.
11. Testes hostis: ZIP truncado, XML malformado, PDF vazio/corrompido, extensão incompatível e caminho sem permissão; nenhum caso deve causar pânico.
12. Testes externos de abertura no Microsoft Office e LibreOffice para formatos do portão da Fase 1 e recursos da Fase 3.
13. Reexecutar `./scripts/auditar.sh` e registrar toolchain Rust efetivamente usada no laudo do Carrasco.

## 9. Conclusão e encaminhamento

O trabalho visual deve ser encaminhado como **Atualizar**, não como “Manter”: há uma base aproveitável (shell inicial, fontes, paleta, ativos e navegação dos cartões), mas faltam referência visual verificável, componentes de UI compartilhados, i18n, comandos estáveis, acessibilidade, recentes reais e o layout PDF previsto. A implementação da Fase 3 deve permanecer explicitamente parcial até que os motores/adaptadores preserváveis e os testes de round-trip estejam separados da UI.

A primeira entrega executável do Agente 8 após disponibilizar os protótipos deve ser uma matriz de comparação por tela/resolução, acompanhada de capturas lado a lado. Só depois dela devem ser ajustados tokens e componentes comuns; em seguida, cada módulo pode conectar seus estados reais sem anunciar capacidades inexistentes.

## 10. Arquivos revisados

- `/home/ubuntu/SiOffice/docs/PLANO_DE_FASES.md`
- `/home/ubuntu/SiOffice/docs/agentes/MANUAL.md`
- `/home/ubuntu/SiOffice/AGENTS.md`
- `/home/ubuntu/SiOffice/docs/MARCA.md`
- `/home/ubuntu/SiOffice/docs/FRONTEND.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/01-arquitetura.md`
- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/inicio.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/texto.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/planilha.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/apresentacao.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/pdf.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-db/src/lib.rs`
- ativos em `/home/ubuntu/SiOffice/assets/identidade/` e `/home/ubuntu/SiOffice/apps/sioffice/assets/`
- `/home/ubuntu/SiOffice/scripts/auditar.sh`

Nenhum arquivo de código compartilhado foi alterado nesta rodada.
