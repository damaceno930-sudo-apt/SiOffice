# Checklist reproduzível de QA — Fases 2 e 3

**Agente:** 5 — QA, marca e formatos  
**Branch de referência:** `fase-1`  
**Toolchain:** Rust 1.95, conforme `rust-toolchain.toml`  
**Escopo:** preparação técnica das Fases 2 (telas e identidade) e 3 (edição essencial, preservação e interoperabilidade).

Este checklist registra evidência executada. Um item só pode ser marcado como concluído com comando, versão, arquivo de entrada, resultado e caminho do log ou captura. Relatórios anteriores são contexto, não prova de uma nova rodada.

## 1. Regras de execução

- [ ] Confirmar que o checkout está na branch esperada e registrar `git rev-parse --show-toplevel`, `git branch --show-current` e `git rev-parse HEAD`.
- [ ] Registrar mudanças pré-existentes com `git status --short`; não incluir essas mudanças como resultado desta rodada.
- [ ] Não fazer commit, push, alteração de branch, alteração de configuração global ou escrita fora do escopo aprovado.
- [ ] Executar em modo offline/local. Não exigir nuvem para abrir, editar, calcular, renderizar ou salvar.
- [ ] Registrar `rustc --version --verbose`, `cargo --version` e o conteúdo efetivo de `rust-toolchain.toml`.
- [ ] Registrar sistema operacional, resolução, escala/DPI, fontes carregadas e versões do Microsoft Office e LibreOffice quando usados.
- [ ] Usar fixtures sintéticas ou fixtures com origem, licença e `LICENSE`/`NOTICE` registrados. Não copiar corpus de terceiros sem auditoria.
- [ ] Guardar logs, hashes SHA-256 de entradas e saídas, capturas e observações em diretório de evidências definido pela fase.
- [ ] Descrever o resultado como `suportado`, `parcial`, `não suportado`, `bloqueado` ou `não executado`. Nunca converter ausência de evidência em aprovação.

## 2. Portões prévios e contratos comuns

### P0 — entrada das fases

- [ ] Existe veredito formal do Juiz mantendo a Fase 1.
- [ ] A ida e volta da Fase 1 foi executada e registrada em Microsoft Office e LibreOffice, com versão, fixture, operação, resultado e mensagens de reparo.
- [ ] O laudo separa testes locais, inspeção visual, Office, LibreOffice e auditoria documental.
- [ ] Protótipo HTML ou captura aprovada existe para shell, SiTexto, SiPlanilhas, SiApresentação e SiPDF, com resolução, DPI e estado de dados fixados.
- [ ] ADRs aprovam IDs de comando, capacidades, erros, abrir/salvar/salvar como e política de preservação.
- [ ] A matriz de capacidades distingue, por sistema e extensão, `abrir`, `editar`, `salvar`, `exportar`, `preservar` e limitação.
- [ ] Serviços e adaptadores não dependem de `egui`; `si-theme` não tem dependências; `si-ui` não depende de `si-db`; o app faz a composição.
- [ ] Cada comando de UI também tem caminho sem UI quando o ponto de entrada CLI/MCP existir.
- [ ] A política de arquivo existente, escrita segura, backup e ausência de saída parcial está definida antes de ativar salvar ou autosave.

### Contratos de capacidade e mensagens

- [ ] Toda extensão anunciada tem adaptador, fixture e teste correspondente.
- [ ] Extensão apenas aceita por filtro ou por bytes válidos não é classificada como suportada.
- [ ] Recursos parciais e não suportados aparecem desabilitados ou com mensagem localizada em pt-BR na UI, CLI e automação.
- [ ] Nenhuma ação relata sucesso quando não executou efeito real.
- [ ] A mensagem de perda potencial aparece antes de salvar quando a preservação não é garantida.
- [ ] Formatos antigos `.doc`, `.xls` e `.ppt` são rejeitados, sem saída criada e com erro em pt-BR.
- [ ] ODF e modelos só são classificados após confirmar a API e a licença do commit efetivo do motor.

## 3. Fase 2 — marca, telas e acessibilidade

### Referência visual e comparação

- [ ] Capturar cada tela no mesmo tamanho, DPI, fontes, tema e estado de dados do protótipo: shell, SiTexto, SiPlanilhas, SiApresentação e SiPDF.
- [ ] Montar comparação lado a lado para cada tela.
- [ ] Registrar toda divergência com tela, componente, arquivo, severidade, decisão e status.
- [ ] Não há diferença visual sem registro ou decisão explícita.
- [ ] Verificar barra de título, ribbon, abas, grupos, separadores, painéis, canvas/grade/editor, miniaturas e inspetor conforme a referência.
- [ ] Para SiPDF, confirmar barra dupla, painel lateral, estrutura/miniaturas e inspetor. Se a capacidade não existir, mostrar estado honesto.
- [ ] Confirmar que o modo escuro altera somente o chrome. Conteúdo de documento, célula, slide e página PDF mantém suas cores.

### Marca, tokens e ativos

- [ ] Cores, tipografia, dimensões, espaçamentos, bordas, raios e estados vêm de tokens aprovados, sem literais novos na tela.
- [ ] Conferir paleta: `#1E3A5F`, `#1E40AF`, `#047857`, `#C2410C`, `#991B1B`, `#F4F6F9` e `#1E242B`.
- [ ] Conferir Plus Jakarta Sans para títulos/marca e Inter para interface/corpo, incluindo fallback e licença.
- [ ] Inspecionar ícones de aplicativo, janela, documento, PDF e modelos em uso real.
- [ ] Confirmar o símbolo geométrico `S` aprovado em ícones SiOffice, SiPDF e documentos PDF.
- [ ] Confirmar ausência de Adobe, Acrobat, Foxit, ArtCraft e outros símbolos ou marcas de terceiros nos ativos renderizados e empacotados.
- [ ] Registrar origem, versão, licença e alterações de cada fonte, SVG, PNG, ícone e fixture.
- [ ] Conferir `Cargo.toml`, `Cargo.lock`, `docs/THIRD_PARTY.md`, `docs/LICENCAS.md`, `NOTICE` e `third_party/` contra os commits efetivos. Bloquear distribuição se divergirem.

### Acessibilidade e i18n

- [ ] Percorrer shell, ribbon, menus, abas, grade, editor, canvas, painel PDF, árvore e inspetor exclusivamente pelo teclado.
- [ ] Confirmar ordem de tabulação previsível, foco visível, retorno de foco e ausência de armadilha.
- [ ] Para cada controle, verificar nome, papel e estado, incluindo selecionado, alternado, desabilitado, erro e recurso não suportado.
- [ ] Verificar ativação equivalente por clique, menu e atalho. O mesmo recurso deve emitir o mesmo ID estável.
- [ ] Confirmar que seleção, erro, sucesso e disponibilidade têm sinal além de cor.
- [ ] Calcular contraste real dos estados normal, hover, pressionado, foco, seleção, erro, aviso, sucesso e desabilitado.
- [ ] Exigir pelo menos 4,5:1 para texto normal, 3:1 para texto grande e 3:1 para controles/indicadores gráficos quando aplicável.
- [ ] Confirmar que toda string de usuário, placeholder, erro, estado e nome acessível vem de `si-i18n` em pt-BR.
- [ ] Confirmar que recentes e configurações consultam e persistem em `si-db`; não aceitar estado fixo apresentado como dado real.

## 4. Fase 3 — matriz por sistema e round-trip

Para cada linha da matriz, anexar fixture, licença/origem, comando executado, hashes antes/depois, comparação normalizada, log de reabertura e classificação.

| Sistema | Formatos a classificar | Casos mínimos de round-trip |
|---|---|---|
| SiTexto | `.docx`, `.odt`, `.dotx`, `.ott`; rejeitar `.doc` | Parágrafos, runs mistos, negrito, itálico, estilos, tabela, acentos e conteúdo não editado. Abrir → selecionar/aplicar alteração → salvar como cópia → reabrir → comparar texto, ordem e propriedades cobertas. |
| SiPlanilhas | `.xlsx`, `.ods`, `.xltx`, `.ots`; avaliar `.csv` conforme contrato; rejeitar `.xls` | Múltiplas abas, nomes, fórmulas, números brasileiros, booleanos, strings com vírgula/ponto-e-vírgula, estilos cobertos e células fora de 8×20. Verificar valores, fórmulas, dimensões, abas e ausência de truncamento silencioso. |
| SiApresentação | `.pptx`, `.odp`, `.potx`, `.otp`; rejeitar `.ppt` | Múltiplos slides, layouts, caixas de texto, formas e imagens. Editar um texto e confirmar contagem, ordem, layout e atributos de objetos não editados após reabrir. |
| SiPDF | `.pdf` | PDF externo multipágina, páginas vazias quando válidas, metadados e bookmarks quando declarados. Verificar contagem, renderização, navegação, miniaturas/estrutura e anotações somente se o contrato suportar. Salvar cópia e reabrir preservando invariantes declarados. |

### Casos comuns de abrir, editar e salvar

- [ ] Abrir fixture sem alteração e comparar o modelo normalizado antes/depois.
- [ ] Editar somente o recurso anunciado e confirmar preservação de elementos não editados.
- [ ] Salvar como nova cópia; confirmar hash e integridade do original.
- [ ] Reabrir a saída no SiOffice e comparar estrutura, texto, propriedades e ordem cobertas.
- [ ] Quando houver comando de UI, repetir a mesma operação por serviço e CLI/MCP disponível.
- [ ] Testar destino existente, confirmação explícita, caminho inválido, diretório sem permissão, falha de escrita e ausência de arquivo parcial.
- [ ] Confirmar que não houve sobrescrita implícita, autosave não especificado ou perda silenciosa.
- [ ] Abrir a saída em Microsoft Office e LibreOffice quando o formato for do portão, registrando resultado e reparos.

### Critérios específicos por módulo

- [ ] **SiTexto:** runs/parágrafos e propriedades não editadas permanecem; negrito e itálico só aparecem ativos com seleção e comando comprovados.
- [ ] **SiPlanilhas:** dimensões vêm do workbook; múltiplas abas, fórmulas e células fora do viewport não são achatadas; localização de fórmulas não altera strings entre aspas.
- [ ] **SiApresentação:** o modelo não reduz slides a título/corpo quando o escopo promete preservação; objetos, layouts e ordem não editados permanecem.
- [ ] **SiPDF:** renderização não é confundida com edição; bookmarks, metadados e anotações só são apresentados como funcionais após teste real de round-trip.

## 5. Entradas hostis e segurança de salvamento

Executar cada caso em processo isolado quando possível. O resultado esperado é erro tipado/localizado, sem pânico, sem abortar o aplicativo e sem saída parcial.

- [ ] Arquivo vazio.
- [ ] Bytes aleatórios.
- [ ] ZIP truncado ou sem entradas esperadas.
- [ ] XML malformado, UTF-8 inválido ou conteúdo com entidades quebradas.
- [ ] PDF vazio, `%PDF` truncado, estrutura corrompida e página inválida.
- [ ] Arquivo válido com extensão incompatível.
- [ ] Extensão proibida `.doc`, `.xls` ou `.ppt`.
- [ ] ZIP válido que contém estrutura semântica inesperada, como planilha sem aba ou apresentação sem slide.
- [ ] Fórmula inválida, referência inválida, função desconhecida e divisão por zero.
- [ ] Fórmulas com aspas, vírgula, ponto-e-vírgula, parênteses, acentos, referências absolutas e nomes semelhantes a funções.
- [ ] Caminho inexistente, caminho sem permissão, arquivo somente leitura e destino já existente.
- [ ] Interrupção/falha de escrita, quando o contrato conseguir simular o caso.
- [ ] Em todos os casos, confirmar mensagem em pt-BR, ausência de sucesso falso, original intacto e nenhum arquivo incompleto.

## 6. Interoperabilidade com Microsoft Office e LibreOffice

O teste externo não é substituído por `cargo test`, reabertura no próprio motor, cabeçalho ZIP válido ou `scripts/auditar.sh`.

Para cada fixture e operação, registrar uma linha com: sistema operacional, aplicativo e versão, arquivo/hash, formato, operação, resultado, mensagem de reparo, diferenças observadas, saída/hash e evidência.

- [ ] Abrir no Microsoft Office uma entrada produzida pelo SiOffice.
- [ ] Salvar no Microsoft Office e reabrir no SiOffice.
- [ ] Abrir no LibreOffice uma entrada produzida pelo SiOffice.
- [ ] Salvar no LibreOffice e reabrir no SiOffice.
- [ ] Repetir para DOCX/XLSX/PPTX e cada recurso anunciado na Fase 3.
- [ ] Registrar reparo, aviso, fonte substituída, fórmula alterada, objeto removido ou metadado perdido.
- [ ] Classificar qualquer divergência como suportada, parcial ou não suportada. Não esconder reparo do aplicativo externo.
- [ ] Se Office ou LibreOffice não estiver disponível, marcar `não executado` e bloquear o portão que exige essa evidência; não usar uma execução Linux como substituta.

## 7. Portão automatizado e registro de evidências

Executar na raiz do repositório, com Rust 1.95, e guardar saída completa:

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/auditar.sh
```

- [ ] Executar também os testes específicos dos crates alterados e registrar o comando exato.
- [ ] Verificar dependências, commits efetivos, licenças, `LICENSE`, `NOTICE`, ativos e fixtures.
- [ ] Não interpretar o portão automatizado como prova visual, de acessibilidade ou de Office/LibreOffice.
- [ ] Anotar comandos não executados, limitações do ambiente e falhas conhecidas.
- [ ] Reexecutar somente após a correção correspondente e comparar logs; não apagar ou enfraquecer testes.

## 8. Critérios de bloqueio automático

Marcar a fase como `BLOQUEADA` e interromper o aceite se qualquer item ocorrer:

- [ ] Falta o `Manter` formal da Fase 1 ou falta a evidência externa exigida pelo P0.
- [ ] Falta protótipo/referência com resolução e comparação lado a lado.
- [ ] Existe diferença visual não listada, ativo sem origem/licença ou marca de terceiro.
- [ ] A paleta, tipografia, medidas ou estados usam valor direto fora dos tokens aprovados.
- [ ] Foco não é visível, teclado prende, controle não expõe nome/papel/estado ou contraste falha.
- [ ] Texto de usuário fica fora de `si-i18n` ou mensagem de limitação não está em pt-BR.
- [ ] Ribbon, menu, atalho e automação não usam o mesmo ID/efeito.
- [ ] Botão anuncia recurso sem serviço, teste ou estado honesto.
- [ ] Formato é aceito por extensão, mas não tem adaptador, matriz, fixture e round-trip.
- [ ] Round-trip perde estrutura, formatação, abas, objetos, metadados ou anotações sem aviso e classificação parcial.
- [ ] Entrada hostil causa pânico, saída parcial, corrupção do original ou mensagem de sucesso.
- [ ] Arquivo salvo falha ao reabrir no SiOffice, Microsoft Office ou LibreOffice quando o portão exigir.
- [ ] Commit, dependência, licença, `NOTICE` ou ativo não coincide com o artefato testado.
- [ ] Qualquer comando oficial falha na toolchain declarada, ou foi reportado como executado sem log.

## 9. Saída mínima do laudo

- [ ] Identificação do checkout, ambiente e toolchain.
- [ ] Matriz final por sistema, extensão e operação.
- [ ] Lista de fixtures, origem/licença e SHA-256.
- [ ] Logs dos testes locais e do portão automatizado.
- [ ] Logs de Office/LibreOffice com versões e reparos.
- [ ] Capturas lado a lado e matriz de divergências.
- [ ] Logs de teclado, foco, semântica e contraste.
- [ ] Entradas hostis, resultado esperado/obtido e ausência de saída parcial.
- [ ] Inventário de ativos, marcas, dependências, `LICENSE`/`NOTICE` e divergências.
- [ ] Itens `não executados` e pendências.
- [ ] Veredito por agente para Carrasco e Juiz: `Manter`, `Atualizar` ou `Trocar`.

## 10. Estado inicial desta checklist

Na criação desta checklist, o checkout observado está em `fase-1`, com alterações pré-existentes no repositório e sem evidência nova produzida por este arquivo. Os relatórios disponíveis registram que o portão local passou, mas também registram ausência de comparação visual aprovada, acessibilidade demonstrada, round-trip preservável e testes externos Office/LibreOffice. Portanto, o estado inicial das Fases 2 e 3 é **BLOQUEADO**, até que os portões acima sejam executados e documentados.
