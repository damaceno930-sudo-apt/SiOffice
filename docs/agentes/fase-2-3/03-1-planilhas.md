# Agente 3.1 — SiPlanilhas: edição essencial, fórmulas e abertura/salvamento

**Escopo desta rodada:** levantamento técnico executável das Fases 2 e 3, sem alteração de código compartilhado, sem commit e sem push.

## 1. Status executivo

**Status: PARCIAL / NÃO PRONTO PARA FECHAMENTO DAS FASES 2 OU 3.**

O checkout está na branch `fase-1`, no commit `601541b` (`feat: renderizar páginas PDF no SiPDF`), alinhado a `origin/fase-1`. A base do SiPlanilhas está concentrada em `apps/sioffice/src/planilha.rs` e usa diretamente `gridcraft-core`, `gridcraft-model`, `gridcraft-calc` e `gridcraft-xlsx`, todos fixados no commit `d9eafe113e208b201d84011b4f2a1b250763a7cf` no manifesto do aplicativo.

Há uma fatia funcional demonstrável: edição textual de uma grade egui, fórmulas básicas com sintaxe brasileira, cálculo local e geração/leitura de XLSX. Os três testes unitários do módulo passam. O portão geral `./scripts/auditar.sh` também passa localmente.

Isso não atende ainda à entrega de edição essencial prevista para SiPlanilhas. A grade é artificialmente limitada a 8 colunas por 20 linhas, só a primeira aba é carregada, a UI descarta formatação, o salvamento recria um workbook mínimo, somente `.xlsx` é efetivamente tratado e a tradução de fórmulas é feita por substituições textuais. Não há evidência de ida e volta em Microsoft Office/LibreOffice, nem suporte demonstrado a `.ods`, `.csv`, `.xltx` ou `.ots`.

A Fase 2, de telas iguais aos protótipos, é responsabilidade principal dos Agentes 4 e 8, mas SiPlanilhas ainda contém rótulos fixos, ribbon estática e controles sem comandos funcionais. A Fase 3 depende de contratos comuns de arquivo/comando, i18n e modelo de workbook antes de ampliar a grade.

## 2. Estado real observado

### 2.1 Implementação existente

`apps/sioffice/src/planilha.rs` atualmente:

- define `COLUNAS = 8` e `LINHAS = 20`, mantendo a grade fixa em 160 células;
- armazena cada célula como `String`, sem modelo rico de célula, estilos, comentários, validação, mesclagem, largura/altura ou metadados;
- converte fórmulas pt-BR para o motor por `to_uppercase()`, troca de vírgula por ponto, troca de `;` por `,` e substituição dos nomes `SOMA`, `MÉDIA`, `MÁXIMO`, `MÍNIMO` e `SE`;
- preserva texto entre aspas apenas durante a tradução, mas não possui tokenizer/parser: separadores, nomes de funções, referências e casos de escape precisam de testes hostis;
- lê bytes via `gridcraft_xlsx::read_xlsx`, seleciona `livro.sheets.first()` e ignora demais abas;
- copia para a grade apenas células dentro dos limites 8×20 e contabiliza as demais em uma mensagem de aviso;
- representa fórmula com sua expressão localizada, número com vírgula decimal, texto como texto e booleano como `VERDADEIRO`/`FALSO`;
- monta um `Workbook` novo para salvar, recalcula com `gridcraft_calc::Calc` e grava exclusivamente com `gridcraft_xlsx::write_xlsx`;
- salva com `arquivo::criar`, que aceita somente arquivo inexistente (`create_new`) e não fornece ainda fluxo de salvar/salvar como/sobrescrever/autosave;
- exibe resultado calculado quando a célula não está em foco e a fórmula quando está em foco;
- não tem operações de inserir/remover linhas ou colunas, copiar/colar, preencher, desfazer/refazer, formatação, múltiplas abas, gráfico ou comandos desacoplados da UI.

### 2.2 Testes existentes e evidência executada

Os testes em `planilha.rs` são:

1. `formulas_em_portugues_calculam`: verifica `SOMA`, `SE`, número brasileiro e resultado formatado;
2. `xlsx_salvo_guarda_o_resultado`: verifica que um XLSX gerado contém o valor calculado em uma célula;
3. `reabre_o_que_salvou`: verifica a leitura da própria saída gerada para um caso simples de número, fórmula e texto.

Executado nesta rodada:

```text
cargo test -p sioffice planilha -- --nocapture
running 3 tests
... 3 passed; 0 failed

./scripts/auditar.sh
OK    formatação
OK    clippy
OK    testes
OK    uma só versão do egui
Falhas: 0
```

A advertência do Cargo sobre alguns patches `hayro-*`, `kurbo` e `linesweeper` não usados não falhou o portão, mas deve permanecer registrada para a auditoria de dependências. O cache local de fontes Git não fica em `/home/ubuntu/.cargo`; a variável `CARGO_HOME` aponta para `/usr/local/cargo`. A ausência de checkout navegável não permite inferir suporte a ODS ou estilos; as APIs do fork devem ser confirmadas no commit fixado antes de planejar integração.

### 2.3 Integração com o restante do aplicativo

`apps/sioffice/src/main.rs` compõe os quatro editores no binário único e chama `self.planilha.mostrar(ui)`. A ribbon de planilhas contém abas e rótulos estáticos (`Arquivo`, `Início`, `Inserir`, `Fórmulas`, `Dados`, `Revisão`, `Exibir`) e comandos visuais (`Colar`, `Copiar`, `Mesclar`, `Moeda (R$)`, `AutoSoma`) que ainda não estão conectados a IDs/serviços de comando.

`apps/sioffice/src/arquivo.rs` implementa apenas gravação de arquivo novo com extensão esperada. A função gera mensagens diretamente em português, recusa sobrescrita e depende da camada UI para informar o caminho. Isso é suficiente para a prova inicial, mas não para abrir/salvar/salvar como com erro tipado, caminho validado e preservação segura.

`crates/servicos/si-i18n/src/lib.rs` hoje contém somente formatação de moeda; não existe catálogo de mensagens/rótulos para o módulo. Isso conflita com `AGENTS.md`, que exige que textos de usuário passem por tradução.

## 3. Lacunas prioritárias das Fases 2 e 3

### Fase 2 — tela do SiPlanilhas

1. Comparar a tela real com o protótipo aprovado na mesma resolução; a ribbon atual é somente uma sequência de botões e não há captura comparativa nem lista de divergências.
2. Migrar rótulos, mensagens de estado e nomes acessíveis para `si-i18n`.
3. Substituir valores visuais ad hoc por tokens de `si-theme`; manter conteúdo de célula fora da recoloração do tema.
4. Definir comandos estáveis para abrir, salvar, salvar como, editar célula, confirmar fórmula, trocar aba e formatar célula; ribbon, menus e atalhos devem despachar os mesmos comandos.
5. Garantir teclado, foco, nome/papel/estado dos controles e ausência de armadilha de foco.
6. Remover a falsa aparência de recursos: comandos ainda não implementados devem permanecer desabilitados ou informar explicitamente que não estão disponíveis.

### Fase 3 — edição essencial

Matriz mínima recomendada para SiPlanilhas:

| Recurso | Estado atual | Entrega necessária | Aceite mínimo |
|---|---|---|---|
| Abrir XLSX | Parcial, primeira aba e grade fixa | Adaptador com dimensões reais e status de capacidade | Fixture XLSX abre sem truncar células cobertas; erro sem pânico para arquivo inválido |
| Salvar XLSX | Parcial, recria workbook e não preserva estilos/abas | Modelo de workbook preservável e fluxo de salvar/salvar como | Abrir → editar → salvar → reabrir preserva dados, fórmulas e recursos declarados |
| Edição de valores | Sim, texto em células visíveis | Comandos fora da UI e confirmação consistente | Alteração por comando/CLI/MCP quando disponível e round-trip |
| Fórmulas básicas | Sim, conjunto pequeno e tradução textual | Parser/tokenização ou camada de localização segura; erros explícitos | Fórmulas pt-BR com referências, separadores, strings e números passam sem alteração indevida |
| Formatação essencial | Não | Modelo e comandos para número, moeda, percentual, decimal, alinhamento e estilo básico | Fixture formatada conserva propriedades cobertas após round-trip |
| Múltiplas abas | Não; apenas `first()` | Seleção, criação/remoção/renomeação de aba e preservação de abas não editadas | Fixture com várias abas mantém quantidade, nomes e dados após salvar |
| Grade expansível | Não; 8×20 | Dimensões derivadas do workbook e viewport virtualizado | Células fora de 8×20 são exibidas/preservadas, sem truncamento silencioso |
| ODS | Não comprovado | Validar API/licença do fork; implementar adaptador apenas se suportado | Caso suportado: ida e volta; caso não: mensagem `não suportado` localizada |
| CSV | Não | Definir importação/exportação, separador, encoding e ausência de fórmulas/estilos | Rejeitar ou suportar explicitamente; nunca anunciar por extensão apenas |
| XLTX/OTS | Não | Confirmar semântica de modelo e preservação | Matriz marca `não suportado` até teste real; não criar falso XLSX com extensão de modelo |
| Salvamento seguro | Apenas `create_new` | Salvar, salvar como, arquivo existente, backup e recuperação/autosave | Arquivo existente não é sobrescrito sem fluxo explícito; falhas deixam mensagem clara |

## 4. Arquivos exatos a alterar

### P0 — pré-condições e contratos comuns

- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`: ampliar contrato de abertura/salvamento, validação de extensões, erro tipado, salvar versus salvar como e política de arquivo existente. Evitar colocar regra de workbook aqui.
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`: adicionar catálogo pt-BR de rótulos e mensagens de abertura, salvamento, célula/fórmula inválida, formato parcial/não suportado e arquivo corrompido.
- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`: fornecer tokens para ribbon, grade, seleção, célula em edição, foco, erro e estado desabilitado.
- `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`: criar componentes de ribbon/controle acessível que recebam IDs de comando, sem depender do motor de cálculo.
- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`: ligar i18n, registro/despacho de comandos e estado comum; retirar comandos visuais sem comportamento ou marcá-los como não implementados.
- `/home/ubuntu/SiOffice/Cargo.toml`: incluir crates de núcleo/formato somente após definir contratos e dependências; respeitar camadas sem `egui` nos motores.
- `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml`: manter commits GridCraft fixados; trocar dependência direta por adaptador próprio quando este existir.

### P1 — núcleo específico de SiPlanilhas

- `/home/ubuntu/SiOffice/apps/sioffice/src/planilha.rs`: prioridade principal. Separar modelo/serviço de workbook, tradução de fórmula, adaptador XLSX e UI. Remover limite rígido da grade, preservar múltiplas abas/estilos e tornar capacidades explícitas.
- Novo crate recomendado (nome a decidir em ADR, por exemplo `crates/motores/si-planilhas` ou `crates/formatos/si-planilhas`): modelo sem `egui`, comandos, localização de fórmulas, leitura/escrita e erros tipados. O app deve somente compor esse serviço com a grade.
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md`: atualizar estado efetivo e matriz por extensão/recurso.
- `/home/ubuntu/SiOffice/docs/DECISOES.md` e novo ADR de planilhas: registrar preservação, capacidade de ODS/modelos, semântica de fórmulas pt-BR e comandos.
- `/home/ubuntu/SiOffice/docs/THIRD_PARTY.md`, `/home/ubuntu/SiOffice/docs/LICENCAS.md`, `/home/ubuntu/SiOffice/NOTICE`: alinhar o commit GridCraft efetivo e avisos antes de incorporar código/fixtures/ativos.

### P2 — portões e corpus

- `/home/ubuntu/SiOffice/scripts/auditar.sh`: adicionar verificações apenas quando existirem matriz de capacidades e fixtures reproduzíveis; falhar para formatos anunciados sem adaptador/teste.
- Diretório novo de fixtures, preferencialmente sob `/home/ubuntu/SiOffice/tests/fixtures/planilhas/` ou convenção definida pelo workspace: XLSX com múltiplas abas, estilos, fórmulas, booleanos, células fora do viewport, strings com vírgula/ponto-e-vírgula, números brasileiros e casos de erro. Registrar licença/origem de cada fixture.
- `/home/ubuntu/SiOffice/.github/workflows/ci.yml`: somente em PR separado, se o novo portão exigir etapa específica, conforme `AGENTS.md`.

## 5. Dependências e pré-condições

1. O Juiz deve manter formalmente a Fase 1 antes de fechar a Fase 2; o plano atual diz que a próxima frente ainda é a validação de abertura/salvamento nos quatro sistemas.
2. A evidência de Microsoft Office e LibreOffice exigida para a Fase 1 ainda não está presente. Testes que leem os próprios bytes do GridCraft não substituem essa validação.
3. O Agente 2 precisa reconciliar commits, LICENSE/NOTICE e escolha de licença transitiva antes de copiar ou espelhar GridCraft em `third_party/`.
4. Deve-se confirmar no commit `d9eafe...` a API real para estilos, múltiplas abas, ODS, CSV e modelos. A documentação não pode declarar suporte com base apenas no nome do crate ou na extensão.
5. O contrato de comandos deve existir antes de ligar ribbon, menus e atalhos; nenhuma ação visual deve mexer diretamente no workbook.
6. O modelo precisa distinguir fórmula, valor calculado, texto literal e erro; salvar deve preservar a fórmula, não apenas o resultado.
7. A política de arquivo existente deve ser decidida antes de implementar autosave ou “Salvar”; `arquivo::criar` hoje é deliberadamente somente criação sem sobrescrita.
8. Fixtures reais devem ser licenciadas e testadas em ambiente que contenha Rust 1.95 e, quando aplicável, Microsoft Office/LibreOffice.
9. Entradas corrompidas (ZIP truncado, XML malformado, planilha sem aba, extensão incompatível) devem retornar erro sem pânico, conforme `AGENTS.md`.

## 6. Riscos técnicos e mitigação

- **Perda silenciosa de dados:** a grade 8×20 descarta células fora do limite. Mitigação: dimensões do modelo, viewport virtualizado, contador de truncamento somente como erro/aviso explícito durante a transição e testes de preservação.
- **Perda de formatação e abas:** `ler` achata a primeira aba e `montar` cria workbook novo. Mitigação: editar modelo preservável ou definir claramente recursos não preservados; fixture de round-trip com comparação de propriedades.
- **Tradução textual frágil:** `replace` pode alterar separadores, nomes, decimal ou conteúdo em casos não cobertos. Mitigação: tokenizer/parser, tabela de funções suportadas e testes com aspas, escapes, referências absolutas, intervalos, nomes definidos e erros.
- **Incompatibilidade com Office/LibreOffice:** bytes gerados e reabertos pelo mesmo fork não provam interoperabilidade. Mitigação: corpus externo e evidência de abertura/salvamento nos dois aplicativos.
- **Dependência alpha/API incerta:** GridCraft está fixado, mas pode não oferecer ODS/modelos/estilos completos. Mitigação: adaptador próprio, capacidades explícitas e não prometer o que a API não comprova.
- **Mistura UI/motor:** `planilha.rs` hoje calcula, serializa e desenha. Mitigação: extrair serviço sem `egui` e comandos com IDs estáveis.
- **Sobrescrita/autosave inseguro:** `create_new` falha em arquivo existente e o fluxo não oferece backup. Mitigação: ADR de salvamento, escrita atômica/backup e testes de permissões/arquivo existente.
- **Mensagens fora do i18n e falsa capacidade:** rótulos fixos podem anunciar comandos não funcionais. Mitigação: catálogo pt-BR, estados de capacidade (`suportado`, `parcial`, `não suportado`) e mensagens consistentes em UI/CLI/MCP.
- **Licenças e fixtures:** código, ativos e amostras podem ter origem não registrada. Mitigação: inventário por arquivo, LICENSE/NOTICE e bloqueio de incorporação não auditada.

## 7. Critérios de aceite

### Fase 2 — específico de SiPlanilhas

- Tela do SiPlanilhas comparada lado a lado ao protótipo aprovado, na mesma resolução, com toda divergência registrada.
- Ribbon, menus, atalhos e automações usam IDs de comando estáveis e o mesmo despacho.
- Cores, dimensões, estados e foco vêm de `si-theme`; conteúdo da planilha não é recolorido pelo tema.
- Todos os rótulos/mensagens de usuário passam por `si-i18n`.
- Grade, editor de fórmula e abas funcionam por teclado, com nome/papel/estado acessíveis e sem armadilha de foco.
- Recursos não implementados aparecem desabilitados ou com aviso explícito; nenhum botão visual implica sucesso inexistente.

### Fase 3 — específico de SiPlanilhas

- Existe matriz por extensão (`.xlsx`, `.ods`, `.csv`, `.xltx`, `.ots`) e por recurso, indicando `suportado`, `parcial` ou `não suportado`.
- Cada item marcado suportado possui fixture e teste abrir → editar → salvar → reabrir.
- Pelo menos o escopo essencial aprovado preserva valores, fórmulas, abas e propriedades de formatação cobertas; células fora do viewport não são perdidas.
- Fórmulas localizadas suportadas calculam corretamente, preservam o texto da fórmula e não alteram conteúdo literal entre aspas.
- Arquivos corrompidos, vazios, extensão incompatível, planilha sem aba e caminho sem permissão retornam erro localizado sem pânico.
- XLSX gerado abre em Microsoft Office e LibreOffice para os recursos do portão; qualquer limitação fica documentada com evidência.
- Formatos não suportados não geram arquivo com aparência de sucesso.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `./scripts/auditar.sh` permanecem verdes.

## 8. Testes planejados

1. Manter os três testes atuais como regressão, mas substituir a expectativa de grade fixa quando o modelo expansível estiver pronto.
2. Testar números brasileiros (`1.234,50`), negativos, vazios, booleanos e texto com acentos.
3. Testar fórmulas com `SOMA`, `MÉDIA`, `MÁXIMO`, `MÍNIMO`, `SE`, referências relativas/absolutas, intervalos, separadores e string literal contendo vírgula, ponto e vírgula, parênteses e nomes semelhantes a funções.
4. Testar fórmula inválida, referência inválida, divisão por zero e função não suportada com erro estável, sem pânico.
5. Testar fixture XLSX com múltiplas abas, nomes, células fora de 8×20, estilos, fórmulas, texto e valores calculados; conferir contagem/ordem/atributos após round-trip.
6. Testar edição de célula, confirmação, cancelamento, foco e valor exibido versus fórmula armazenada.
7. Testar criar/abrir/salvar/salvar como, arquivo existente, extensão errada, caminho sem permissão, escrita parcial e recuperação/backup quando implementado.
8. Testar ZIP truncado, XML malformado, XLSX vazio e planilha sem abas; verificar `Result::Err` sem abortar o processo.
9. Testar cada extensão adicional: se suportada, round-trip; se parcial/não suportada, mensagem pt-BR e ausência de arquivo incorreto.
10. Testar comandos fora da UI (CLI/MCP, quando o ponto de entrada estiver disponível), garantindo que a lógica não dependa de `egui`.
11. Teste visual da grade/ribbon na resolução dos protótipos, incluindo seleção, edição, erro, foco, desabilitado e abas.
12. Teste externo de abertura no Microsoft Office e LibreOffice, registrando versões, fixture, operação realizada, resultado e limitações.
13. Rodar o portão completo na toolchain declarada (`rust-toolchain.toml`) após cada lote: `cargo fmt`, `cargo clippy`, `cargo test` e `scripts/auditar.sh`.

## 9. Conclusão e ordem recomendada

A ordem técnica segura é: (1) fechar evidência da Fase 1 e matriz de capacidades; (2) reconciliar licenças/commits do GridCraft; (3) definir ADR de workbook, comandos e salvamento; (4) extrair serviço sem UI para workbook/fórmula; (5) implementar dimensões reais, múltiplas abas e preservação; (6) adicionar a menor fatia de formatação essencial; (7) validar XLSX em Office/LibreOffice; (8) só então avaliar ODS, CSV e modelos conforme APIs e licenças; (9) conectar ribbon/i18n/acessibilidade e capturas da Fase 2; (10) submeter matriz, testes e evidências ao Carrasco e ao Juiz.

Nenhum arquivo de código compartilhado foi alterado nesta rodada. Este relatório é a única entrega escrita solicitada.

## 10. Arquivos revisados nesta rodada

- `/home/ubuntu/SiOffice/docs/PLANO_DE_FASES.md`
- `/home/ubuntu/SiOffice/docs/agentes/MANUAL.md`
- `/home/ubuntu/SiOffice/AGENTS.md`
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/01-arquitetura.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/02-licencas.md`
- `/home/ubuntu/SiOffice/Cargo.toml`
- `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml`
- `/home/ubuntu/SiOffice/apps/sioffice/src/planilha.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`
- commit `52c4d12` (`feat: SiPlanilhas abre .xlsx`)
- saída de `cargo test -p sioffice planilha -- --nocapture`
- saída de `./scripts/auditar.sh`
