# Matriz de capacidades do SiTexto

**Estado de referência:** branch `fase-1`, HEAD `601541b`, observado em 28/12/2026.  
**Escopo:** preparação técnica das Fases 2 e 3. Este documento não promove capacidade futura a suporte atual.

## Regra de classificação

- **Suportado:** a operação existe no código, tem teste reproduzível para a capacidade declarada e preserva os invariantes do contrato.
- **Parcial:** somente a fatia descrita é comprovada. A UI, a CLI ou a automação deve informar a limitação antes ou junto do resultado.
- **Não suportado:** a operação deve permanecer desabilitada ou retornar estado/mensagem explícita. Não deve produzir uma saída que pareça bem-sucedida.

A extensão, a validade dos bytes e a reabertura pelo mesmo motor não bastam para promover uma capacidade. A promoção exige fixture com proveniência/licença, teste de abrir → editar → salvar ou salvar como → reabrir → comparar e, quando exigido pelo portão, abertura no Microsoft Office e no LibreOffice.

## Estado real por extensão e operação

| Extensão | Abrir | Editar | Salvar / exportar | Preservação | Formatação mínima comprovada | Limitação e mensagem esperada |
|---|---|---|---|---|---|---|
| `.docx` | **Parcial** — `wordcraft_docx::read` lê o arquivo e `Document::plain_text(StoryRef::Body)` extrai texto corrido. | **Parcial** — edição livre da `String` no `egui::TextEdit`; não há seleção semântica nem edição de runs. | **Parcial** — `Document::from_text` gera um DOCX mínimo em novo destino; a política atual usa `create_new` e não sobrescreve. | **Não suportado** para estrutura rica. Runs, estilos de parágrafo, tabelas, cabeçalhos/rodapés, relações, objetos e propriedades não representadas no texto são perdidos ao recriar o documento. | **Texto simples** com quebras, acentos e caracteres XML é a única fatia exercitada. **Negrito e itálico não são suportados**; os rótulos da ribbon são inertes. | Informar que o arquivo foi aberto como texto simples e que a formatação não foi preservada. Falhas de leitura/parse devem retornar erro localizado, sem pânico e sem saída parcial. |
| `.odt` | **Não suportado** — a validação atual aceita somente `.docx`. | **Não suportado**. | **Não suportado**. | **Não suportado**. | Nenhuma formatação comprovada. | Não habilitar por ser formato aberto. Retornar formato não suportado e não criar DOCX ou outro arquivo substituto. |
| `.dotx` | **Não suportado** — modelo não é tratado como DOCX comum. | **Não suportado**. | **Não suportado**. | **Não suportado**. | Nenhuma formatação comprovada. | Exigir contrato próprio de modelo, API efetiva, licença, fixture e round-trip antes de habilitar. Não gerar arquivo enganoso com extensão de modelo. |
| `.ott` | **Não suportado** — não há adaptador ODF nem semântica de modelo. | **Não suportado**. | **Não suportado**. | **Não suportado**. | Nenhuma formatação comprovada. | Retornar formato não suportado. Não inferir suporte a partir da extensão ou da existência do WordCraft. |

Os formatos antigos `.doc`, `.xls` e `.ppt` continuam rejeitados conforme ADR-0021. Para o SiTexto, a rejeição ocorre antes do adaptador e sem arquivo de saída.

## Preservação e salvamento

O modelo atual contém somente `conteudo`, `caminho` e `aviso`. A abertura achata o corpo do DOCX em `String`; o salvamento cria outro documento mínimo. Portanto, não há preservação comprovada de conteúdo não editado, ordem e propriedades de runs, estilos, tabelas, cabeçalhos, rodapés, relações, objetos ou metadados.

A política segura permanece `create_new`: enquanto não houver contrato de escrita atômica, destino existente, backup/recuperação e falha sem arquivo parcial, `arquivo.salvar` não deve ser habilitado para sobrescrever o documento aberto. `salvar como` deve distinguir cópia preservável de geração de documento novo.

Qualquer implementação parcial futura deve declarar a estrutura que não preserva antes de salvar. Não se deve remover silenciosamente formatação, tabelas ou elementos desconhecidos. O erro semântico esperado para esse caso é `arquivo.preservacao_indisponivel`, apresentado em pt-BR por `si-i18n`.

## Mínimo de formatação para a Fase 3

A menor fatia que pode ser promovida em `.docx` é:

1. Modelo sem `egui` com parágrafos e runs, incluindo texto e propriedades de caracteres cobertas.
2. Seleção que mapeie cursor e faixa para runs sem cortar caracteres UTF-8.
3. Comandos estáveis `texto.selecionar`, `texto.negrito` e `texto.italico`, compartilhados por ribbon, menu, atalho e entrada sem UI quando esta existir.
4. Aplicação de negrito e itálico a seleção parcial, inclusive quando a seleção atravessar runs já formatados.
5. Round-trip que mantenha texto, ordem, parágrafos, runs, negrito, itálico e propriedades não editadas declaradas no contrato.
6. Aviso explícito quando o adaptador não puder preservar estrutura fora desse escopo.

Essa lista é um alvo de implementação, não uma declaração de suporte atual. Estilos completos, tabelas, cabeçalhos/rodapés, imagens, formas, relações, comentários, revisão, campos, metadados e demais elementos continuam fora do mínimo até haver API, licença, contrato e teste próprios.

## Fixture e testes obrigatórios

As fixtures devem ser sintéticas ou ter origem e licença registradas. Não incorporar arquivos de Office, LibreOffice ou terceiros sem auditoria de proveniência. A fixture mínima de DOCX deve conter acentos, quebra de linha, ao menos um run em negrito, um em itálico, estilos/parágrafos, uma tabela e conteúdo não editado.

### Testes de unidade e serviço

- Abrir fixture com runs mistos e verificar texto, ordem, parágrafos, negrito e itálico representados separadamente.
- Aplicar negrito a uma seleção parcial e verificar que somente a faixa selecionada muda.
- Aplicar e remover itálico em seleção já parcialmente formatada e verificar o estado resultante.
- Editar acentos, emoji, quebra de linha e `&`, `<` e `>` sem cortar caracteres ou alterar escapes.
- Abrir e salvar sem alteração; comparar contagem e ordem de parágrafos/runs/tabelas e propriedades cobertas.
- Alterar um único run e verificar a preservação dos runs e elementos não editados.
- Testar arquivo vazio, bytes aleatórios, ZIP truncado e XML malformado; exigir erro localizado, sem pânico e sem saída parcial.
- Testar `.odt`, `.dotx` e `.ott` antes de qualquer implementação; exigir estado explícito e ausência de arquivo falso.
- Testar `.doc`, caminho inválido, falta de permissão, modo somente leitura e destino existente; confirmar que o original permanece intacto.
- Executar os comandos de negrito e itálico fora da UI quando o serviço/CLI/MCP existir, verificando o mesmo resultado da ribbon.

### Round-trip e compatibilidade

Para cada capacidade marcada como suportada, executar abrir → selecionar/aplicar alteração → salvar como em destino temporário → reabrir → comparar modelo normalizado. A comparação deve cobrir texto, ordem, propriedades declaradas e conteúdo não editado.

Repetir com DOCX criado no Office e no LibreOffice quando o portão exigir. Registrar aplicativo, versão, arquivo, operação e qualquer reparo ou aviso. `cargo test` e reabertura pelo próprio motor não substituem essa evidência externa.

### Fase 2 e integração

- Confirmar que ribbon, menu, atalho e automação despacham o mesmo ID estável.
- Verificar estados sem seleção, seleção mista, documento somente leitura e comando indisponível.
- Verificar teclado, foco visível, nome/papel/estado acessível e contraste.
- Migrar rótulos e mensagens de extensão, parcialidade, erro e salvamento para `si-i18n` em pt-BR.
- Manter controles de negrito, itálico e estilos desabilitados ou explicitamente parciais até os testes de serviço passarem.

## Estado de testes desta matriz

Nenhum teste novo foi executado ao criar este documento. O relatório `03-2-texto.md` registra um teste existente de texto simples que salva, reabre e recusa sobrescrita; ele não cobre rich text, preservação, ODT, DOTX, OTT, Office ou LibreOffice. O portão completo (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `scripts/auditar.sh`) permanece evidência separada e não deve ser atribuído a esta matriz sem nova execução.

## Dependências e pendências

- Confirmar a API real do commit WordCraft efetivamente compilado antes de escolher o modelo preservável.
- Reconciliar commit, licença, `LICENSE` e `NOTICE` do WordCraft antes de adicionar fixtures ou copiar código.
- Aprovar o contrato do modelo rico, seleção, preservação, comandos, erros e salvamento.
- Criar serviço/adaptador sem `egui`; a tela deve apenas despachar comandos e apresentar estados.
- Criar entrada CLI/MCP ou manter a capacidade marcada como pendente até existir o ponto de entrada sem UI.
- Executar os testes desta matriz na toolchain Rust 1.95 e registrar logs por ambiente.
- Não iniciar suporte a ODT, DOTX ou OTT apenas alterando o filtro de extensão.
