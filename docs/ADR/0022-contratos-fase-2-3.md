# ADR-0022: Contratos das Fases 2 e 3

**Status:** aceito para implementação (30/12/2026)

Esta aceitação aprova os contratos como fronteira de implementação para as Fases 2 e 3. Não promove capacidades, não fecha o P0 da Fase 1 e não substitui laudo do Carrasco ou veredito formal do Juiz.

## Contexto

As Fases 2 e 3 precisam compartilhar uma fronteira estável entre shell/UI, serviços de arquivo e motores/adaptadores. O checkout atual ainda tem fatias parciais: SiTexto achata DOCX em texto corrido, SiPlanilhas limita a grade e a primeira aba, SiApresentação reduz slides a título/corpo e SiPDF renderiza/navega sem modelo editável. Portanto, bytes válidos ou a existência de uma extensão não são prova de suporte, preservação ou interoperabilidade.

Este ADR prepara os contratos sem inventar API dos motores Craft. Ele não cria crates, traits ou funções Rust; os nomes abaixo são IDs e categorias de protocolo que implementações futuras deverão materializar respeitando Rust 1.95, as camadas de `AGENTS.md`, funcionamento offline/local e mensagens em pt-BR.

A Fase 2 trata da tela e do despacho comum. A Fase 3 trata de edição, preservação e testes por capacidade. A Fase 2 não pode ativar controles que a Fase 3 ainda não comprovou.

## Decisão

### 1. Princípios comuns

1. Toda ação do usuário é um comando com ID estável. Ribbon, menu, atalho e automação despacham o mesmo ID; nenhum widget chama diretamente um motor.
2. O contrato é local e determinístico. A abertura, edição, cálculo, renderização e salvamento não dependem de nuvem, conta ou serviço remoto.
3. Cada capacidade é declarada por sistema, extensão e operação como `suportado`, `parcial` ou `não suportado`, com limitações observáveis. A classificação deve refletir o commit efetivamente compilado e os testes executados, não o nome do crate, a extensão ou uma saída produzida pelo próprio motor.
4. Uma operação parcial não pode ocultar perda: a UI, a saída de CLI/MCP quando existir e a automação devem informar a limitação antes ou junto do resultado. Operação não suportada não cria saída que pareça sucesso.
5. Os formatos `.doc`, `.xls` e `.ppt` são rejeitados conforme ADR-0021. A rejeição deve ocorrer antes de chamar o adaptador e sem arquivo de saída.
6. Textos de usuário pertencem ao `si-i18n`, com pt-BR como idioma-fonte. O contrato interno pode usar códigos estáveis; não se deve acoplar motor a texto de UI.

### 2. IDs estáveis de comandos

Os IDs são strings ASCII, minúsculas, com pontos como separadores e sem nomes de produtos ou versões. O ID não muda quando a ação é movida entre botão, menu, atalho, CLI ou automação. Um alias temporário, se inevitável durante migração, deve ser documentado e nunca substituir o ID canônico sem decisão posterior.

#### Núcleo de arquivo

| ID | Semântica | Condição mínima |
|---|---|---|
| `arquivo.novo` | criar documento do sistema escolhido | não sobrescreve destino existente |
| `arquivo.abrir` | abrir arquivo local | valida extensão, bytes e capacidade declarada |
| `arquivo.salvar` | salvar o documento aberto | só fica ativo quando a política de preservação e destino estiverem comprovadas |
| `arquivo.salvar_como` | escrever cópia em novo destino | aplica escrita segura e política de destino existente |
| `arquivo.fechar` | fechar o documento atual | trata alterações não salvas explicitamente |

#### SiTexto

`texto.editar`, `texto.selecionar`, `texto.negrito`, `texto.italico`, `texto.desfazer`, `texto.refazer` e `texto.localizar`.

Esses IDs não significam que a capacidade já existe. `texto.negrito` e `texto.italico` só podem ser habilitados depois de seleção, modelo de runs e round-trip comprovados.

#### SiPlanilhas

`planilha.editar_celula`, `planilha.confirmar_formula`, `planilha.cancelar_edicao`, `planilha.selecionar_aba`, `planilha.nova_aba`, `planilha.inserir_linha`, `planilha.inserir_coluna`, `planilha.formatar_celula` e `planilha.auto_soma`.

A localização de fórmulas não é autorizada por substituição textual sem testes que protejam strings, separadores, referências e erros. O ID não anuncia suporte a uma função específica.

#### SiApresentação

`apresentacao.novo_slide`, `apresentacao.excluir_slide`, `apresentacao.duplicar_slide`, `apresentacao.mover_slide`, `apresentacao.editar_texto`, `apresentacao.negrito`, `apresentacao.italico`, `apresentacao.aplicar_layout`, `apresentacao.inserir_forma` e `apresentacao.inserir_imagem`.

O ID não autoriza formas, imagens, layouts ou notas sem API, licença, fixture e round-trip comprovados.

#### SiPDF

`pdf.abrir`, `pdf.proxima_pagina`, `pdf.pagina_anterior`, `pdf.ir_para_pagina`, `pdf.selecionar_pagina`, `pdf.adicionar_nota`, `pdf.adicionar_marca_texto` e `pdf.salvar_como`.

`pdf.adicionar_nota` e `pdf.adicionar_marca_texto` permanecem desabilitados até haver contrato de coordenadas, escrita e reabertura. `pdf.abrir` e navegação não implicam edição de texto, assinatura ou formulários.

O catálogo acima é um vocabulário canônico, não uma promessa de que todos os IDs serão implementados na Fase 2 ou 3. Comandos novos exigem documentação do ID e da capacidade correspondente antes de chegar à UI.

### 3. Matriz de capacidades inicial

A matriz é normativa para o estado de planejamento. `Parcial` significa que somente a fatia indicada é comprovada; `Não suportado` significa que deve ser rejeitado ou permanecer desabilitado. A coluna “evidência exigida” é parte do contrato de aceite.

| Sistema / extensão | Abrir | Editar | Salvar/exportar | Preservar | Limitação atual e evidência exigida |
|---|---|---|---|---|---|
| SiTexto `.docx` | Parcial | Parcial, texto simples | Parcial, novo DOCX simples | Não suportado para estrutura rica | `plain_text` perde runs, estilos, tabelas e demais estruturas. Exigir fixture rica e abrir → editar → salvar → reabrir antes de promover. |
| SiTexto `.odt` | Não suportado | Não suportado | Não suportado | Não suportado | Confirmar API/licença do commit efetivo; não habilitar por extensão. |
| SiTexto `.dotx`, `.ott` | Não suportado | Não suportado | Não suportado | Não suportado | Modelos exigem semântica e round-trip próprios; não tratar como DOCX comum. |
| SiPlanilhas `.xlsx` | Parcial | Parcial, grade/fórmulas básicas | Parcial, workbook mínimo | Parcial, apenas fatia simples | Primeira aba, grade 8×20 e reconstrução perdem dados/estilos. Exigir dimensões reais, abas, fórmulas e round-trip. |
| SiPlanilhas `.ods` | Não suportado | Não suportado | Não suportado | Não suportado | Não inferir suporte do formato aberto ou do nome do motor. |
| SiPlanilhas `.csv` | Não suportado | Não suportado | Não suportado | Não suportado | Definir separador, codificação e semântica antes de anunciar; CSV não preserva estilos/fórmulas de workbook. |
| SiPlanilhas `.xltx`, `.ots` | Não suportado | Não suportado | Não suportado | Não suportado | Modelos só após validar API, licença e preservação. |
| SiApresentação `.pptx` | Parcial | Parcial, título/corpo simples | Parcial | Não suportado para objetos ricos | Importação achata formas e exportação reconstrói apresentação. Exigir múltiplos slides/layouts e preservação de objetos não editados. |
| SiApresentação `.odp` | Não suportado | Não suportado | Não suportado | Não suportado | Não anunciar sem adaptador e evidência externa. |
| SiApresentação `.potx`, `.otp` | Não suportado | Não suportado | Não suportado | Não suportado | Modelos exigem contrato próprio; não gerar PPTX enganoso com extensão de modelo. |
| SiPDF `.pdf` externo | Parcial | Não suportado | Parcial, criação simples separada | Não comprovado | Validação, renderização e navegação são a fatia atual. Exigir fixtures multipágina e, para escrita, round-trip que preserve conteúdo fora do escopo. |
| `.doc`, `.xls`, `.ppt` | Não suportado | Não suportado | Não suportado | Não suportado | Rejeitar conforme ADR-0021, com mensagem localizada e sem saída. |

A matriz deve ser versionada junto com a implementação e detalhada por operação (`abrir`, `renderizar` quando aplicável, `editar`, `salvar`, `exportar`, `preservar` e `limitação`). Uma linha só pode mudar para `suportado` após fixture com origem/licença, teste de round-trip e validação externa exigida pelo portão. O teste do mesmo motor não substitui LibreOffice ou ONLYOFFICE quando o portão exigir validação em aplicativo externo.

### 4. Erros e resultados

Implementações futuras devem expor erros tipados ou equivalentes semanticamente estáveis, sem fazer a UI analisar texto de exceção. Os códigos abaixo são categorias de contrato, não nomes de tipos Rust já existentes:

| Código semântico | Quando usar | Resultado obrigatório |
|---|---|---|
| `arquivo.extensao_incompativel` | extensão não pertence ao sistema/adaptador | não chamar motor; não criar saída |
| `arquivo.formato_nao_suportado` | extensão conhecida, mas capacidade não suportada | status explícito; não criar saída enganosa |
| `arquivo.formato_parcial` | operação possível com perda/limitação declarada | avisar antes ou junto do resultado; registrar o que não foi preservado |
| `arquivo.invalido` | bytes não correspondem ao formato | erro localizado; sem pânico e sem saída parcial |
| `arquivo.corrompido` | ZIP/XML/PDF truncado ou malformado | erro localizado; não continuar como documento vazio |
| `arquivo.vazio` | entrada sem conteúdo quando o formato exigir estrutura | erro ou limitação explícita, conforme adaptador comprovado |
| `arquivo.leitura_falhou` | caminho, permissão ou I/O de leitura | preservar causa técnica para diagnóstico sem expor segredo |
| `arquivo.escrita_falhou` | I/O, permissão ou falha de serialização | original intacto; remover/invalidar saída parcial |
| `arquivo.destino_existente` | destino já existe e não há confirmação/fluxo autorizado | recusar; manter a política `create_new` enquanto o fluxo seguro não estiver pronto |
| `arquivo.somente_leitura` | documento ou destino não permite escrita | não alegar salvamento; oferecer cópia somente se `salvar_como` estiver disponível |
| `arquivo.preservacao_indisponivel` | a operação exigiria perder estrutura fora do contrato | não salvar silenciosamente; permitir somente operação explicitamente limitada |
| `recurso.nao_suportado` | comando existe no vocabulário, mas não na capacidade atual | controle desabilitado ou mensagem explícita em todos os pontos de entrada |
| `recurso.indisponivel` | pré-condição ausente, como seleção ou documento aberto | não alterar o documento; expor estado acessível |
| `formula.invalida` | sintaxe, referência ou função não suportada | não substituir conteúdo silenciosamente; informar localização quando possível |
| `pdf.coordenada_invalida` | geometria fora do espaço PDF ou conversão não comprovada | não persistir anotação inválida |

Mensagens para pessoas são resolvidas por `si-i18n`; os códigos são úteis para testes, CLI/MCP e automação. Nenhum erro deve causar pânico em código de produção, inclusive para entradas hostis.

### 5. Preservação e salvamento

1. Abrir deve manter um modelo que represente, dentro do escopo anunciado, o conteúdo editável e os elementos não editados que o contrato promete preservar. Converter um documento rico em `String`, pares de strings ou workbook mínimo não é preservação.
2. A classificação `parcial` é obrigatória quando o adaptador não consegue preservar determinada estrutura. A perda deve ser conhecida antes do salvamento; não se deve descartar estrutura, formatação, abas, objetos, metadados ou anotações sem aviso.
3. O fluxo padrão inicial é seguro e anti-sobrescrita: criação de destino novo (`create_new`). `arquivo.salvar` em caminho existente só será habilitado após especificar escrita atômica, destino existente, backup/recuperação, permissões, falha sem arquivo parcial e teste de reabertura.
4. `arquivo.salvar_como` deve distinguir cópia de um documento aberto de geração de documento novo. A confirmação de substituição, se adotada, é uma política explícita e não uma consequência de um botão.
5. Falha de gravação mantém o original intacto. Qualquer arquivo parcial deve ser removido ou marcado como inválido antes de retornar erro.
6. PDF é tratado como documento estruturado; renderizar pixels ou gerar PDF textual novo não autoriza editar o PDF aberto. Assinatura, formulários, edição de texto, formas e imagens exigem contratos próprios.
7. O round-trip mínimo é abrir → editar uma operação coberta → salvar/cópia → reabrir → comparar o modelo normalizado. A comparação deve incluir texto/valores, ordem e propriedades declaradas; conteúdo não editado deve permanecer conforme os invariantes anunciados.
8. Compatibilidade com LibreOffice/ONLYOFFICE, quando exigida pelo portão, deve registrar aplicativo, versão, arquivo, operação e reparos. `cargo test` e reabertura no mesmo motor não substituem essa evidência.

### 6. Fronteira UI, serviços e motores

- **UI (`si-theme`, `si-ui`, telas dos apps):** apresenta estado, capacidade, erro localizado e confirmação; recebe teclado/clique; despacha somente IDs; não conhece parser, serializador, caminho interno do motor ou regra de preservação.
- **Shell/apps:** compõem UI, i18n, banco e adaptadores; registram comandos e encaminham contexto local. São a fronteira de composição, conforme ADR-0020.
- **Serviços/contratos sem `egui`:** validam arquivo, mantêm registro de comandos/capacidades, executam operações, retornam resultado/erro e aplicam a política de salvamento. Devem poder ser usados sem UI; CLI/MCP, quando o ponto de entrada existir, usa o mesmo contrato.
- **Adaptadores/motores sem `egui`:** traduzem o contrato para a API efetiva do Craft, preservam o modelo coberto e não inventam capacidades. Dependências upstream permanecem fixadas e auditadas; este ADR não escolhe crate ou altera sua API.
- **`si-theme`:** fornece tokens do chrome da aplicação. Não recolore conteúdo do documento, células, slides ou pixels da página PDF.
- **`si-i18n`:** traduz rótulos e mensagens; serviços retornam códigos/estado, não frases hard-coded de UI.

Uma ação segue o fluxo `entrada (UI/CLI/MCP) → ID estável → despacho comum → serviço/adaptador → resultado ou erro semântico → apresentação localizada`. Não é permitido o fluxo `botão → motor`.

### 7. Aplicativos externos de referência (Opção B)

1. A referência externa para os contratos das Fases 2 e 3 é composta por **LibreOffice** e **ONLYOFFICE**, usados como aplicativos de validação de abertura, edição, salvamento, exportação e reparos quando o portão da capacidade exigir evidência externa. Se o ONLYOFFICE permanecer indisponível após tentativa registrada, **GenOffice** pode cumprir a segunda referência como fallback, sempre identificado pelo próprio nome e versão. A execução deve registrar aplicativo, versão, arquivo, operação, resultado e eventuais reparos.
2. **Microsoft Office fica fora do escopo desta decisão**, por indisponibilidade no ambiente de validação. Nenhuma capacidade pode ser declarada como validada por Microsoft Office, nem a ausência dessa validação pode ser ocultada.
3. **GenOffice** pode ser usado como fallback efetivo da segunda referência externa se o ONLYOFFICE permanecer indisponível. Seu uso não autoriza chamá-lo de ONLYOFFICE, copiar código AGPL, introduzir dependência não auditada ou substituir a auditoria de licença, a fixture, o round-trip e as demais evidências exigidas pelo contrato.
4. A disponibilidade de um aplicativo externo não altera a matriz de capacidades, não transforma uma fatia `parcial` em `suportado` e não habilita controles. Cada operação continua condicionada à preservação comprovada, às limitações comunicadas e aos testes efetivamente executados.

## Consequências

- A Fase 2 pode construir controles e acessibilidade sem acoplar a UI a uma capacidade inexistente, mas terá de exibir estados desabilitados/parciais honestos.
- A Fase 3 ganha uma matriz e um critério de promoção verificável, reduzindo o risco de declarar suporte por extensão ou por bytes válidos.
- A política conservadora mantém `create_new` até que salvar/salvar como e preservação sejam testados; isso deixa algumas ações temporariamente indisponíveis.
- Os IDs são comprometidos antes da escolha de novos crates, mas seus efeitos continuam condicionados à API real, licença, fixture e round-trip do motor.
- Erros e capacidades podem ser testados fora da UI, preservando as camadas de ADR-0020 e o requisito offline/local.

## Não decidido neste ADR

Este ADR não escolhe nomes de crates, não adiciona dependências, não define a representação interna de DOCX/XLSX/PPTX/PDF, não aprova ODF/modelos/anotações, não define autosave, não confirma API upstream e não fecha a Fase 1, 2 ou 3. A Opção B também não é aprovação de recurso ou de dependência: exige evidência dos commits efetivos, auditoria de licença e testes próprios; GenOffice é aceito apenas como aplicativo externo de fallback, condicionado à indisponibilidade persistente do ONLYOFFICE e sempre com sua própria identidade e limitações.

## Aceite e testes futuros

Antes de implementar cada contrato, devem existir testes de comando sem UI, extensão incompatível, destino existente, erro sem pânico e entrada hostil. Para cada capacidade promovida a `suportado`, deve existir fixture com origem/licença, round-trip e, quando aplicável, abertura no LibreOffice e no ONLYOFFICE; se o ONLYOFFICE estiver indisponível, GenOffice poderá cumprir a segunda referência como fallback documentado, sem copiar código AGPL ou adicionar dependência não auditada. A execução real deve ser registrada; este ADR não declara nenhum desses testes como executado.

## Referências

- `AGENTS.md`
- `docs/PLANO_DE_FASES.md`
- `docs/agentes/MANUAL.md`
- `docs/agentes/fase-2-3/00-sintese.md`
- `docs/agentes/fase-2-3/01-arquitetura.md`
- `docs/agentes/fase-2-3/03-1-planilhas.md`
- `docs/agentes/fase-2-3/03-2-texto.md`
- `docs/agentes/fase-2-3/03-3-apresentacao.md`
- `docs/agentes/fase-2-3/03-4-pdf.md`
- `docs/ADR/0020-front-end-e-back-end.md`
- `docs/ADR/0021-sem-formatos-binarios-antigos.md`
