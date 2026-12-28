# Agente 3.2 — SiTexto: formatação essencial e preservação

**Escopo:** levantamento técnico executável das Fases 2 e 3, sem alteração de código compartilhado, sem commit e sem push.

**Data/checkout observado:** 28/12/2026; branch `fase-1`; HEAD `601541b` (`feat: renderizar páginas PDF no SiPDF`). O único estado não rastreado observado antes deste relatório foi a própria pasta `docs/agentes/fase-2-3/`.

## 1. Parecer executivo

**Status do SiTexto: PARCIAL; não atende ainda ao entregável mínimo da Fase 3.**

Há uma prova funcional pequena de ida e volta para texto simples em `.docx`: `apps/sioffice/src/texto.rs` chama `wordcraft_docx::read`, extrai `Document::plain_text(StoryRef::Body)`, e cria um novo documento com `Document::from_text`. O teste embutido cobre acentos, quebra de linha, caracteres XML e recusa de sobrescrita.

Essa implementação não é edição de documento preservável. Ao converter o documento em `String`, ela perde formatação de caracteres, estilos de parágrafo, tabelas, cabeçalhos/rodapés, relações, objetos e qualquer estrutura que não esteja representada no texto corrido. O salvamento também não altera o documento aberto: gera outro `Document` mínimo. Portanto, negrito e itálico estão apenas desenhados como rótulos inativos na ribbon; não existem seleção, estado de formatação, comandos ou persistência desses recursos.

A Fase 2 também não está fechada para este agente: a tela de texto usa uma ribbon comum e estática montada em `main.rs`, com textos literais, sem comandos estáveis, sem ligação dos botões à edição e sem evidência de comparação lado a lado com protótipo. A entrega de Fase 2 é responsabilidade compartilhada com Agentes 4 e 8, mas o trabalho do SiTexto precisa fornecer estados, comandos e mensagens para a tela.

Recomendação: manter a branch em desenvolvimento, mas não declarar “formatação preservada” nem aprovar a Fase 3. Primeiro deve ser definido um contrato de documento rico/adaptador preservável e uma matriz explícita por extensão. Depois, implementar a menor fatia comprovável: abrir DOCX com runs/parágrafos preservados, selecionar texto, aplicar negrito e itálico, salvar e reabrir sem perder propriedades não editadas.

## 2. Estado real por capacidade

| Capacidade | Estado observado | Evidência | Classificação recomendada |
|---|---|---|---|
| Abrir `.docx` | Lê bytes e chama WordCraft | `texto.rs:22-29` | Parcial: somente texto corrido é preservado no modelo da aplicação |
| Exibir texto | `egui::TextEdit::multiline` sobre `String` | `texto.rs:72-76` | Suportado apenas como texto simples |
| Editar texto | Edição livre da string | `texto.rs:74-75` | Suportado para texto sem rich text |
| Negrito | Botão/rótulo na ribbon, sem callback | `main.rs:108-114` | Não suportado |
| Itálico | Botão/rótulo na ribbon, sem callback | `main.rs:108-114` | Não suportado |
| Preservar formatação | `plain_text` + `Document::from_text` | `texto.rs:27-29`, `texto.rs:36` | Não suportado |
| Estilos | Nenhum campo/modelo na aplicação | `Texto` contém só `conteudo`, `caminho`, `aviso` | Não suportado |
| Tabelas | Nenhum modelo ou widget | ausência em `texto.rs` | Não suportado |
| Cabeçalhos/rodapés | Nenhum modelo ou fluxo | ausência em `texto.rs` | Não suportado |
| Salvar novo DOCX | Gera DOCX mínimo e usa `create_new` | `texto.rs:32-46` | Parcial |
| Salvar documento aberto | Não há overwrite nem fluxo de salvar | `texto.rs:64-68`; `create_new` | Não suportado |
| `.odt` | Extensão rejeitada | `e_docx` | Não suportado; mensagem deve ser localizada |
| `.dotx` / `.ott` | Extensão rejeitada | `e_docx` | Não suportado; não declarar como modelo funcional |
| `.doc`, `.xls`, `.ppt` | Não há adaptador; regra normativa proíbe | ADR-0021 | Deve rejeitar explicitamente, sem criar arquivo |
| CLI/MCP sem UI | Não há ponto de entrada do SiTexto | workspace atual | Não demonstrado; requisito arquitetural pendente |
| Arquivo corrompido | Erro do parser é convertido em `String` | `texto.rs:27` | Parcial; precisa teste hostil e mensagem traduzida |

A classificação “parcial” é importante: gerar um DOCX válido ou recuperar o texto não prova fidelidade documental. A matriz de capacidade deve distinguir importação, edição, exportação, preservação e limitações por extensão.

## 3. Lacunas das Fases 2 e 3

### 3.1 Fase 2 — tela do SiTexto

O shell em `apps/sioffice/src/main.rs` monta uma barra de título e duas linhas de botões para os módulos. Para SiTexto, os rótulos são `Arquivo`, `Início`, `Inserir`, `Layout`, `Referências`, `Revisão`, `Exibir` e `Colar`, `Copiar`, `Negrito`, `Itálico`, `Estilos`, `Localizar`. Os botões de comando não possuem ações; `ui.add_enabled(ligado, ...)` apenas desenha a primeira linha habilitada.

Lacunas executáveis:

1. Definir IDs estáveis de comandos de texto, pelo menos abrir, salvar, salvar como, desfazer/refazer, localizar, aplicar negrito e aplicar itálico. Ribbon, menu, atalho e automação devem despachar o mesmo comando, sem editar o motor diretamente.
2. Expor o estado de seleção e o estado ligado/desligado de negrito/itálico para a UI. Um botão visual sem seleção ou sem comando não pode ser apresentado como recurso concluído.
3. Migrar rótulos, mensagens de estado, mensagens de extensão e nomes acessíveis para `si-i18n`; hoje há literais em `main.rs`, `texto.rs` e `arquivo.rs`.
4. Usar tokens de `si-theme`/componentes de `si-ui`, sem inserir cores ou dimensões arbitrárias na nova tela.
5. Comparar a tela do SiTexto lado a lado com o protótipo aprovado, na resolução exigida pelo portão, e registrar cada divergência. A compilação da tela não é evidência de aprovação visual.
6. Garantir navegação por teclado, foco sem armadilha, nome/papel/estado de cada controle e contraste conforme `AGENTS.md`.

A implementação deve permanecer desacoplada: a tela despacha comandos; o modelo/serviço aplica edição e serialização. Não colocar lógica WordCraft em componentes comuns de `si-ui`.

### 3.2 Fase 3 — formatação e preservação

O requisito específico do Manual para Agente 3.2 é “Negrito, itálico e formatação preservada”. O estado atual falha nos três pontos como recurso de documento rico:

- não há representação de runs com propriedades de caracteres;
- não há seleção ou faixa de edição;
- não há comando de formatação;
- o documento é achatado em texto corrido durante a abertura;
- o salvamento recria o documento, em vez de editar a estrutura importada;
- não há teste com um fixture que já contenha negrito/itálico e conteúdo não editado;
- não há teste de abertura no Microsoft Office e LibreOffice;
- não há suporte comprovado para ODT e modelos.

A menor entrega aceitável deve preservar, no mínimo, parágrafos, runs, texto, negrito e itálico dos trechos editados e não editados, com round-trip. O contrato deve definir o comportamento quando WordCraft não puder preservar determinado elemento: erro explícito, estado “parcial” e/ou aviso de perda antes de salvar; nunca perda silenciosa.

## 4. Arquivos exatos a alterar na implementação futura

A lista abaixo é um plano de alteração, não uma declaração de mudanças feitas nesta rodada.

### Prioridade P0 — contratos e capacidade

- `/home/ubuntu/SiOffice/Cargo.toml`: incluir o crate de modelo/adaptador de texto somente após definir as camadas; manter serviços e motores sem `egui`.
- `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml`: trocar dependências diretas de WordCraft por adaptador próprio quando este existir; manter commit efetivo fixado e alinhado à documentação/licenças.
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md`: registrar o modelo rico, limites de WordCraft, preservação e matriz por extensão.
- `/home/ubuntu/SiOffice/docs/DECISOES.md` e novo ADR de SiTexto: decidir se a estratégia é modelo rico completo ou edição mínima preservável; definir comandos, erros e semântica de perda.
- `/home/ubuntu/SiOffice/docs/THIRD_PARTY.md`, `/home/ubuntu/SiOffice/docs/LICENCAS.md`, `/home/ubuntu/SiOffice/NOTICE` e `/home/ubuntu/SiOffice/third_party/`: reconciliar commit de WordCraft com o manifest efetivamente compilado e preservar LICENSE/NOTICE antes de fixtures ou cópia/fork.

### Prioridade P1 — núcleo do documento

- `/home/ubuntu/SiOffice/apps/sioffice/src/texto.rs`: deixar de usar `String` como modelo principal; extrair serviço/adaptador, comandos de edição, seleção, estados de formatação, importação/exportação e erros tipados. Enquanto o adaptador não existir, não anunciar negrito/itálico como ativos.
- Novo crate recomendado, nome a decidir em ADR, por exemplo `/home/ubuntu/SiOffice/crates/motores/si-texto/` ou `/home/ubuntu/SiOffice/crates/formatos/si-texto/`: modelo sem `egui`, comandos, seleção/runs, capabilities, leitura/escrita DOCX e erro de preservação.
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`: contrato comum para abrir, salvar e salvar como; extensão permitida/proibida, erro tipado, arquivo existente, modo somente leitura e caminho inválido. A política atual de `create_new` deve continuar até haver fluxo explícito de overwrite seguro/backup.
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`: catálogo pt-BR para rótulos, comandos, estado parcial, arquivo corrompido, extensão incompatível, recurso não suportado, perda potencial e sucesso de round-trip.

### Prioridade P2 — UI e evidência

- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`: registrar/despachar comandos e integrar estado da ribbon; retirar rótulos de comando estáticos quando houver componentes em `si-ui`.
- `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`: componentes de ribbon, ação/atalho, foco e acessibilidade; sem dependência de motor de documento ou `si-db`.
- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`: tokens semânticos para ribbon e estados de seleção/foco/desabilitado.
- `/home/ubuntu/SiOffice/apps/sioffice/src/inicio.rs`: se o shell passar a abrir documentos recentes de verdade, integrar com `si-db`; não é requisito específico do motor de texto, mas bloqueia o aceite completo da Fase 2.
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/`: adicionar matriz de recursos, capturas comparativas e logs de testes sem substituir evidência por inspeção subjetiva.
- Fixtures novas em `/home/ubuntu/SiOffice/apps/sioffice/tests/fixtures/` ou diretório de testes do novo crate: somente arquivos com origem/licença registrada; não copiar exemplos de Office/LibreOffice sem auditoria de licença.

Não há motivo para alterar `planilha.rs`, `apresentacao.rs` ou `pdf.rs` para entregar o escopo do Agente 3.2, salvo integração compartilhada de i18n/comandos previamente acordada. Alterações em `.github/workflows/` devem ficar em PR próprio conforme `AGENTS.md`.

## 5. Dependências e bloqueios

1. **Portão da Fase 1:** `PLANO_DE_FASES.md` determina que a Fase 2 só começa após a anterior receber “Manter”. A documentação existente não contém evidência deste checkout abrindo os arquivos no Microsoft Office e no LibreOffice; teste unitário local não substitui isso.
2. **API real do WordCraft:** confirmar no commit `e9eecb18a2bb6430f630fa8cd52a4695115437cc` quais estruturas de runs, estilos e gravação preservável existem. Não assumir que a API documentada para texto simples suporta rich text.
3. **Licenças e terceiros:** `third_party/` não existe apesar de ser referido na documentação; os commits do manifest e dos relatórios divergem. Não copiar, forkar ou embutir fixtures/ativos antes de reconciliar LICENSE/NOTICE.
4. **Modelo de seleção:** `egui::TextEdit` simples não expõe uma seleção semântica ligada a runs. É necessário escolher um editor/modelo que permita mapear cursor e faixa para segmentos formatados, ou implementar um adaptador de seleção controlado.
5. **Preservação:** se o motor não conservar elementos desconhecidos, é necessário limitar o escopo e avisar perda antes de salvar; não reconstruir o documento silenciosamente.
6. **i18n:** o catálogo atual de `si-i18n` contém apenas formatação de moeda. Mensagens fixas de texto violam a regra de `AGENTS.md`.
7. **Comandos offline/sem UI:** o requisito do repositório exige que todo recurso funcione por CLI ou MCP; hoje não existe entrada equivalente para SiTexto, portanto ela deve ser criada ou a capacidade deve ser marcada como pendente.
8. **Rust 1.95:** validar a implementação e dependências na toolchain declarada, não somente na versão mais nova usada em evidências anteriores.

## 6. Riscos técnicos e mitigação

- **Perda silenciosa de formatação:** `plain_text`/`from_text` destrói propriedades. Mitigação: modelo rico ou edição estrutural mínima; fixture de round-trip com comparação de propriedades.
- **Falsa aprovação por bytes válidos:** um ZIP/DOCX válido pode estar semanticamente empobrecido. Mitigação: comparar runs, estilos, tabelas e conteúdo não editado; abrir no Office e LibreOffice.
- **Capacidade superdeclarada:** o manual lista `.odt`, `.dotx` e `.ott`, mas o código aceita apenas `.docx`. Mitigação: matriz explícita `suportado`/`parcial`/`não suportado` e mensagens localizadas.
- **API alpha e incompatível:** WordCraft está em estado inicial e é dependência Git. Mitigação: adaptador próprio, commit fixado, testes contra fixtures e não editar upstream sem licença/NOTICE.
- **Sobrescrita insegura ou fluxo incompleto:** `create_new` evita corrupção do original, mas impede “Salvar” no documento aberto. Mitigação: definir backup/atomicidade/confirmar overwrite como contrato separado.
- **Desacoplamento quebrado:** ligar botões diretamente ao motor recria o problema atual e impede CLI/MCP. Mitigação: comandos estáveis, serviço sem `egui`, UI como despachante.
- **Fixture sem proveniência:** exemplos reais podem conter conteúdo/ativos não redistribuíveis. Mitigação: fixtures mínimas geradas pelo próprio teste, licença registrada e NOTICE atualizado.
- **Acessibilidade incompleta:** contraste do tema não prova foco e teclado. Mitigação: teste de estados, inspeção por teclado e nomes/papéis/estados acessíveis.

## 7. Critérios de aceite

### Fase 2 — SiTexto

- Tela do SiTexto comparada lado a lado ao protótipo aprovado, na mesma resolução, com todas as diferenças registradas.
- Ribbon, menus e atalhos usam IDs estáveis de comando e apresentam corretamente estado habilitado, desabilitado e alternado.
- Navegação completa por teclado sem armadilha de foco; controles com nome, papel e estado.
- Cores, tipografia, espaçamento, foco e estados vêm de `si-theme`/componentes aprovados; contraste mínimo de 4,5:1 para texto e 3:1 para controles.
- Rótulos e mensagens de usuário passam por `si-i18n` em pt-BR.
- Extensão incompatível, formato não suportado e limitação parcial são informados sem fingir sucesso.

### Fase 3 — mínimo do Agente 3.2

- Matriz de capacidades por `.docx`, `.odt`, `.dotx` e `.ott`, separando importação, edição, exportação e preservação.
- Fixture DOCX licenciada contém texto com acentos, pelo menos um run em negrito, um em itálico, estilos/parágrafos, tabela e conteúdo não editado.
- Abrir → selecionar/aplicar negrito ou itálico → salvar → reabrir preserva o texto e as propriedades cobertas do trecho editado.
- Runs, parágrafos, tabela e propriedades não editadas permanecem presentes e na ordem esperada; não há achatamento silencioso.
- Saída abre no Microsoft Office e no LibreOffice, quando o portão exigir, sem reparo ou aviso inesperado.
- Arquivo corrompido, ZIP truncado, XML malformado, vazio, extensão incompatível e caminho sem permissão retornam erro localizado sem pânico e sem criar saída parcial.
- Se ODT/DOTX/OTT continuarem fora do escopo implementado, a UI/CLI/MCP retorna “não suportado” ou “parcial” de modo explícito; não basta aceitar a extensão.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `scripts/auditar.sh` passam na toolchain Rust 1.95.

## 8. Testes planejados

### 8.1 Testes unitários do modelo/adaptador

1. Importar fixture com runs mistos e verificar que texto, ordem, negrito e itálico são representados separadamente.
2. Aplicar negrito a seleção parcial e verificar que o run é dividido corretamente, sem formatar caracteres fora da seleção.
3. Aplicar/remover itálico, inclusive sobre seleção já parcialmente formatada; verificar estado resultante por relação, não por valores acidentais.
4. Editar texto com acentos, emoji, quebra de linha e caracteres XML (`&`, `<`, `>`), verificando limites de seleção sem cortar UTF-8.
5. Salvar e reabrir documento sem alteração; comparar propriedades cobertas, contagem/ordem de parágrafos/runs/tabelas e conteúdo.
6. Alterar apenas um run e verificar preservação dos runs e elementos não editados.
7. Testar arquivo vazio, bytes aleatórios, ZIP truncado e XML malformado; exigir erro, não pânico.
8. Testar extensão `.doc`, `.odt`, `.dotx`, `.ott` antes da implementação; verificar status explícito e ausência de arquivo de saída falso.
9. Testar arquivo existente, caminho inválido, modo somente leitura e falha de gravação; confirmar que o original não é corrompido.
10. Testar comando de negrito/itálico fora da UI, pelo serviço/CLI/MCP quando a entrada existir, garantindo o mesmo resultado que a ribbon.

### 8.2 Round-trip e compatibilidade externa

1. Gerar/registrar fixture com negrito, itálico, estilos, tabela, cabeçalho se o motor declarar suporte, acentos e elemento desconhecido.
2. Abrir → editar apenas o trecho designado → salvar em caminho temporário → reabrir e comparar modelo normalizado.
3. Abrir a saída no Microsoft Office e LibreOffice; registrar versão, resultado e qualquer reparo.
4. Verificar que uma entrada declarada “parcial” produz aviso e que não existe perda não informada.
5. Repetir em `.docx` criado no Office e no LibreOffice, não apenas em arquivo produzido pelo próprio SiOffice.

### 8.3 UI/Fase 2

1. Testar que clique, atalho e menu de negrito/itálico despacham o mesmo ID e alteram o mesmo estado.
2. Testar estados sem seleção, seleção mista, comando indisponível e documento somente leitura.
3. Testar teclado completo, foco visível, ordem de tabulação, nome/papel/estado e contraste.
4. Capturar SiTexto na resolução do protótipo e produzir comparação lado a lado com lista de diferenças.
5. Testar mensagens pt-BR de abertura, salvamento, formato parcial/não suportado e erro de arquivo via `si-i18n`.

### 8.4 Portão do repositório

Executar e registrar, na toolchain declarada:

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/auditar.sh
```

Nesta rodada de levantamento não foi executado novamente o portão completo; portanto não há nova evidência de aprovação a declarar. A evidência anterior registrada por outros relatórios cobre a base atual, não a implementação futura de rich text.

## 9. Entregas prioritárias ordenadas

1. Bloquear a declaração de formatação preservada no produto/documentação até existir matriz e teste real.
2. Confirmar API/capacidade do commit efetivo do WordCraft e reconciliar licença, commit, LICENSE/NOTICE e árvore `third_party`.
3. Criar ADR/contrato do modelo rico, comandos, seleção, erros e política de perda.
4. Extrair novo serviço/adaptador de SiTexto sem `egui`; manter `texto.rs` como composição visual temporária.
5. Implementar DOCX com preservação da menor fatia: texto, parágrafos/runs, negrito e itálico.
6. Adicionar fixtures licenciadas e testes de round-trip, corrupção e não sobrescrita.
7. Ligar ribbon, atalhos e menus a comandos estáveis; migrar mensagens para `si-i18n` e tokens para `si-theme`/`si-ui`.
8. Validar Office/LibreOffice e capturas visuais do SiTexto; entregar matriz de capacidade e logs ao Carrasco/Juiz.
9. Só depois avaliar estilos/tabelas completos e ODT/DOTX/OTT conforme suporte comprovado do motor; não expandir extensão por simples mudança de filtro.

## 10. Arquivos revisados nesta rodada

- `/home/ubuntu/SiOffice/docs/PLANO_DE_FASES.md`
- `/home/ubuntu/SiOffice/docs/agentes/MANUAL.md`
- `/home/ubuntu/SiOffice/AGENTS.md`
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md`
- `/home/ubuntu/SiOffice/docs/DECISOES.md`
- `/home/ubuntu/SiOffice/docs/ADR/0001-nucleo-rust-egui.md`
- `/home/ubuntu/SiOffice/docs/ADR/0018-licenca-apache.md`
- `/home/ubuntu/SiOffice/docs/ADR/0019-banco-sqlite.md`
- `/home/ubuntu/SiOffice/docs/ADR/0020-front-end-e-back-end.md`
- `/home/ubuntu/SiOffice/docs/ADR/0021-sem-formatos-binarios-antigos.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/01-arquitetura.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/02-licencas.md`
- `/home/ubuntu/SiOffice/Cargo.toml`
- `/home/ubuntu/SiOffice/Cargo.lock`
- `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml`
- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/texto.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`
- `/home/ubuntu/SiOffice/scripts/auditar.sh`
- `/home/ubuntu/SiOffice/scripts/importar-bases.sh`
- `/home/ubuntu/SiOffice/docs/THIRD_PARTY.md`
- `/home/ubuntu/SiOffice/docs/LICENCAS.md`
- `/home/ubuntu/SiOffice/LICENSE`
- `/home/ubuntu/SiOffice/NOTICE`
- `/home/ubuntu/SiOffice/rust-toolchain.toml`

## 11. Resultado da rodada

Nenhum arquivo de código compartilhado foi alterado. O único artefato produzido é este relatório. O SiTexto deve ser encaminhado como **parcial / atualizar**, com bloqueio de aceite da Fase 3 até que formatação essencial, preservação e round-trip externo tenham evidência reproduzível.
