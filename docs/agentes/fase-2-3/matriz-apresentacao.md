# Matriz de capacidades do SiApresentação

**Escopo:** preparação técnica das Fases 2 e 3, sem alteração de código.

**Inspeção:** 28/12/2026, branch `fase-1`, HEAD `601541b`.

**Fontes primárias:** `apps/sioffice/src/apresentacao.rs`, `apps/sioffice/src/arquivo.rs`, `apps/sioffice/Cargo.toml`, `docs/agentes/fase-2-3/03-3-apresentacao.md`, `docs/PLANO_DE_FASES.md`, `docs/agentes/MANUAL.md` e `docs/agentes/fase-2-3/00-sintese.md`.

## Regra de classificação

- **Suportado:** há implementação e teste para a operação, com preservação compatível com o escopo declarado.
- **Parcial:** há uma fatia funcional, mas a operação perde conteúdo, não preserva o arquivo original ou ainda não tem evidência externa.
- **Não suportado:** não há adaptador ou operação funcional. A interface, CLI e automação devem informar esse estado em pt-BR e não gerar saída enganosa.
- **Não comprovado:** a API ou o comportamento não foi validado no commit efetivo do motor. Não publicar como suportado.

A extensão sozinha não define capacidade. Uma entrada ZIP válida também não comprova que o conteúdo foi preservado nem que o arquivo abre sem reparo em Microsoft Office ou LibreOffice.

## Matriz por extensão e operação

| Extensão | Abrir | Editar texto | Salvar/gerar | Preservar conteúdo não editado | Estado publicado nesta rodada |
|---|---|---|---|---|---|
| `.pptx` | **Parcial.** `deckcraft_pptx::import` lê apresentações que o motor aceite. O modelo local reduz cada slide a `(título, corpo)` e concatena os textos das formas. | **Parcial.** É possível editar somente as duas strings do modelo reduzido. Não há runs, parágrafos, estilos, IDs, caixas individuais ou distinção segura entre título, corpo e outras formas. | **Parcial.** `gerar` cria um PPTX novo com `blank_presentation`, layout `TitleAndContent` e duas formas de texto por slide. `arquivo::criar` recusa destino existente. | **Não suportado no fluxo atual.** Ao salvar uma apresentação aberta, a gravação reconstrói o arquivo e descarta objetos, geometria, ordem semântica, estilos, tema, imagens, formas, tabelas, transições, notas e propriedades desconhecidas. | **Parcial**, limitado a PPTX simples gerado pelo próprio código e a leitura que o DeckCraft aceite. Não declarar round-trip preservável. |
| `.odp` | **Não suportado.** Não existe dependência nem caminho de importação ODF observado. | **Não suportado.** | **Não suportado.** Não gerar ODP renomeando ou reutilizando bytes PPTX. | **Não suportado.** | **Não suportado.** Rejeitar explicitamente quando o contrato de extensões for implementado. |
| `.potx` | **Não suportado.** Não há tratamento de modelo OOXML. | **Não suportado.** | **Não suportado.** | **Não suportado.** | **Não suportado.** Não inferir suporte pela semelhança com `.pptx`. |
| `.otp` | **Não suportado.** Não existe adaptador ODF de modelo. | **Não suportado.** | **Não suportado.** | **Não suportado.** | **Não suportado.** Retornar mensagem localizada e não criar arquivo. |
| `.ppt` | **Não suportado e proibido pelo escopo.** O formato binário antigo não integra a lista de formatos abertos e universais. O validador explícito ainda precisa ser criado. | **Não suportado.** | **Não suportado.** | **Não suportado.** | **Rejeitar sem saída**, com erro localizado e sem pânico, assim que o contrato comum de arquivo estiver ativo. |

### Estado detalhado do PPTX atual

A fatia existente cobre apenas este cenário:

1. Criar uma apresentação widescreen vazia.
2. Obter o layout `TitleAndContent`.
3. Criar slides com duas formas textuais.
4. Exportar para bytes PPTX.
5. Importar e coletar textos não vazios das formas.
6. Usar o primeiro texto como título e juntar os demais com `\\n` no corpo.

Isso não cobre preservação de um PPTX existente. A função de salvar sempre parte de uma apresentação nova e não do documento importado.

## Matriz de recursos da Fase 3

| Recurso | Estado atual | Critério para marcar como suportado | Teste exigido |
|---|---|---|---|
| Contagem, ordem e seleção de slides | **Parcial.** A UI seleciona índices e cria slide. Não há exclusão, duplicação ou reordenação. | Modelo preserva IDs ou ordem contratada e comandos alteram a sequência sem descartar objetos. | Fixture com múltiplos slides; criar, excluir, duplicar e reordenar; reabrir e conferir contagem e ordem. |
| Edição de texto | **Parcial.** Título e corpo são editáveis em strings. | Editar um texto no modelo rico sem remover outros elementos ou atributos cobertos. | Abrir → editar um texto → salvar → reabrir; comparar texto editado e elementos não editados. |
| Runs e parágrafos | **Não suportado.** O corpo é uma string com quebras de linha. | Modelo e serialização preservam runs, parágrafos e propriedades anunciadas. | Fixture com vários runs/parágrafos; verificar propriedades antes e depois do round-trip. |
| Negrito, itálico, tamanho e alinhamento | **Não suportado.** Não há comandos nem modelo local para formatação. | Expor somente propriedades comprovadas pela API do commit fixado do DeckCraft. | Fixture formatada; alterar uma propriedade e conferir as demais no documento reaberto. |
| Formas | **Não suportado para edição.** Formas são lidas apenas como texto e não têm geometria ou tipo no modelo local. | Inserir/editar tipo, posição, tamanho e ordem com preservação de formas não editadas. | Fixture com formas; editar texto separado e confirmar que formas, geometria e ordem permanecem. |
| Imagens | **Não suportado para inserção ou edição.** Preservação ainda não comprovada. | API, licença e serialização confirmadas; imagem não editada preservada. | Fixture licenciada com imagem; round-trip e comparação de relação, posição e dimensões. |
| Layouts | **Parcial.** Geração usa somente `TitleAndContent`; layout importado não é guardado no modelo local. | Preservar layout importado e expor somente layouts comprovados. | Fixture com pelo menos dois layouts; editar texto e conferir layout e conteúdo. |
| Notas | **Não suportado.** Não há campo ou caminho de leitura/escrita. | API de notas confirmada no commit efetivo e incluída no contrato de preservação. | Fixture com notas; abrir, editar outro elemento, salvar e conferir notas. |
| Tema, transições e metadados | **Não suportado para preservação anunciada.** Não fazem parte do modelo local. | Definir explicitamente o que o adaptador preserva e testar cada propriedade publicada. | Fixture rica; comparar atributos cobertos após edição de texto. |
| Canvas, miniaturas e seleção visual | **Não suportado na tela atual.** A UI mostra campos de texto e seleção por rótulo. | Componentes de Fase 2 com estado real, comandos estáveis, foco e comparação visual aprovada. | Captura lado a lado na resolução do protótipo, teste de teclado e matriz de divergências. |

## Preservação obrigatória

O primeiro marco da Fase 3 deve ser um adaptador sem `egui` que mantenha o documento importado como modelo rico. A conversão para `Vec<(String, String)>` não pode continuar sendo o contrato de edição, porque ela perde:

- contagem e ordem semântica de formas;
- IDs, posição, tamanho e geometria;
- runs, parágrafos e estilos de texto;
- imagens, tabelas e formas;
- layouts, tema, transições e notas;
- metadados e propriedades desconhecidas que o contrato declarar preserváveis.

Uma edição anunciada como suportada exige o ciclo completo **abrir → editar → salvar → reabrir**. O teste deve comparar o recurso editado e os elementos não editados cobertos pelo contrato. A abertura e o salvamento em Microsoft Office e LibreOffice devem ser registrados separadamente, com versões, arquivos, operação e mensagens de reparo.

O tema da aplicação altera somente o chrome da interface. Ele não deve recolorir texto, imagens, formas ou outros pixels do slide.

## Contratos de arquivo e mensagens

Antes de ligar ribbon, menu, atalho ou automação, aprovar o contrato comum de comandos, capacidades, erros e preservação. A UI não deve chamar o motor diretamente.

IDs candidatos, sujeitos ao ADR comum:

- `slide.novo`;
- `slide.excluir`;
- `slide.duplicar`;
- `slide.mover`;
- `texto.editar`;
- `texto.negrito`;
- `texto.italico`;
- `objeto.inserir_forma`;
- `objeto.inserir_imagem`;
- `layout.aplicar`;
- ações de abrir, salvar e salvar como.

Enquanto o serviço não existir, o controle deve ficar desabilitado ou exibir uma mensagem localizada de recurso parcial/não suportado. O fluxo atual de `arquivo::criar` impede sobrescrever o destino existente; não ativar edição preservável antes de definir confirmação, escrita segura, backup e salvar como.

Mensagens mínimas a catalogar em `si-i18n`:

- formato `.odp`, `.potx`, `.otp` ou `.ppt` não suportado;
- PPTX aberto com preservação parcial;
- recurso de slide, objeto, layout ou nota ainda não suportado;
- arquivo vazio, truncado, ZIP/XML inválido ou extensão incompatível;
- destino existente e falha de permissão;
- salvamento concluído somente quando a operação realmente terminar.

## Plano de testes reproduzíveis

### Evidência existente nesta rodada

- `apps/sioffice/src/apresentacao.rs` contém `salva_e_reabre_pptx`, que gera um PPTX simples, verifica `bytes.starts_with(b"PK")` e compara apenas título/corpo após reabrir.
- `./scripts/auditar.sh` foi registrado no relatório específico como aprovado em formatação, clippy, testes e versão única do `egui`. Esse resultado é evidência anterior do checkout; não é prova de preservação nem de compatibilidade Office/LibreOffice.
- Nenhum teste externo em Microsoft Office ou LibreOffice foi executado nesta preparação.

### Testes da implementação futura

1. **PPTX mínimo:** fixture sintética com origem/licença registrada; abrir, editar texto, salvar e reabrir.
2. **Múltiplos slides e layouts:** conferir contagem, ordem, IDs ou equivalente contratado, título, corpo e layout.
3. **Objetos não editados:** fixture com formas, imagens e múltiplas caixas; editar apenas um texto e comparar objetos restantes.
4. **Formatação anunciada:** testar cada propriedade individual publicada, sem considerar igualdade de strings suficiente.
5. **Comandos de slides:** criar, excluir, duplicar e reordenar; verificar invariantes de ordem e estado habilitado/desabilitado.
6. **Entradas hostis:** ZIP truncado, ZIP sem XML esperado, XML malformado, PPTX vazio, extensão incompatível, `.ppt` e caminho sem permissão; nenhum caso pode causar pânico, saída parcial ou sucesso falso.
7. **ODP/POTX/OTP:** até existir adaptador comprovado, confirmar erro `não suportado`, mensagem pt-BR e ausência de arquivo de saída.
8. **Salvamento:** testar destino existente, salvar como, falha de permissão, escrita segura e reabertura do arquivo resultante.
9. **Acessibilidade da Fase 2:** tabulação, foco visível, nome/papel/estado e contraste real dos estados da ribbon, miniaturas e canvas.
10. **Compatibilidade externa:** abrir e salvar fixtures PPTX no Microsoft Office e no LibreOffice, registrando versões, avisos de reparo e resultado.
11. **Portão Rust 1.95:** executar e registrar `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `./scripts/auditar.sh`.
12. **Licenças:** alinhar commit efetivo do DeckCraft, dependências transitivas, `LICENSE`, `NOTICE`, fixtures e inventário antes de distribuir ou copiar ativos.

## Pendências que bloqueiam o aceite

- Veredito `Manter` da Fase 1 e evidência externa de ida e volta.
- ADR de capacidades, comandos, abertura/salvamento e preservação.
- Reconciliação de commits, licenças, `LICENSE`/`NOTICE` e fixtures do DeckCraft.
- Adaptador/modelo rico de slides sem dependência de `egui`.
- Contrato de rejeição explícita de `.odp`, `.potx`, `.otp` e `.ppt` enquanto não suportados.
- Fixture PPTX rica, sintética ou licenciada, com layouts, objetos e propriedades cobertas.
- Protótipo aprovado, captura lado a lado e evidência de acessibilidade da Fase 2.
- Testes de round-trip por recurso e testes hostis sem pânico.
- Abertura em Microsoft Office e LibreOffice com logs e versões.

Até essas evidências existirem, o SiApresentação deve ser descrito como **PPTX parcial para apresentações simples**, com **ODP, POTX e OTP não suportados**, e sem promessa de preservação de documentos existentes.
