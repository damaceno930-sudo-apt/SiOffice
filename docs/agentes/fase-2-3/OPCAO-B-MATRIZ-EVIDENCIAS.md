# Opção B — matriz de evidências para fechar o P0

**Repositório:** `/home/ubuntu/SiOffice`
**Branch de referência:** `fase-1`
**Escopo:** validação externa com LibreOffice e ONLYOFFICE para DOCX, XLSX, PPTX e PDF; GenOffice pode atuar como fallback da segunda referência quando o ONLYOFFICE permanecer indisponível.
**Regra:** esta matriz orienta a execução e o laudo. Ela não transforma uma pendência em aprovação.

## 1. Estado do portão

O P0 só pode ser fechado quando houver evidência rastreável de abrir, editar, salvar e reabrir os formatos exigidos no LibreOffice e no ONLYOFFICE ou, se o ONLYOFFICE permanecer indisponível após tentativa registrada, no GenOffice como fallback explicitamente identificado, com versões dos aplicativos, arquivos e hashes, mensagens de reparo, comparação de conteúdo e propriedades cobertas, além do veredito formal do Juiz.

O laudo existente registra uma rodada sintética no LibreOffice `24.2.7.2 420 (Build:2)`. Essa rodada cobriu conversões headless e reabertura pelos adaptadores do SiOffice. Ela registrou DOCX e PPTX aprovados no subconjunto testado, XLSX parcial por causa de recálculo e PDF aberto/exportado. Não houve execução no ONLYOFFICE registrada nos documentos consultados. Portanto, o ONLYOFFICE deve aparecer como **não executado** até que uma rodada real seja registrada.

A matriz não exige Microsoft Office nesta Opção B. A ausência do Microsoft Office é coberta pela decisão formal do plano; a segunda referência pode ser ONLYOFFICE ou GenOffice fallback, mas nunca deve ser registrada com o nome de outro aplicativo.

## 2. Convenções de estado

| Estado | Uso obrigatório |
|---|---|
| `suportado` | A operação foi executada no aplicativo indicado, a saída reabriu, as comparações cobertas passaram e não houve reparo ou perda não classificada. |
| `parcial` | A operação funcionou apenas na fatia descrita, ou houve diferença, reparo, recálculo, perda ou limite conhecido que foi registrado. |
| `não suportado` | O SiOffice não deve habilitar a operação ou produzir uma saída que pareça válida. |
| `não executado` | A rodada não ocorreu. Usar quando o aplicativo, a fixture ou a condição de execução estava indisponível. Não equivale a aprovado, reprovado ou suportado. |
| `bloqueado` | O item impede o fechamento do P0, por falta de evidência obrigatória, falha sem classificação ou ausência do veredito formal. |

Cada célula deve conter o estado e apontar para o log ou captura correspondente. Um arquivo que apenas abre no mesmo motor do SiOffice não fecha a evidência externa.

## 3. Registro mínimo de cada rodada

Antes da execução, criar um diretório de evidências imutável ou versionado, por exemplo `docs/agentes/fase-2-3/evidencias/p0-opcao-b/<data>/`. Para cada entrada e saída, registrar:

- sistema operacional, arquitetura, locale, resolução e escala/DPI quando houver inspeção visual;
- aplicativo, edição e versão exata;
- branch, commit e versão do SiOffice usados para gerar a entrada;
- nome da fixture, origem, licença e `SHA-256` da entrada, da saída e das cópias intermediárias;
- operação executada e ordem dos passos;
- mensagem de reparo, aviso de compatibilidade, fonte substituída, fórmula alterada, objeto removido ou metadado perdido;
- log bruto do aplicativo ou do comando headless, captura de cada aviso e captura visual quando aplicável;
- comparação normalizada do conteúdo e das propriedades cobertas;
- estado final, diferença observada, limitação e responsável pela classificação.

### Modelo de linha de evidência

| Campo | Valor a preencher |
|---|---|
| ID da evidência | `P0-<aplicativo>-<formato>-<caso>` |
| Data/hora e ambiente | `<data>, `<SO/arquitetura/locale>` |
| Aplicativo/versão | `LibreOffice <versão>` ou `ONLYOFFICE <versão>` |
| Fixture/origem/licença | `<ID>, <origem>, <licença>` |
| Entrada e SHA-256 | `<caminho>, <hash>` |
| Operação | `abrir → editar → salvar como → fechar → reabrir` |
| Reparos/avisos | `nenhum` ou transcrição literal com caminho da captura/log |
| Saída e SHA-256 | `<caminho>, <hash>` |
| Comparação | `conteúdo: passou/falhou; propriedades: passou/falhou/não coberta` |
| Estado | `suportado`, `parcial`, `não suportado`, `não executado` ou `bloqueado` |
| Evidência | `<log/captura/relatório>` |

## 4. Matriz de execução por aplicativo e formato

A coluna ONLYOFFICE está explicitamente como `não executado` porque não há execução registrada e a disponibilidade deve ser confirmada no início da rodada. Substituir esse estado somente após executar o caso e guardar a evidência; não preencher por inferência.

| Formato | Caso prático | LibreOffice | ONLYOFFICE | Conteúdo a comparar | Propriedades a comparar | Evidência e critério de aprovação |
|---|---|---|---|---|---|---|
| DOCX | Abrir fixture SiOffice, editar texto em um parágrafo, salvar como nova cópia, fechar e reabrir no SiOffice | `parcial` na rodada sintética registrada; repetir com fixture persistida antes do aceite | `não executado` | Texto, acentos, quebras, ordem de parágrafos e alteração solicitada | Runs, negrito/itálico, estilos, tabela, cabeçalho/rodapé, relações e metadados somente se cobertos pela fixture e pelo contrato | Aprovar só se a saída reabrir sem reparo inesperado e as propriedades anunciadas permanecerem. Registrar perda como `parcial`. |
| DOCX | Abrir no aplicativo externo uma entrada produzida pelo SiOffice, editar e salvar; reabrir a saída no SiOffice | `parcial` na rodada sintética; a evidência existente não fecha preservação rica | `não executado` | Texto antes/depois e edição feita no aplicativo externo | Mesmas propriedades cobertas, incluindo conteúdo não editado | Aprovar a operação somente com log do aplicativo, hash da saída, comparação normalizada e reparos explicitamente ausentes ou classificados. |
| XLSX | Abrir fixture com valores, fórmula, acentos e célula vazia; editar valor, salvar nova cópia e reabrir | `parcial`; a rodada registrou valores `10` e `5`, recálculo para `15` e lacuna de recálculo na entrada inicial | `não executado` | Valores, fórmula, resultado calculado, tipos e strings literais | Abas, nomes/ordem, dimensões, formatos de número, estilo, referências e células fora da grade coberta | Não promover sem distinguir fórmula preservada de resultado recalculado. Qualquer recálculo, alteração de fórmula ou perda de estilo deve constar no log. |
| XLSX | Abrir no aplicativo externo uma entrada SiOffice, editar uma célula e salvar; reabrir no SiOffice | `parcial` no subconjunto sintético registrado | `não executado` | Conteúdo editado e conteúdo não editado, inclusive células distantes | Fórmulas, abas, dimensões, estilos e metadados cobertos | Aprovar apenas se não houver truncamento silencioso e se o reparo/recálculo estiver ausente ou classificado. |
| PPTX | Abrir fixture com múltiplos slides, editar uma caixa de texto, salvar nova cópia e reabrir | `parcial` no caso sintético simples; a rodada registrou título e corpo reabertos | `não executado` | Títulos, corpo, texto editado, contagem e ordem dos slides | Layout, caixas, runs, formas, imagens, geometria, notas, tema e metadados somente se cobertos | Aprovar somente a fatia realmente comparada. A redução a título/corpo ou a remoção de objetos exige `parcial`, mesmo que o arquivo abra. |
| PPTX | Abrir no aplicativo externo uma entrada SiOffice, editar um texto e salvar; reabrir no SiOffice | `parcial` no caso sintético registrado | `não executado` | Texto alterado e elementos não editados | Contagem/ordem, layouts e objetos cobertos | Exigir log de reparo e comparação estrutural. Não declarar preservação de objetos sem comparar a fixture rica. |
| PDF | Abrir PDF multipágina, navegar, salvar cópia somente se o contrato suportar, fechar e reabrir | `parcial` para abertura/exportação na rodada sintética; não houve prova de edição preservável | `não executado` | Número de páginas, renderização, texto de referência e navegação | Tamanho/orientação, metadados, bookmarks e anotações somente se declarados no contrato | Abertura ou exportação não prova edição. Se não houver modelo mutável e round-trip, manter salvar/editar como `não suportado` ou `não executado`, conforme o caso. |
| PDF | Abrir PDF gerado pelo SiOffice no aplicativo externo e exportar/salvar cópia; reabrir a saída | `parcial`; a rodada validou PDF textual e exportação para PDF, sem equivalência visual pixel a pixel | `não executado` | Páginas, texto e renderização comparada na mesma escala | Dimensões, orientação, metadados, bookmarks e anotações cobertos | Registrar diferenças de dimensões e renderização. Não aprovar equivalência visual ou preservação estrutural sem comparação específica. |

### 4.1 Casos comuns obrigatórios

Executar os casos abaixo para cada formato aplicável e repetir em cada aplicativo disponível:

1. Abrir sem alteração e comparar a representação normalizada antes e depois.
2. Editar somente o recurso anunciado.
3. Salvar como nova cópia e confirmar que a fixture original permaneceu intacta.
4. Fechar o aplicativo externo, reabrir a saída no SiOffice e comparar conteúdo, ordem e propriedades cobertas.
5. Reabrir a saída no mesmo aplicativo externo e registrar qualquer reparo ou aviso.
6. Testar destino existente, caminho inválido, somente leitura, falta de permissão e falha de escrita quando o fluxo permitir.
7. Confirmar que não foi criado arquivo parcial após erro.
8. Registrar o caso como `não executado` se a aplicação, a fixture ou a condição necessária não estiver disponível.

## 5. Logs de reparo e comparação

### 5.1 Reparos

Não escrever apenas “abriu normalmente”. Para cada abertura e salvamento, registrar uma das formas abaixo:

- `nenhum reparo/aviso exibido`, com caminho do log ou captura que sustente a observação;
- transcrição literal da mensagem, idioma e momento em que apareceu;
- tipo de reparo: XML/ZIP, fórmula, fonte, objeto, layout, imagem, metadado, anotação ou outro;
- arquivo ou elemento afetado, se o aplicativo informar;
- decisão: `suportado`, `parcial`, `não suportado` ou `bloqueado`.

Um reparo não é sucesso silencioso. Se o aplicativo reparar o arquivo, a operação fica no mínimo `parcial` até que o impacto seja comparado e classificado.

### 5.2 Conteúdo

Comparar, no mínimo, os invariantes que a fixture realmente contém:

- texto literal, acentos, quebras e ordem;
- edição solicitada e conteúdo não editado;
- valores, tipos, fórmulas, resultados calculados e referências em XLSX;
- contagem e ordem de slides, títulos, corpos e textos de objetos em PPTX;
- contagem de páginas, texto de referência, dimensão e orientação em PDF.

A comparação deve ser feita entre a entrada, a saída externa e a reabertura no SiOffice. Quando houver conversão por ODF, guardar também os hashes e os nomes das etapas intermediárias.

### 5.3 Propriedades

Separar conteúdo de propriedades. Marcar cada propriedade como `passou`, `falhou`, `não coberta` ou `não executado`. Não usar igualdade de texto para afirmar preservação de:

- DOCX: runs, estilos, tabelas, cabeçalhos/rodapés, relações, objetos e metadados;
- XLSX: abas, dimensões, formatos de número, estilos, fórmulas, células fora do viewport e metadados;
- PPTX: layouts, caixas, formas, imagens, geometria, ordem, notas, tema e metadados;
- PDF: dimensões, caixas, rotação, metadados, bookmarks e anotações.

Uma propriedade fora do escopo da fixture não pode ser marcada como preservada. Deve ficar `não coberta`.

## 6. Condição explícita de indisponibilidade do ONLYOFFICE

No início da rodada, registrar o comando, caminho, método de instalação ou evidência de indisponibilidade do ONLYOFFICE. Se ele não estiver disponível, registrar a tentativa e executar o GenOffice como fallback da segunda referência, quando possível. As linhas devem identificar `ONLYOFFICE — não executado` e `GenOffice — fallback executado` separadamente; o fallback não pode ser apresentado como execução do ONLYOFFICE.

Não falsificar a execução do ONLYOFFICE. Quando indisponível, o fallback aceito nesta Opção B é GenOffice, com identidade própria e evidência separada. Não substituir a evidência externa por:

- reabertura no WordCraft, GridCraft, DeckCraft ou PdfCraft;
- `cargo test`, `scripts/auditar.sh` ou validação de cabeçalho ZIP/PDF;
- LibreOffice duplicado, quando a linha exigir a segunda referência externa;
- Microsoft Office, que está fora do escopo operacional desta rodada;
- inspeção visual sem operação de abrir, editar, salvar e reabrir.

A indisponibilidade do aplicativo é um fato do ambiente. Ela não deve ser registrada como aprovação, falha do formato ou suporte parcial do SiOffice.

## 7. Fallback GenOffice: uso e limites

GenOffice pode ser usado como fallback documentado e efetivo da segunda referência externa quando o ONLYOFFICE permanecer indisponível. Ele fecha somente as linhas realmente executadas e comparadas no próprio GenOffice, não linhas do ONLYOFFICE.

| Pode fazer | Não pode fazer |
|---|---|
| Registrar uma abertura, edição, salvamento ou reabertura que realmente tenha ocorrido, com versão, arquivo, hash, log e captura. | Substituir ou falsificar a linha `ONLYOFFICE — não executado`. |
| Ajudar a localizar diferenças de conteúdo ou propriedades em OOXML, desde que o aplicativo e a operação estejam identificados. | Promover `parcial` a `suportado` sem os critérios de fixture, round-trip, reparos e comparação. |
| Servir como a segunda referência externa de fallback, com limitações explícitas e linhas separadas. | Ser tratado como prova de compatibilidade do ONLYOFFICE, LibreOffice ou Microsoft Office. |
| Apoiar inspeção manual de DOCX, XLSX e PPTX; PDF só dentro das capacidades reais observadas. | Ser incorporado ao build, ao grafo Cargo, ao instalador ou ao fluxo automático de CI. |

Não copiar código, TypeScript, Electron, assets ou textos do GenOffice. Não adicionar dependência, submódulo ou fixture dele sem auditoria de licença, `LICENSE`/`NOTICE`, origem e autorização própria. O script de importação existente não deve ser usado como atalho, pois a documentação registra que ele pode alterar o histórico e adicionar submódulo.

Se o fallback for usado, adicionar uma linha separada por caso com `aplicativo = GenOffice (fallback)`, registrar a limitação e conservar as linhas do ONLYOFFICE como `não executado`. O fallback pode remover o bloqueio específico de indisponibilidade do ONLYOFFICE somente após execução real, comparação e laudo; não remove outros bloqueios do P0.

## 8. Critérios de aprovação do P0

O P0 pode ser proposto para julgamento somente quando todos os itens abaixo estiverem atendidos:

- há fixture para DOCX, XLSX, PPTX e PDF, com origem/licença e SHA-256 registrados;
- LibreOffice foi executado para os casos exigidos, com versão e logs;
- ONLYOFFICE foi executado para os casos exigidos, com versão e logs; ou, se indisponível e a tentativa estiver registrada, GenOffice foi executado como fallback para os casos exigidos, com versão, logs e linhas separadas;
- cada caso contém a sequência real `abrir → editar → salvar como → reabrir`, ou registra por que a operação de edição/salvamento não pertence ao contrato do PDF;
- cada abertura e salvamento tem reparos/avisos registrados, inclusive a declaração de ausência quando comprovada;
- conteúdo editado, conteúdo não editado e propriedades cobertas foram comparados;
- diferenças, recálculos, perdas, objetos removidos, metadados alterados e limites estão classificados como `parcial` ou `não suportado`, sem perda silenciosa;
- o original permaneceu intacto e não houve saída parcial em falhas de salvamento;
- a matriz não usa `cargo test`, auditoria local ou reabertura no próprio motor como substituto de aplicativo externo;
- o laudo separa execução real, evidência anterior, itens `não executados` e limitações;
- o Carrasco emitiu laudo e o Juiz registrou formalmente `Manter`, `Atualizar` ou `Trocar`.

Enquanto qualquer item obrigatório estiver ausente, o estado do portão é **BLOQUEADO**. O documento não deve ser alterado para simular uma aprovação.

## 9. Referências locais

- `docs/PLANO_DE_FASES.md`
- `docs/ADR/0022-contratos-fase-2-3.md`
- `docs/agentes/fase-2-3/00-sintese.md`
- `docs/agentes/fase-2-3/P0-fase-1-laudo.md`
- `docs/agentes/fase-2-3/P0-qa-libreoffice-2026-12-28.md`
- `docs/agentes/fase-2-3/checklist-qa.md`
- `docs/agentes/fase-2-3/matriz-texto.md`
- `docs/agentes/fase-2-3/matriz-planilhas.md`
- `docs/agentes/fase-2-3/matriz-apresentacao.md`
- `docs/agentes/fase-2-3/matriz-pdf.md`
- `docs/agentes/MANUAL.md`
