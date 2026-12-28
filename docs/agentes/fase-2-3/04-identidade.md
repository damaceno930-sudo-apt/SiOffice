# Agente 4 — identidade visual, design system e WCAG

**Escopo da rodada:** levantamento técnico executável das Fases 2 e 3. Nenhum arquivo de código compartilhado foi alterado. Não houve commit nem push.

## Parecer executivo

**Status: PARCIAL / BLOQUEADO para fechamento das Fases 2 e 3.**

A paleta oficial já está concentrada parcialmente em `crates/ui/si-theme/src/lib.rs`, com cálculo de contraste WCAG 2.1 e temas claro/escuro. Os pares básicos da paleta passam nos limiares previstos. A implementação visual ainda não é um design system utilizável pelas telas: `si-ui` apenas converte `Tema` em `egui::Visuals`, sem componentes de ribbon, barra de título, foco, estados de controle, nomes/papéis/estados acessíveis ou comandos estáveis.

O shell em `apps/sioffice/src/main.rs` desenha textos, abas, botões, dimensões e estados diretamente. As ribbons dos quatro módulos são estáticas. Os rótulos estão fora de `si-i18n`, cujo catálogo atual só formata moeda. A tela inicial em `inicio.rs` usa tokens de cor próprios do módulo, mas ainda desenha medidas e textos literais, exibe “Ainda não implementado” somente em hover e apresenta “Nenhum arquivo recente” sem consultar `si-db`.

O SiPDF aplica o modo escuro e a cor de destaque, mas ainda não possui a barra dupla, os painéis de miniaturas/estrutura e o inspetor exigidos pelo manual. Não há evidência de comparação lado a lado com protótipos aprovados. Portanto, a base visual pode ser preservada como ponto de partida, mas não pode ser considerada entrega da Fase 2.

## Estado real observado

### Tema e tokens

`si-theme` possui:

- `Cor`, conversão hexadecimal, luminância relativa e função `contraste`;
- paleta oficial: `#1E3A5F`, `#1E40AF`, `#047857`, `#C2410C`, `#991B1B`, `#F4F6F9` e `#1E242B`;
- enumeração dos cinco módulos e destaque por módulo;
- modos claro e escuro, com SiPDF escuro por padrão;
- `Tema` com apenas fundo, superfície, texto, destaque e texto sobre destaque;
- testes de contraste dos pares principais e teste de abertura do SiPDF no modo escuro.

A estrutura não cobre tokens semânticos necessários para estados e componentes: borda, separador, texto secundário, texto desabilitado, superfície elevada, hover, pressionado, foco, seleção de item, erro, sucesso, aviso, fundo de ribbon, painel lateral, canvas, miniatura e inspetor. Também não há contrato de tipografia, tamanhos, espaçamentos, raios e espessuras de borda no crate.

Há um módulo `si_theme::inicio` com cores específicas da tela inicial. Isso evita alguns literais de cor em `inicio.rs`, mas não substitui tokens semânticos nem resolve as dimensões e textos fixados no código.

### Contraste verificado

O portão executado pela rodada calculou os seguintes pares, usando a fórmula WCAG implementada no tema:

| Par | Razão | Leitura |
|---|---:|---|
| Branco sobre Azul Corporativo | 11,50:1 | AAA para texto normal |
| Branco sobre Azul SiTexto | 8,72:1 | AAA para texto normal |
| Branco sobre Verde SiPlanilhas | 5,48:1 | AA para texto normal |
| Branco sobre Terracota SiApresentação | 5,18:1 | AA para texto normal |
| Branco sobre Vinho SiPDF | 8,31:1 | AAA para texto normal |
| Grafite sobre Neutro | 14,45:1 | AAA para texto normal |
| Branco sobre seleção da tela inicial | 5,17:1 | AA para texto normal |
| Texto apagado da tela inicial sobre fundo | 6,15:1 | AA para texto normal |

Esses resultados não validam a interface completa. Não foram testados, no código, todos os estados reais de botões, abas, foco, desabilitado, hover e pressionado. Também não há teste automatizado do requisito de contraste mínimo de 3:1 para componentes gráficos e indicadores de foco, nem teste de que cor não seja o único sinal de estado. O teste atual exige contraste de texto muito alto para `Tema`, mas não representa a matriz real de componentes.

### Tipografia e ativos

`inicio.rs` registra arquivos locais de Inter e Plus Jakarta Sans e os usa para corpo e títulos. Os arquivos de licença locais existem em `apps/sioffice/assets/fontes/`, mas a origem, versão e associação de licença de cada fonte ainda precisam ser alinhadas ao inventário de ativos e ao `NOTICE`/documentação de terceiros.

A busca nos ativos de identidade e do aplicativo não encontrou referências textuais a Adobe, Acrobat, Foxit ou ArtCraft. Existem SVGs para o símbolo `S`, cinco aplicativos, formatos de documentos e modelos `DOTX/OTT`, `POTX/OTP` e `XLTX/OTS`. Isso reduz o risco de marca de terceiros nos arquivos visuais, mas não prova que todos os SVGs sejam usados pelos cabeçalhos, ícones de janela, tipos de documento e telas. A aplicação ainda usa PNGs de cartões e ícones embutidos; é necessário auditar o uso efetivo e a proveniência de cada ativo.

Os PNGs dos cartões são `312x256`; o símbolo da marca é `68x68`; os ícones de aplicativos são `109x109` ou `200x200`; ícones de navegação são `36x36`. Esses tamanhos descrevem os arquivos, mas não comprovam a escala final exigida pelos protótipos.

## Lacunas da Fase 2

1. **Tokens:** expandir `si-theme` para tokens semânticos de cor, tipografia, espaçamento, borda, raio, foco, seleção, erro e estados de controle. O código de tela não deve escrever valores visuais diretamente.
2. **Componentes comuns:** ampliar `si-ui` com barra de título, ribbon, abas, botão de comando, grupo de comandos, painel lateral, miniaturas, estrutura, inspetor e indicadores de estado. Os componentes precisam aceitar estado e ID de comando estável.
3. **Comandos:** ribbon, menu, atalho e automação devem despachar o mesmo comando. A aparência de recurso não implementado deve ser desabilitada ou acompanhada de mensagem explícita em português.
4. **Tradução:** mover todos os textos de usuário para `si-i18n`, incluindo abas, comandos, estado de arquivo, erros, recursos parciais/não suportados, nomes acessíveis e mensagens da tela inicial.
5. **SiTexto, SiPlanilhas e SiApresentação:** reconstruir as telas conforme protótipos aprovados, mantendo ribbon limpa, conteúdo do documento fora da recoloração do tema e estados de seleção/edição visíveis.
6. **SiPDF:** implementar o esqueleto visual de tema escuro técnico com barra dupla, painel lateral de miniaturas/estrutura e inspetor. Se alguma capacidade não estiver implementada, o painel deve mostrar estado honesto, não uma árvore ou ferramenta fictícia.
7. **Tela inicial:** substituir textos e dimensões ad hoc por tokens e componentes. Integrar recentes com `si-db`; não apresentar “Nenhum arquivo recente” como estado definitivo se o banco não foi consultado.
8. **Acessibilidade:** garantir foco visível, ordem de tabulação, navegação completa por teclado e nome, papel e estado de cada controle. A cor não pode ser o único indicador de seleção, erro ou disponibilidade.
9. **Evidência visual:** obter protótipos HTML aprovados ou capturas de referência na resolução-alvo. Produzir captura do shell, das três ribbons, do canvas/grade/texto e do layout PDF, sempre lado a lado e com divergências listadas.

O portão da Fase 2 só pode ser considerado atendido quando não houver diferença visual não listada e quando todos os componentes e estados tiverem evidência de teclado, acessibilidade e contraste.

## Lacunas da Fase 3 que impactam identidade e UX

A edição essencial dos módulos ainda está parcialmente implementada, conforme os relatórios dos Agentes 3.1 a 3.4. A responsabilidade de identidade não substitui a implementação dos motores, mas a UI deve refletir honestamente a matriz de capacidades:

- **SiTexto:** negrito, itálico e preservação de formatação são apenas rótulos visuais hoje. A ribbon precisa representar seleção, estado alternado e indisponibilidade sem anunciar recurso inexistente.
- **SiPlanilhas:** a grade é fixa em 8x20, a primeira aba é usada e os comandos de formatação são decorativos. A UI deve indicar limites, capacidade parcial e erro sem depender somente de cor.
- **SiApresentação:** o modelo é reduzido a título/corpo. Não há canvas rico, miniaturas, formas, imagens, layouts preserváveis ou comandos de formatação comprovados.
- **SiPDF:** “Editar Texto”, “Marca-texto” e “Assinar” aparecem na ribbon, mas são inertes. Devem ser removidos/desabilitados até existir comando, serviço e teste de round-trip. O visual do documento renderizado não pode ser recolorido pelo tema.

Cada recurso que permanecer visível precisa de estado de capacidade (`suportado`, `parcial` ou `não suportado`), mensagem localizada e teste correspondente. A Fase 3 depende dos contratos de comando, i18n e tokens da Fase 2, mas a implementação dos motores deve continuar separada de `si-ui`.

## Arquivos exatos a alterar

### Prioridade P0 — fundação visual e acessibilidade

- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`: adicionar tokens semânticos e tipográficos, estados de controle, dimensões, espaçamentos, bordas, foco, seleção e painéis PDF; ampliar matriz de contraste e testes.
- `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`: criar componentes comuns de ribbon, barra, abas, botões, grupos, foco, acessibilidade e painéis; receber IDs/estado de comando sem conhecer motores.
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`: catálogo pt-BR para rótulos, comandos, mensagens de capacidade, erros, recentes, configurações e nomes acessíveis.
- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`: remover literais e ribbons inline; compor shell, componentes, IDs e despacho comum; aplicar modo e tokens de forma centralizada.
- `/home/ubuntu/SiOffice/apps/sioffice/src/inicio.rs`: trocar textos/dimensões desenhados diretamente por catálogo e tokens; integrar ações reais e recentes consultados por `si-db`.
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`: fornecer mensagens de arquivo pelo i18n e estados de abertura/salvamento coerentes com os controles.

### Prioridade P1 — telas por módulo

- `/home/ubuntu/SiOffice/apps/sioffice/src/texto.rs`: expor estado de seleção/formatação e capacidades à UI; não anunciar negrito/itálico enquanto forem inertes.
- `/home/ubuntu/SiOffice/apps/sioffice/src/planilha.rs`: expor seleção, fórmula, abas, dimensões e capacidades; manter conteúdo da planilha fora da recoloração de tema.
- `/home/ubuntu/SiOffice/apps/sioffice/src/apresentacao.rs`: expor estado visual do slide, seleção e capacidades sem misturar canvas com motor.
- `/home/ubuntu/SiOffice/apps/sioffice/src/pdf.rs`: expor layout, navegação, miniaturas, estrutura e inspetor em estados honestos; não recolorir pixels do PDF.

### Prioridade P2 — evidências, ativos e governança

- `/home/ubuntu/SiOffice/docs/MARCA.md`: registrar tokens semânticos, estados, tipografia, escalas, matriz WCAG e referência visual final.
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md` e `/home/ubuntu/SiOffice/docs/DECISOES.md`: registrar o contrato de tema, componentes, comandos, acessibilidade e limites de conteúdo versus chrome.
- `/home/ubuntu/SiOffice/docs/THIRD_PARTY.md`, `/home/ubuntu/SiOffice/docs/LICENCAS.md` e `/home/ubuntu/SiOffice/NOTICE`: alinhar origem, versão e licença das fontes, ícones e demais ativos.
- `/home/ubuntu/SiOffice/assets/identidade/` e `/home/ubuntu/SiOffice/apps/sioffice/assets/`: somente se a auditoria identificar variações ou ativos ausentes; preservar o símbolo `S` próprio e registrar origem.
- `/home/ubuntu/SiOffice/scripts/auditar.sh`: ampliar depois que existirem testes reproduzíveis de tokens, contraste, strings fora do i18n, ativos proibidos e matriz de capacidades. Não substituir comparação visual por grep superficial.
- Diretório de evidências em `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/`: adicionar capturas lado a lado, matriz de divergências e logs de teclado/contraste.

## Dependências e pré-condições

1. A Fase 2 só começa formalmente após o Juiz emitir `Manter` para a Fase 1. O material disponível ainda não demonstra o portão externo de Office/LibreOffice.
2. O Agente 8 precisa receber protótipos HTML aprovados e resolução exata. Os PNGs existentes não comprovam medidas nem comportamento.
3. O contrato de comandos e os estados de capacidade precisam ser definidos antes de ligar botões, abas, atalhos e automações.
4. `si-theme` deve permanecer sem dependências; serviços não devem depender de `egui`; `si-ui` não deve depender de `si-db`; o app deve compor as camadas.
5. A fonte oficial de texto deve ser `si-i18n`; mensagens parciais e não suportadas devem ser iguais na UI, CLI e MCP quando esses pontos de entrada existirem.
6. Fontes e ativos precisam de licença, origem e versão registradas antes de distribuição. A ausência de `third_party/` documentada pelos demais relatórios continua sendo bloqueio de conformidade.
7. A matriz WCAG deve cobrir texto normal, texto grande, controles, foco, desabilitado, erro, seleção e estados não dependentes apenas de cor.
8. O conteúdo de documento, célula, slide e página PDF não pode ser recolorido pelo tema da aplicação.

## Riscos e mitigação

- **Contraste falso por cobertura incompleta:** os pares básicos passam, mas estados reais podem falhar. Mitigar com tabela de tokens × estados e testes automatizados por componente.
- **Foco invisível em egui:** aplicar apenas `Visuals` não garante anel ou ordem de foco. Mitigar com componente comum, teste por teclado e captura de estados.
- **Acessibilidade sem semântica:** `Painter` e `ui.interact` usados diretamente não expõem automaticamente nome, papel e estado úteis. Mitigar com wrappers de controle e IDs acessíveis.
- **Texto fora do catálogo:** literais em `main.rs`, `inicio.rs`, módulos e `arquivo.rs` impedem consistência pt-BR. Mitigar com catálogo obrigatório e teste que detecte rótulos de UI não catalogados.
- **Promessa visual de recurso ausente:** ribbons atuais exibem comandos inertes. Mitigar por estado explícito e matriz de capacidades, removendo ou desabilitando comandos sem implementação.
- **Divergência entre protótipo e código:** não existem capturas comparativas no checkout. Mitigar com resolução fixa, captura automatizada/manual e lista de diferenças por componente.
- **Marca/ativo de terceiro:** a busca atual não encontrou referências proibidas nos ativos, mas não cobre visualização nem uso indireto de dependências. Mitigar auditando SVG/PNG usados, cabeçalhos, ícones de janela e notices.
- **Mistura de tema e documento:** um visual global pode alterar pixels ou cores do conteúdo. Mitigar separando chrome da área de documento e testando conteúdo inalterado.
- **Risco de fontes sem inventário completo:** os arquivos de licença locais existem, mas o `NOTICE`/inventário precisa ser atualizado antes de distribuição. Mitigar com checklist de origem na mesma mudança.

## Critérios de aceite

### Fase 2

- Shell e quatro telas comparados lado a lado com protótipos na mesma resolução, com todas as diferenças listadas.
- Cores, fontes, dimensões, espaçamentos, raios, bordas, estados e ícones vêm de `si-theme`/ativos aprovados.
- Todas as strings de usuário passam por `si-i18n` em pt-BR.
- Ribbon, menu, atalho e automação usam IDs de comando estáveis e o mesmo despacho.
- Todos os controles têm foco visível, navegação por teclado sem armadilha e nome, papel e estado.
- Texto normal passa 4,5:1; texto grande passa 3:1; controles e indicadores gráficos passam 3:1 quando aplicável; foco e desabilitado são testados.
- Seleção, erro, sucesso e disponibilidade têm indicador além de cor.
- SiPDF usa `#1E242B` no chrome, com barra dupla, painel lateral e inspetor conforme protótipo; pixels da página não são recoloridos.
- Ícones de aplicativo, documento e modelos usam exclusivamente o conjunto aprovado, incluindo o símbolo geométrico `S`, sem referências de terceiros.
- Recentes e configurações mostram estado real vindo de `si-db`, ou informam a limitação explicitamente.

### Fase 3

- Cada recurso publicado possui estado de capacidade e teste próprio.
- A UI não apresenta como ativo nenhum comando sem serviço/efeito comprovado.
- Recursos parciais ou não suportados têm mensagem pt-BR consistente e não geram saída enganosa.
- Round-trip e preservação ficam sob responsabilidade dos adaptadores dos módulos, com a UI exibindo avisos de perda antes de salvar.
- O portão `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `scripts/auditar.sh` continua verde.

## Testes planejados

1. **Tema:** testar conversão de tokens para `egui::Visuals`, modos claro/escuro, destaque de cada módulo e separação entre chrome e conteúdo.
2. **WCAG:** calcular todas as combinações declaradas de texto normal, texto grande, botão, aba, hover, pressionado, foco, seleção, erro, aviso, sucesso e desabilitado; exigir os limiares correspondentes.
3. **Estados:** verificar que cada controle tem estado normal, hover, pressionado, desabilitado e foco visível; testar que estado não depende somente de cor.
4. **Teclado:** tabulação completa do shell, ribbon, menus, grade, editor de texto, canvas de slides, painel PDF e inspetor; confirmar retorno de foco e ausência de armadilha.
5. **Semântica:** verificar nome, papel e estado dos controles, incluindo abas selecionadas, botões alternados, recursos não suportados e mensagens de erro.
6. **i18n:** testar que rótulos e mensagens dos quatro módulos e da tela inicial vêm do catálogo pt-BR; testar extensão inválida, arquivo corrompido, capacidade parcial e não suportada.
7. **Comandos:** confirmar que clique, atalho e menu do mesmo recurso despacham o mesmo ID e que o estado visual acompanha o resultado real.
8. **Visual:** capturar shell, ribbons, tela de texto, grade, slides e SiPDF na resolução do protótipo; comparar lado a lado e registrar divergências por arquivo/componente.
9. **Marca:** varrer referências proibidas, conferir símbolo `S` nos ícones de aplicativo/PDF/documentos e conferir uso real dos SVGs de modelos.
10. **Fontes/ativos:** conferir carregamento de Inter e Plus Jakarta Sans, licença/origem/versão registradas e fallback sem quebra de layout.
11. **Conteúdo:** abrir documento, planilha, slide e PDF com cores próprias e confirmar que modo escuro/claro altera somente a moldura da aplicação.
12. **Capacidades:** verificar que comandos inertes ficam desabilitados ou mostram “não suportado”, sem alterar o motor nem afirmar sucesso.
13. **Regressão:** executar `./scripts/auditar.sh` na toolchain de `rust-toolchain.toml` e registrar a saída real.

## Evidências executadas nesta rodada

- Branch: `fase-1`.
- HEAD: `601541b`.
- `./scripts/auditar.sh`: `OK formatação`, `OK clippy`, `OK testes`, `OK uma só versão do egui`, `Falhas: 0`.
- Cálculo independente dos pares oficiais de contraste: resultados registrados na tabela deste relatório.
- Busca nos ativos `assets/` e `apps/sioffice/assets/`: nenhuma referência textual encontrada a Adobe, Acrobat, Foxit ou ArtCraft.
- Inventário de dimensões dos PNGs executado; não substitui comparação visual.
- O estado Git já continha os relatórios dos demais agentes como não rastreados. Este relatório é o único arquivo criado por esta entrega.

## Conclusão e ordem de execução

1. Aguardar o veredito formal da Fase 1 e registrar a evidência externa que falta.
2. Aprovar ADR de tokens, comandos, acessibilidade, capacidades e separação chrome/conteúdo.
3. Expandir `si-theme`, `si-ui` e `si-i18n` antes de refazer as telas dos módulos.
4. Integrar recentes/configurações com `si-db` e substituir a tela inicial baseada em literais.
5. Implementar shell, ribbons e layout PDF conforme protótipos, com recursos ausentes em estado honesto.
6. Conectar as telas aos estados dos motores sem colocar lógica de negócio em componentes visuais.
7. Produzir matriz de contraste, testes de teclado/semântica, capturas comparativas e auditoria de ativos.
8. Encaminhar evidências ao Carrasco e ao Juiz. O portão técnico verde atual não autoriza declarar a Fase 2 ou a Fase 3 concluída.

## Arquivos revisados

- `/home/ubuntu/SiOffice/docs/PLANO_DE_FASES.md`
- `/home/ubuntu/SiOffice/docs/agentes/MANUAL.md`
- `/home/ubuntu/SiOffice/AGENTS.md`
- `/home/ubuntu/SiOffice/docs/MARCA.md`
- `/home/ubuntu/SiOffice/docs/FRONTEND.md`
- `/home/ubuntu/SiOffice/docs/DECISOES.md`
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/01-arquitetura.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/02-licencas.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/03-1-planilhas.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/03-2-texto.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/03-3-apresentacao.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/03-4-pdf.md`
- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/inicio.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/texto.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/planilha.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/apresentacao.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/pdf.rs`
- `/home/ubuntu/SiOffice/scripts/auditar.sh`
- `/home/ubuntu/SiOffice/assets/identidade/`
- `/home/ubuntu/SiOffice/apps/sioffice/assets/`
- `/home/ubuntu/SiOffice/apps/sioffice/assets/fontes/LICENSE-Inter.txt`
- `/home/ubuntu/SiOffice/apps/sioffice/assets/fontes/LICENSE-PlusJakartaSans.txt`
