# SiPlanilhas — matriz de capacidades e corpus mínimo

**Escopo:** preparação técnica das Fases 2 e 3 no checkout `fase-1`.

**Estado desta matriz:** planejamento normativo baseado no código e nas evidências disponíveis em 28/12/2026. Ela não encerra a Fase 1, não substitui a validação no Microsoft Office/LibreOffice e não declara testes futuros como executados.

## 1. Convenções

Cada célula usa exatamente um destes estados:

- **suportado:** a operação está demonstrada para a fatia descrita, com teste correspondente; não implica suporte às estruturas que ficaram fora da fatia;
- **parcial:** uma fatia funciona, mas há perda, limite, reconstrução ou interoperabilidade ainda não comprovada. A limitação deve ser informada antes ou junto do resultado;
- **não suportado:** a operação deve permanecer desabilitada ou ser rejeitada com mensagem localizada em pt-BR, sem produzir arquivo que pareça válido.

A matriz é por extensão **e por operação**. Aceitar bytes, reconhecer o sufixo ou reabrir o próprio arquivo no mesmo motor não é suficiente para promover uma capacidade. A operação deve respeitar Rust 1.95, as camadas do projeto, execução offline/local e o despacho por comandos estáveis.

Operações usadas nesta matriz:

- **abrir:** validar extensão, ler localmente e construir o modelo anunciado;
- **editar valores:** alterar texto, número ou booleano em célula;
- **fórmulas:** editar/calcular a sintaxe localizada coberta;
- **formatação:** editar e preservar propriedades de apresentação da célula;
- **abas/dimensões:** preservar e manipular abas e células além do viewport;
- **salvar/exportar:** escrever o formato sem sobrescrita implícita e com erro seguro;
- **preservar:** manter dados e propriedades não editadas que o contrato anunciar;
- **comandos sem UI:** executar a mesma capacidade fora de `egui`, por serviço e, quando existir, CLI/MCP.

## 2. Matriz por extensão

### 2.1 Extensões do SiPlanilhas

| Extensão | Abrir | Editar valores | Fórmulas | Formatação | Abas/dimensões | Salvar/exportar | Preservar | Situação e limite observável |
|---|---|---|---|---|---|---|---|---|
| `.xlsx` | **parcial** | **suportado** somente na grade local de 8×20 | **suportado** somente para o subconjunto testado (`SOMA`, `MÉDIA`, `MÁXIMO`, `MÍNIMO`, `SE` e referências simples) | **não suportado** | **parcial**: lê apenas a primeira aba e limita a grade a 8×20 | **parcial**: gera workbook mínimo e usa criação de destino novo | **parcial**: valores/fórmulas simples têm teste local; estilos, abas e células fora do limite são perdidos | `planilha.rs` usa `read_xlsx`/`write_xlsx`, reconstrói o workbook e descarta estruturas não modeladas. Não há evidência externa Office/LibreOffice. |
| `.ods` | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | API, licença, semântica e round-trip não foram comprovados no commit efetivo do motor. |
| `.csv` | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | CSV não pertence à lista oficial de extensões de planilhas do Manual e não tem contrato para separador, codificação, fórmulas ou ausência de estilos. Não habilitar por extensão. |
| `.xltx` | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | Modelo OOXML exige semântica de modelo, licença e preservação próprias; não gerar um `.xlsx` com sufixo de modelo. |
| `.ots` | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | **não suportado** | Modelo ODF não tem adaptador ou evidência. Não inferir suporte a partir do nome do motor ou da extensão aberta. |

**Regra de interface:** os estados parcial e não suportado devem ser visíveis no controle e nas mensagens de UI, serviço e CLI/MCP quando o ponto de entrada existir. Os comandos previstos no ADR-0022 (`planilha.editar_celula`, `planilha.confirmar_formula`, `planilha.cancelar_edicao`, `planilha.selecionar_aba`, `planilha.nova_aba`, `planilha.inserir_linha`, `planilha.inserir_coluna`, `planilha.formatar_celula` e `planilha.auto_soma`) não habilitam capacidade por sua mera existência.

### 2.2 Operações de arquivo e segurança

| Operação transversal | Estado atual | Condição para promoção |
|---|---|---|
| Abrir arquivo local `.xlsx` | **parcial** | Modelo preservável, dimensões reais, abas e erros tipados; fixture válida e entradas hostis sem pânico. |
| Salvar em destino novo | **parcial** | Continuar usando escrita segura e testar falha de serialização/I/O sem saída parcial. |
| `arquivo.salvar` em destino existente | **não suportado** | Definir escrita atômica, backup/recuperação, permissões e política explícita de confirmação. A política atual é `create_new`. |
| `arquivo.salvar_como` | **não suportado** | Contrato que diferencie cópia de documento aberto e novo documento, com teste de destino existente. |
| Autosave/recuperação | **não suportado** | Contrato de recuperação e teste de interrupção/falha; não anunciar antes disso. |
| Compatibilidade com Microsoft Office | **não suportado como evidência** | Registrar versão, fixture, operação, resultado e eventual reparo em abertura e salvamento externos. |
| Compatibilidade com LibreOffice | **não suportado como evidência** | Registrar versão, fixture, operação, resultado e eventual reparo em abertura e salvamento externos. |

## 3. Limites técnicos que a Fase 3 deve remover ou assumir

1. O modelo atual armazena células como `String`, fixa 8 colunas × 20 linhas, lê somente `sheets.first()` e conta células fora da grade em um aviso. Isso torna a abertura, as abas, as dimensões e a preservação apenas parciais.
2. O salvamento monta um `Workbook` novo e recalcula antes de escrever. Ele não preserva estilos, abas, metadados ou propriedades desconhecidas. Não promover preservação por causa do round-trip no próprio GridCraft.
3. A localização de fórmulas é substituição textual. Ela mantém trechos entre aspas em alguns casos, mas ainda precisa de tokenizer/parser ou tabela segura e testes para separadores, referências, escapes, nomes semelhantes a funções e erros.
4. O conteúdo da planilha não deve ser recolorido pelo tema. Tokens de `si-theme` pertencem ao chrome e aos estados da UI; o serviço de workbook não pode depender de `egui`.
5. Ribbon, menus, atalhos e automações devem despachar os mesmos IDs. Um botão visual sem serviço deve ficar desabilitado ou informar `recurso.nao_suportado`.
6. Formatos antigos `.xls` devem ser rejeitados conforme ADR-0021, sem chamar o adaptador e sem gerar saída.

## 4. Fixtures mínimas e proveniência

As fixtures devem ser sintéticas sempre que possível, criadas no repositório somente após a convenção de `tests/fixtures/planilhas/` ser aprovada. Cada arquivo precisa de um registro de origem, licença, gerador/versão e hash; não incorporar amostras de terceiros sem auditoria de licença e `NOTICE`.

| ID da fixture | Formato/conteúdo mínimo | Capacidades protegidas |
|---|---|---|
| `xlsx-basica-roundtrip` | `.xlsx` com uma aba, texto com acentos, número inteiro, `1.234,50` na entrada localizada, booleano, fórmula simples e célula vazia | Abrir → editar valor → salvar → reabrir; valores, fórmula e texto literal. |
| `xlsx-multiplas-abas` | `.xlsx` com pelo menos três abas nomeadas, ordem não trivial, célula preenchida em cada aba e uma aba não editada | Contagem, nomes, ordem, seleção e preservação de abas não editadas. |
| `xlsx-fora-viewport` | `.xlsx` com células em linhas/colunas maiores que 20×8, inclusive uma célula distante e uma fórmula que a referencia | Dimensões derivadas do workbook e ausência de truncamento silencioso. |
| `xlsx-formatacao-coberta` | `.xlsx` com formatos de número, moeda, percentual, alinhamento e estilo básico que o contrato decidir preservar | Round-trip de cada propriedade efetivamente anunciada; se a API não cobrir uma propriedade, classificá-la como parcial/não suportada. |
| `xlsx-formulas-localizadas` | Fórmulas com `SOMA`, `MÉDIA`, `MÁXIMO`, `MÍNIMO`, `SE`, referências relativas/absolutas, intervalos, separadores e números brasileiros | Cálculo, preservação do texto da fórmula e tradução segura. |
| `xlsx-formulas-hostis` | Strings entre aspas com vírgula, ponto e vírgula, parênteses e nomes parecidos com funções; fórmula inválida, referência inválida e divisão por zero | Provar que localização não altera literais e retorna erro estável sem pânico. |
| `xlsx-arquivo-hostil` | ZIP truncado, XML malformado, arquivo vazio, workbook sem aba e extensão incompatível | `Result::Err` localizado, sem abortar e sem criar saída parcial. |
| `csv-explicita` | Caso somente se houver decisão futura sobre CSV: separadores distintos, UTF-8, aspas e quebras de linha | Não usar antes de contrato; até lá, a expectativa do teste é rejeição explícita. |
| `ods-xltx-ots-rejeicao` | Entradas com os sufixos adicionais, válidas ou inválidas | Confirmar que não são tratadas como `.xlsx` nem geram arquivo enganoso. |

## 5. Testes mínimos por capacidade

Nenhum teste abaixo deve ser descrito como aprovado antes de sua execução real. Os três testes atualmente registrados em `planilha.rs` permanecem como regressão da fatia simples, mas não cobrem a matriz inteira:

- `formulas_em_portugues_calculam`;
- `xlsx_salvo_guarda_o_resultado`;
- `reabre_o_que_salvou`.

Para a implementação da Fase 3, o conjunto mínimo é:

1. **Contrato e extensão:** testar cada extensão da tabela, extensão incompatível, formatos `.doc`, `.xls` e `.ppt`, e ausência de saída para `não suportado`.
2. **Round-trip XLSX básico:** abrir `xlsx-basica-roundtrip`, editar uma célula, salvar em destino novo, reabrir e comparar valores, fórmulas, texto e tipos cobertos.
3. **Fórmulas:** testar números brasileiros, negativos, vazios, booleanos, acentos, funções cobertas, referências relativas/absolutas, intervalos, separadores, literais entre aspas, função desconhecida, referência inválida e divisão por zero.
4. **Preservação:** comparar contagem/ordem/nome das abas, células fora do viewport e cada propriedade de formatação explicitamente anunciada em `xlsx-formatacao-coberta`; falhar se houver perda silenciosa.
5. **Edição e comandos:** executar editar, confirmar, cancelar e selecionar aba sem UI; verificar que o mesmo ID é usado por ribbon, menu, atalho e automação quando esses pontos existirem.
6. **Salvamento seguro:** testar destino existente, extensão errada, caminho sem permissão, falha de escrita/serialização e limpeza de saída parcial; confirmar que o original permanece intacto.
7. **Entradas hostis:** ZIP truncado, XML malformado, workbook vazio/sem abas e bytes incompatíveis devem retornar erro sem pânico.
8. **Formatos adicionais:** para `.ods`, `.xltx` e `.ots`, testar rejeição localizada até haver adaptador, fixture licenciada, round-trip e validação externa. Para CSV, manter a mesma rejeição até existir contrato próprio.
9. **Interoperabilidade:** para cada capacidade promovida a `suportado`, registrar abertura e salvamento no Microsoft Office e no LibreOffice, com versão, arquivo, operação, reparos e resultado. Teste no mesmo motor não substitui este portão.
10. **Portão local:** após alterações de código relacionadas, executar `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `./scripts/auditar.sh`, registrando o resultado real. Esta alteração é somente documental e não reclassifica os resultados anteriores.

## 6. Critério de promoção e manutenção

Uma operação só pode passar de **parcial** para **suportado** quando houver: (a) contrato de comando/arquivo aprovado; (b) fixture com proveniência e licença; (c) teste abrir → editar → salvar → reabrir comparando o modelo normalizado; (d) tratamento de entradas hostis sem pânico; (e) mensagem em pt-BR para falhas e limitações; e (f) evidência externa de Office/LibreOffice quando o portão exigir.

Se uma capacidade perder preservação, depender de uma API não confirmada ou produzir saída sem poder explicar a perda, deve voltar para **parcial** ou **não suportado**. A matriz deve ser atualizada na mesma mudança que altera a capacidade, sem declarar sucesso por extensão, por bytes válidos ou por aparência da tela.

## 7. Referências e estado da evidência

- `AGENTS.md` — Rust 1.95, camadas, offline/local, mensagens honestas e testes.
- `docs/PLANO_DE_FASES.md` — Fase 2 como telas e Fase 3 como edição essencial.
- `docs/agentes/MANUAL.md` — extensões oficiais e requisitos do SiPlanilhas.
- `docs/agentes/fase-2-3/00-sintese.md` — estado consolidado e portões P0–P3.
- `docs/agentes/fase-2-3/03-1-planilhas.md` — levantamento técnico específico, limitações e testes planejados.
- `docs/ADR/0022-contratos-fase-2-3.md` — estados, IDs, erros, preservação e salvamento.
- `apps/sioffice/src/planilha.rs` — implementação observada nesta rodada.

As evidências citadas nos relatórios anteriores (`cargo test -p sioffice planilha -- --nocapture` e `./scripts/auditar.sh`) são evidências anteriores. A alteração desta matriz não executa nem amplia esses testes; uma futura mudança de código deve registrar nova execução.
