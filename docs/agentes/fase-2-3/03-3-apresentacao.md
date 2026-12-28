# Agente 3.3 — SiApresentação: edição essencial de slides

**Escopo da rodada:** levantamento técnico executável das Fases 2 e 3, sem alteração de código compartilhado, sem commit e sem push.

**Data da inspeção:** 28/12/2026.

## 1. Parecer executivo

**Status: levantamento concluído; implementação atual insuficiente para fechar as Fases 2 ou 3.**

O SiApresentação existe como uma tela dentro do binário `apps/sioffice`, com uma representação reduzida de cada slide como `(String, String)`: título e corpo. O código consegue gerar, exportar, importar e reabrir uma apresentação simples em `.pptx` usando o DeckCraft fixado no commit `abfafff02fcd41fd8309e722e228db94cfff71ff`. Há um teste unitário de ida e volta que verifica apenas título/corpo e o cabeçalho ZIP do PPTX.

A implementação não é ainda um editor essencial de slides no sentido da Fase 3. Ela não preserva nem edita um modelo rico de slides, não oferece canvas ou miniaturas, não expõe comandos de formatação, não suporta edição de imagens/formas/layouts, e não possui caminhos funcionais para `.odp`, `.potx` ou `.otp`. A importação agrega todos os textos das formas e descarta posição, ordem semântica, estilo, imagens, formas e demais atributos. A Fase 2 também não está fechada: a ribbon de apresentação é uma linha estática de rótulos sem comportamento, sem tradução e sem comandos estáveis.

O gate local atual passa, mas não é evidência de compatibilidade com Microsoft Office/LibreOffice nem de preservação de elementos não editados. O próximo trabalho deve começar pela matriz de capacidades e pelo contrato de modelo/comandos, seguido de adaptador rico separado da UI e fixtures reais licenciadas.

## 2. Estado real observado

- Branch: `fase-1`.
- HEAD observado: `601541b` (`feat: renderizar páginas PDF no SiPDF`), com o commit anterior `5910141` adicionando a abertura de PPTX.
- `git status --short` mostrou somente `docs/agentes/fase-2-3/` não rastreado, correspondente aos relatórios desta rodada; nenhum código compartilhado foi alterado por esta inspeção.
- `./scripts/auditar.sh` executado nesta rodada: passou em formatação, clippy, testes e verificação de uma única versão do egui (`Falhas: 0`).
- O workspace ainda é um único aplicativo Rust (`apps/sioffice`) com crates compartilhados de tema, UI, banco e i18n; não existe um crate próprio de motor/adaptador de slides.
- Dependências efetivas do app: `deckcraft-model` e `deckcraft-pptx`, ambos no commit `abfafff02fcd41fd8309e722e228db94cfff71ff`; o `Cargo.lock` resolve DeckCraft `0.20.0` e componentes `craft-libs` fixados separadamente.
- A documentação de arquitetura classifica o DeckCraft como base alpha permissiva MIT/Apache-2.0, mas os relatórios de arquitetura/licenças apontam divergências de commits e ausência da árvore `third_party/`; isso bloqueia uma conclusão de distribuição até a reconciliação documental.

## 3. Implementação existente

### 3.1 Modelo e exportação

`apps/sioffice/src/apresentacao.rs` define:

- `Apresentacao { slides: Vec<(String, String)>, atual, caminho, aviso }`;
- `gerar`, que cria uma apresentação widescreen vazia, obtém o layout `TitleAndContent`, cria um slide por par título/corpo e grava texto em duas formas usando `TextBody::from_text`;
- `abrir`, que importa o PPTX, percorre as formas, coleta todo texto não vazio, usa o primeiro texto como título e concatena os demais com `\n` como corpo;
- UI para abrir o caminho informado, salvar como novo arquivo, selecionar slides, criar slide, editar título e editar corpo.

Limitações concretas:

1. O modelo local não guarda IDs, posição, geometria, ordem semântica, estilo, layout, tema, notas, imagens, formas, tabelas, transições ou propriedades desconhecidas.
2. A leitura perde a distinção entre título, corpo e outros textos; qualquer forma textual é achatada no par título/corpo.
3. A gravação sempre reconstrói uma apresentação nova a partir de `blank_presentation`; portanto, mesmo quando um PPTX existente é aberto, salvar não é uma edição preservável do arquivo original.
4. O texto do corpo é tratado como uma string com quebras de linha; não há parágrafos/runs com formatação.
5. Não há exclusão, duplicação ou reordenação de slides; só seleção e criação de novos slides.
6. O salvamento usa `arquivo::criar`, que recusa sobrescrever um caminho existente. Não há salvar, salvar como com confirmação, backup, autosave ou recuperação.
7. O caminho inicial contém exemplo Windows (`C:\pasta\nome.pptx`) mesmo em ambiente Linux.
8. Mensagens e rótulos são literais no código, em conflito com a exigência de `si-i18n`.
9. A UI não informa de modo explícito que os formatos adicionais são não suportados ou que a preservação é parcial.

### 3.2 Tela e ribbon

`apps/sioffice/src/main.rs` fornece a faixa comum para `Modulo::Apresentacao` com as abas `Arquivo`, `Início`, `Inserir`, `Design`, `Transições` e `Exibir`, e comandos visuais `Colar`, `Novo Slide`, `Layout` e `Organizar`. Esses rótulos são botões sem ação: o código apenas os desenha, e os botões ficam desabilitados pela chamada de `add_enabled(ligado, ...)` quando pertencem à linha de comandos.

A tela de apresentação não possui:

- canvas de slide;
- painel de miniaturas;
- seleção visual de objetos;
- edição por arraste, redimensionamento ou posicionamento;
- controles de fonte, tamanho, cor, alinhamento, listas ou estilos;
- inserção de imagem/forma/texto por comandos comuns;
- indicação de estado, foco, seleção ou recurso não suportado;
- acessibilidade verificável de nome, papel e estado de cada controle.

O tema usa a cor oficial `#C2410C` via `Modulo::Apresentacao::destaque()`, mas a aplicação ainda injeta textos e dimensões diretamente nos widgets. O uso do tema por si só não fecha a comparação lado a lado da Fase 2.

## 4. Lacunas da Fase 2 — telas iguais aos protótipos

O portão da Fase 2 exige comparação lado a lado, na mesma resolução, sem diferença não listada. Para SiApresentação, as lacunas são:

1. Implementar a tela conforme o protótipo aprovado, incluindo medidas, hierarquia da ribbon, canvas, miniaturas, estados e espaçamentos; não há evidência de captura comparativa no checkout.
2. Centralizar tokens semânticos e estados (normal, hover, pressionado, desabilitado, foco, seleção, separadores e dimensões) em `si-theme`.
3. Criar componentes de ribbon, barra de título, painel de miniaturas e canvas em `si-ui`, com IDs de comando estáveis e navegação de teclado.
4. Mover todos os rótulos e mensagens para `si-i18n`, com português do Brasil como idioma-fonte.
5. Fazer os botões da ribbon despacharem comandos reais ou exibirem “não suportado” de forma explícita, sem chamar o motor diretamente da UI.
6. Garantir acessibilidade: foco visível, ordem de tabulação, nome/papel/estado e nenhuma armadilha de foco; validar contraste dos estados reais, não apenas `Tema::para`.
7. Registrar capturas da tela de apresentação na resolução dos protótipos e uma lista de diferenças restante.
8. Não recolorir o conteúdo do slide pelo tema da aplicação; o tema deve afetar a moldura da interface, não os objetos do documento.

**Arquivos exatos prioritários para a Fase 2:**

- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`: tokens e estados da tela.
- `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`: componentes de ribbon/canvas/miniaturas, comandos, foco e acessibilidade.
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`: catálogo de rótulos e mensagens.
- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`: composição da tela e despacho de comandos.
- `/home/ubuntu/SiOffice/apps/sioffice/src/apresentacao.rs`: estado visual e integração com o adaptador de slides.
- `/home/ubuntu/SiOffice/docs/MARCA.md`: referência visual e critérios de identidade.
- Evidências a criar em `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/` ou diretório de evidências aprovado: capturas lado a lado e divergências.

## 5. Lacunas da Fase 3 — edição essencial

O Plano de Fases define edição essencial como formatação, fórmulas, slides e anotações, com lista de recursos por sistema e um teste para cada recurso. Para SiApresentação, a matriz mínima deve distinguir capacidade por extensão e por operação:

| Recurso | Estado atual | Entrega necessária | Aceite mínimo |
|---|---|---|---|
| Abrir PPTX simples | Parcialmente implementado | Adaptador que preserve modelo rico e retorne capacidade/limites | Fixture abre sem pânico; slides, ordem e objetos são contados |
| Editar texto | Apenas título/corpo em modelo reduzido | Comando para editar texto sem descartar objetos e atributos não editados | Alterar um texto, salvar, reabrir e verificar texto + elementos não editados |
| Formatação de texto | Não implementada | Runs/parágrafos e comandos de negrito, itálico, tamanho, alinhamento/lista conforme API comprovada | Fixture formatada mantém propriedades após edição e round-trip |
| Formas | Não implementadas | Modelo e comandos para inserir/editar forma, posição, tamanho e ordem | Forma criada/alterada reaparece na posição/ordem esperada |
| Imagens | Não implementadas | Importação/posição/preservação e inserção somente com API e licença confirmadas | Imagem não editada permanece após salvar; inserção tem fixture licenciada |
| Layouts | Só `TitleAndContent` na geração | Preservar layout importado e oferecer seleção de layouts suportados | Fixture com pelo menos dois layouts mantém tipo e conteúdo |
| Slides | Seleção e “Novo slide” | Excluir, duplicar, reordenar e manter IDs/ordem | Operações alteram contagem/ordem sem corromper objetos |
| Notas | Não implementadas | Só anunciar se DeckCraft oferecer API comprovada; caso contrário, status não suportado | Teste de capacidade e mensagem localizada |
| PPTX | Parcial | Matriz explícita de importação/edição/exportação/preservação | Round-trip no modelo e abertura em Office/LibreOffice quando exigido |
| ODP | Não suportado | Validar API real; não anunciar suporte por extensão | Entrada retorna “não suportado” sem criar arquivo inválido |
| POTX/OTP | Não suportados | Validar tratamento de modelos e licenças; caso contrário, rejeitar claramente | Testes de extensão e mensagem em pt-BR |
| Formatos proibidos | Não há adaptador observado | Rejeitar `.ppt` explicitamente | Nenhum arquivo criado; erro localizado e sem pânico |

### Arquitetura de implementação recomendada

1. Definir uma matriz de capacidades e um contrato de comandos em crate sem `egui`, em alinhamento com ADR-0020 e `AGENTS.md`.
2. Criar adaptador de slides que preserve o modelo DeckCraft importado, mantendo objetos desconhecidos quando possível, em vez de converter para pares de strings.
3. Separar carregamento, edição e serialização da camada UI; `apresentacao.rs` deve consumir o serviço e apenas renderizar estado/despachar comandos.
4. Definir IDs estáveis para `slide.novo`, `slide.excluir`, `slide.duplicar`, `slide.mover`, `texto.editar`, `texto.negrito`, `texto.italico`, `objeto.inserir_forma`, `objeto.inserir_imagem`, `layout.aplicar` e ações de arquivo, ajustando a nomenclatura ao ADR que for aprovado.
5. Só expor na UI recursos com API comprovada no commit fixado do DeckCraft. O que for parcial/não suportado deve aparecer explicitamente em português na interface e nos pontos de entrada não gráficos quando existirem.
6. Manter as extensões adicionais fora da promessa até validação efetiva; não confundir geração de bytes ZIP com compatibilidade ODP/Office.

**Arquivos exatos prioritários para a Fase 3:**

- `/home/ubuntu/SiOffice/apps/sioffice/src/apresentacao.rs`: substituir o modelo `(String, String)` por adaptador/modelo rico, separar serviço da UI e adicionar comandos.
- `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml`: trocar dependências diretas por crate de adaptador quando o contrato existir; manter commits fixados e licença auditável.
- `/home/ubuntu/SiOffice/Cargo.toml`: registrar novos crates no workspace respeitando camadas.
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`: mensagens de capacidade, erro e formato.
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`: validador de extensões, erro tipado e fluxo explícito de abrir/salvar/salvar como; a regra atual `create_new` não atende edição do arquivo existente.
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md` e `/home/ubuntu/SiOffice/docs/DECISOES.md`: registrar contrato de preservação, matriz de capacidades e limites do DeckCraft.
- `/home/ubuntu/SiOffice/docs/THIRD_PARTY.md`, `/home/ubuntu/SiOffice/docs/LICENCAS.md`, `/home/ubuntu/SiOffice/NOTICE` e árvore `/home/ubuntu/SiOffice/third_party/`: reconciliar origem, commit e avisos antes de fixtures, cópia ou distribuição.
- `/home/ubuntu/SiOffice/scripts/auditar.sh`: ampliar apenas para verificações reproduzíveis de matriz, formatos proibidos e fixtures; não substituir testes visuais ou Office/LibreOffice.

## 6. Dependências e pré-condições

1. O Juiz precisa manter formalmente a Fase 1 antes da abertura da Fase 2; o relatório de arquitetura alerta que a evidência de ida e volta em Office e LibreOffice ainda não está demonstrada.
2. O Agente 2 precisa reconciliar commits/licenças de DeckCraft e `craft-libs`, incluindo LICENSE/NOTICE e ativos transitivos, antes de incorporar código ou fixtures.
3. A capacidade real de formas, imagens, layouts, notas e preservação deve ser verificada no commit `abfafff02fcd41fd8309e722e228db94cfff71ff`; não assumir capacidade pela existência de tipos no nome do crate.
4. Protótipos HTML aprovados e resolução-alvo precisam estar disponíveis para o Agente 8; esta inspeção não encontrou evidência de comparação visual específica.
5. O contrato de comandos deve preceder a ligação de ribbon, atalhos e automação.
6. Fixtures de PPTX/ODP/modelos devem ter origem e licença registradas; não usar arquivos de terceiros sem auditoria.
7. A toolchain oficial é Rust 1.95; os testes devem registrar a versão realmente usada.
8. A solução deve conservar a separação: motor/serviço sem `egui`, `si-theme` sem dependências e app como composição.

## 7. Riscos técnicos e mitigação

- **Perda silenciosa de conteúdo:** o achatamento para título/corpo remove propriedades e objetos. Mitigar com modelo rico, preservação de elementos não editados e fixtures de round-trip.
- **API alpha e commits fixados:** DeckCraft pode não oferecer todas as capacidades desejadas. Mitigar com adaptador próprio, matriz explícita e mensagens de não suporte.
- **Falsa aprovação pelo teste atual:** `bytes.starts_with(b"PK")` e igualdade de duas strings não comprovam integridade semântica nem abertura em Office. Mitigar com corpus real, inspeção de modelo e testes externos.
- **Sobrescrita/salvamento:** `create_new` impede salvar edição no caminho existente. Mitigar definindo transação, backup, confirmação e salvar como antes de publicar edição.
- **Mistura de UI e motor:** `apresentacao.rs` cria widgets, lê arquivos e serializa documentos. Mitigar extraindo serviço/adaptador sem `egui`.
- **Formatos declarados sem suporte:** ODP/POTX/OTP estão na documentação, não no código. Mitigar matriz de capacidade e rejeição explícita.
- **Licenças/ativos não reconciliados:** ausência de `third_party/` e divergência de commits. Mitigar inventário reproduzível e NOTICE completo antes da distribuição.
- **Acessibilidade incompleta:** botões sem comando/estado e foco não testado. Mitigar componentes comuns, IDs e testes de teclado/contraste.

## 8. Critérios de aceite

### Fase 2 — SiApresentação

- Captura da tela na resolução do protótipo e comparação lado a lado, com cada divergência listada por arquivo/componente.
- Cores, tipografia, espaçamentos, estados e ícones vêm dos tokens/ativos aprovados; terracota `#C2410C` é usada como destaque do módulo.
- Ribbon, menu, atalhos e automação usam IDs de comandos comuns; controles não funcionais exibem estado não suportado.
- Todos os textos passam por `si-i18n` em pt-BR.
- Navegação completa por teclado, foco visível e nome/papel/estado acessíveis.
- Canvas, painel de miniaturas e seleção exibem o estado do documento sem recolorir o conteúdo do slide.
- `cargo fmt --all --check`, clippy, testes e `scripts/auditar.sh` continuam verdes.

### Fase 3 — SiApresentação

- Existe matriz por extensão (`.pptx`, `.odp`, `.potx`, `.otp`, e rejeição de `.ppt`) e por operação (abrir, editar, salvar, preservar, limitação).
- Cada recurso marcado suportado tem fixture licenciada e teste de abrir → editar → salvar → reabrir.
- Um PPTX com múltiplos slides, layouts, formas, imagens e textos preserva contagem, ordem e atributos de elementos não editados.
- Edição de texto e recursos de formatação anunciados funcionam no modelo e no arquivo reaberto.
- Formatos não suportados retornam mensagem explícita em português e não fingem sucesso.
- ZIP truncado, XML malformado, arquivo vazio, extensão incorreta, caminho sem permissão e recurso não suportado retornam erro sem pânico.
- O arquivo salvo abre no Microsoft Office e LibreOffice quando o gate exigir, com evidência registrada.
- Licenças, commits e notices da base DeckCraft e dependências estão alinhados ao artefato.

## 9. Testes planejados

1. Testes unitários do adaptador para importar/exportar apresentação simples, preservando contagem e ordem de slides.
2. Fixture PPTX com dois ou mais layouts; verificar tipo de layout, título, corpo e objetos após round-trip.
3. Fixture PPTX com formas, imagens e múltiplas caixas de texto; editar apenas um texto e verificar que os demais objetos e atributos não mudaram.
4. Testes de comandos de slide: criar, excluir, duplicar e reordenar; conferir invariantes de IDs/ordem e estado habilitado/desabilitado.
5. Testes de formatação de texto anunciada (negrito, itálico, tamanho/alinhamento/lista quando suportados), comparando propriedades no modelo reaberto.
6. Testes de entradas hostis: ZIP truncado, ZIP sem XML esperado, XML malformado, PPTX vazio, extensão incompatível, `.ppt` proibido e caminho sem permissão; nenhum deve causar pânico.
7. Testes de capacidade para `.odp`, `.potx` e `.otp`: enquanto não houver adaptadores comprovados, confirmar retorno `não suportado` localizado e ausência de arquivo enganoso.
8. Testes de mensagens e tradução para arquivo inválido, recurso parcial, formato não suportado, arquivo existente e falha de permissão.
9. Testes de acessibilidade da tela: tabulação, foco visível, nome/papel/estado e contraste de texto normal, controles, foco e desabilitado.
10. Testes visuais com capturas na resolução dos protótipos para shell, ribbon, canvas e miniaturas; registrar diferenças.
11. Teste externo de abertura e salvamento no Microsoft Office e LibreOffice para fixtures PPTX do portão, com versão e resultado registrados.
12. Gate completo em Rust 1.95: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `./scripts/auditar.sh`.
13. Auditoria de dependências/licenças: `cargo metadata`, commits efetivos, LICENSE/NOTICE de DeckCraft/craft-libs e ausência de assets sem origem.

## 10. Arquivos revisados nesta rodada

- `/home/ubuntu/SiOffice/docs/PLANO_DE_FASES.md`
- `/home/ubuntu/SiOffice/docs/agentes/MANUAL.md`
- `/home/ubuntu/SiOffice/AGENTS.md`
- `/home/ubuntu/SiOffice/apps/sioffice/src/apresentacao.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml`
- `/home/ubuntu/SiOffice/Cargo.toml`
- `/home/ubuntu/SiOffice/Cargo.lock`
- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md`
- `/home/ubuntu/SiOffice/docs/DECISOES.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/01-arquitetura.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/02-licencas.md`
- `/home/ubuntu/SiOffice/scripts/auditar.sh`
- `/home/ubuntu/SiOffice/docs/MARCA.md` (referenciado como fonte de protótipos/identidade; confirmar leitura na próxima rodada se necessário)
- Histórico Git dos commits `5910141` e `601541b`.

## 11. Evidências executadas

- `./scripts/auditar.sh`: passou; saída registrada nesta rodada como `OK formatação`, `OK clippy`, `OK testes`, `OK uma só versão do egui`, `Falhas: 0`.
- `git status --short`: somente `?? docs/agentes/fase-2-3/` antes da criação deste relatório; nenhum arquivo de código compartilhado alterado.
- `git log --oneline --decorate -12 --all -- apps/sioffice/src/apresentacao.rs apps/sioffice/Cargo.toml docs/agentes/fase-2-3`: confirmou `5910141` como implementação de abertura PPTX e `601541b` como HEAD.
- O teste existente em `apresentacao.rs` foi inspecionado, mas não é suficiente para aprovar Fase 3: valida somente bytes ZIP e igualdade título/corpo de uma apresentação gerada pelo próprio código.

## 12. Conclusão e ordem recomendada

1. Não declarar Fase 2 ou Fase 3 concluída para SiApresentação.
2. Fechar a evidência da Fase 1 e a matriz de licenças/commits antes de incorporar bases ou distribuir artefatos.
3. Aprovar ADR de capacidades, preservação e IDs de comandos.
4. Extrair adaptador/modelo rico de slides sem `egui` e substituir o achatamento `(String, String)`.
5. Implementar primeiro round-trip seguro de PPTX com texto/layout/objetos preservados; depois adicionar recursos de formatação, formas e imagens conforme API comprovada.
6. Implementar a tela da Fase 2 sobre componentes comuns e comparar visualmente com o protótipo.
7. Adicionar fixtures, testes hostis, integração Office/LibreOffice e matriz explícita para ODP/POTX/OTP.
8. Encaminhar as evidências ao Carrasco e aguardar sentença do Juiz; o gate local verde sozinho não autoriza avançar.
