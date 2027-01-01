# Referência externa secundária e inspeção visual — fixtures licenciadas

**Data:** 01/01/2027  
**Fonte das fixtures:** cópias das fixtures Apache POI licenciadas da rodada `2026-12-31-fixtures-licenciadas`  
**GenOffice:** CLI `0.10.0`, commit `77a0e5fa8fdc05dc1ef3b29012a2d8caabbfb29d`  
**Sidecar XLSX:** `/tmp/genoffice-src/apps/sheets/native/xlsx-engine/target/release/xlsx-sidecar`  
**LibreOffice usado para rasterização:** 24.2.7.2 420(Build:2)  
**ONLYOFFICE:** indisponível nesta máquina; GenOffice é o fallback formal documentado da Opção B.

## Matriz GenOffice executada

| Formato | Leitura inicial | Operação externa | Reabertura GenOffice | Resultado |
|---|---|---|---|---|
| DOCX | `7 blocks`, estilos, cabeçalho/rodapé, seção, campos, notas e propriedades lidos | bloco 1 substituído por texto com marcador `GenOffice licensed secondary reference` | marcador presente no bloco 1; 7 blocos preservados | aprovado nesta cobertura |
| XLSX | 3 abas, faixa usada `A1:D7`, 11 células não vazias, 1 fórmula, formatos, notas e estatísticas lidos | `B2` da aba `Sheet Number 2` alterado para `12-GEN-LIC` | `B2 = 12-GEN-LIC` confirmado pelo GenOffice; `cached_values: true` | aprovado nesta cobertura |
| PPTX | 2 slides, 11 layouts, dimensões 960×720 px, textos, notas e comentários lidos | título do primeiro slide substituído por `Title edited by GenOffice licensed secondary reference` | texto substituído reaberto no output; subtítulo e texto em itálico verde permaneceram | aprovado nesta cobertura |
| PDF | 1 página; texto, título, autor, assunto, palavras-chave, criador e produtor lidos | leitura da camada textual; não há edição PDF preservável disponível no CLI | PDF original reaberto com sucesso | leitura aprovada; edição não afirmada |

Todas as operações DOCX, XLSX e PPTX retornaram `0 failed` e os outputs foram persistidos em `outputs/`. Logs brutos, operações e leituras completas estão em `logs/` e `ops/`.

## Reabertura pelos adaptadores SiOffice

- WordCraft/DOCX: passou; encontrou o marcador textual do GenOffice.
- DeckCraft/PPTX: passou; encontrou o marcador textual do GenOffice.
- PdfCraft/PDF: passou; abriu e carregou a fixture PDF original.
- GridCraft/XLSX: abriu estruturalmente o output, mas o teste não encontrou `12-GEN-LIC` porque a edição foi feita na segunda aba e o adaptador atual do SiOffice expõe somente a primeira aba. O GenOffice confirmou o valor na aba correta. Esta é uma limitação funcional explicitamente registrada, não um veredito de preservação da célula pela UI atual.

## Inspeção visual pixel a pixel

O renderizador `genoffice render` não pôde ser usado porque o clone disponível não contém o aplicativo Electron compilado (`apps/shell/out/main/index.js`). A limitação foi registrada nos logs de renderização; não foi convertida em falso sucesso.

Como alternativa executável e reprodutível, entradas e outputs GenOffice foram convertidos pelo LibreOffice para PDF e rasterizados pelo Poppler a 144 DPI. As métricas estão em `visual-metrics.md` e `visual-metrics.json`; as montagens lado a lado e máscaras de diferença estão em `visual/montagens/`.

Resultados por página:

- DOCX: 2 páginas em ambos os lados; página 1 teve `0,16%` de pixels alterados, coerente com o parágrafo editado; página 2 teve `0,00%`.
- XLSX: 2 páginas em ambos os lados; página 1 teve `0,00%`; página 2 teve `0,04%`, coerente com a alteração de B2; estilo amarelo/azul permaneceu visualmente presente.
- PPTX: 2 slides em ambos os lados; slide 1 teve `3,27%` de pixels alterados, localizado no título; slide 2 teve `0,00%`; subtítulo, cor verde e itálico permaneceram visíveis.
- PDF: 1 página em ambos os lados; exportação LibreOffice teve `0,18%` de pixels alterados, sem alteração textual ou perda de página; a diferença é compatível com regravação/renderização de fonte e metadados.

A inspeção visual humana das montagens confirmou ausência de páginas faltantes, cortes, áreas ilegíveis ou deslocamentos generalizados. As diferenças observadas estão localizadas nas edições ou na reexportação PDF.

## Veredito da referência secundária

**GenOffice: aprovado tecnicamente no subconjunto coberto das fixtures licenciadas; PDF aprovado para leitura, sem afirmação de edição.**

**Inspeção visual: aprovada com diferenças localizadas e documentadas.** As dimensões e quantidades de páginas foram preservadas em todos os pares renderizados; as páginas sem edição tiveram diferença pixel a pixel zero nos pares DOCX, XLSX e PPTX.

Esta rodada avança o P0, mas não o fecha. Permanecem: a limitação de renderização nativa do GenOffice por ausência do Electron compilado, a limitação atual do GridCraft para abas além da primeira, a ausência de edição PDF no GenOffice, o laudo formal do Carrasco e o veredito formal do Juiz. Nenhum instalador foi gerado.
