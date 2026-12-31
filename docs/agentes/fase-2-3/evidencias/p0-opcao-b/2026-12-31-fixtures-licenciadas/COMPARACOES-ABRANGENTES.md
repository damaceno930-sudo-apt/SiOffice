# Comparações abrangentes — fixtures licenciadas P0

**Gerado:** 31/12/2026

Este relatório compara efetivamente entrada → saída editada e saída editada → round-trip, sem tratar igualdade de hash como prova de preservação semântica. Para OOXML foram analisados membros ZIP, hashes por parte, XML canônico com atributos `rsid` removidos, texto semântico, propriedades core/app, relações, mídia, estilos, temas e métricas de estrutura. Para PDF foram analisados `pdfinfo`, texto extraído, fontes e propriedades principais.

## Matriz de resultados

| Comparação | Partes alteradas | Texto alterado | Propriedades alteradas | Marcador preservado |
|---|---:|---:|---:|---|
| DOCX: entrada → edição LibreOffice | 13 | sim | sim | sim |
| DOCX: edição → round-trip ODT | 9 | não | sim | sim |
| XLSX: entrada → edição LibreOffice | 12 | sim | sim | sim |
| XLSX: edição → round-trip ODS | 7 | não | não | sim |
| PPTX: entrada → edição LibreOffice | 43 | sim | sim | sim |
| PPTX: edição → round-trip ODP | 54 | sim | sim | sim |
| PDF: entrada → exportação LibreOffice | — | não | sim | — |

## Detalhamento por formato

### DOCX: entrada → edição LibreOffice

- Entrada: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/inputs/fixture-apache-poi.docx`
- Saída: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/outputs/edited/licensed-edited.docx`
- Membros ZIP: 14 → 14; adicionados: `docProps/custom.xml`; removidos: `word/webSettings.xml`.
- Partes com bytes diferentes: **13**; partes XML diferentes após normalização: **8**.
- Propriedades core/app alteradas: **sim**.
- Texto semântico alterado: **sim**; delta de itens textuais: **0**.
- Métricas de estrutura (delta saída − entrada): `{'hyperlink': 0, 'p': 0, 'sectPr': 0, 'tbl': 0, 'drawing': 0, 't': 0, 'tc': 0, 'tr': 0}`.
- Relações: 3 arquivos de relações na entrada e 3 na saída; mídia: 0 → 0.
- Marcador `SiOffice-LO-LIC` na saída: **preservado**.

### DOCX: edição → round-trip ODT

- Entrada: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/outputs/edited/licensed-edited.docx`
- Saída: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/outputs/roundtrip/docx-odt/licensed-edited.docx`
- Membros ZIP: 14 → 11; adicionados: `nenhum`; removidos: `customXml/_rels/item1.xml.rels, customXml/item1.xml, customXml/itemProps1.xml`.
- Partes com bytes diferentes: **9**; partes XML diferentes após normalização: **7**.
- Propriedades core/app alteradas: **sim**.
- Texto semântico alterado: **não**; delta de itens textuais: **0**.
- Métricas de estrutura (delta saída − entrada): `{'hyperlink': 0, 'p': 0, 'sectPr': 0, 'tbl': 0, 'drawing': 0, 't': 0, 'tc': 0, 'tr': 0}`.
- Relações: 3 arquivos de relações na entrada e 2 na saída; mídia: 0 → 0.
- Marcador `SiOffice-LO-LIC` na saída: **preservado**.

### XLSX: entrada → edição LibreOffice

- Entrada: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/inputs/fixture-apache-poi.xlsx`
- Saída: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/outputs/edited/licensed-edited.xlsx`
- Membros ZIP: 13 → 13; adicionados: `docProps/custom.xml`; removidos: `xl/calcChain.xml`.
- Partes com bytes diferentes: **12**; partes XML diferentes após normalização: **10**.
- Propriedades core/app alteradas: **sim**.
- Texto semântico alterado: **sim**; delta de itens textuais: **0**.
- Métricas de estrutura (delta saída − entrada): `{'sheet': 0, 'v': 0, 'drawing': 0, 'row': 0, 'dimension': 0, 'f': 0, 'c': -1, 'mergeCell': 0}`.
- Relações: 2 arquivos de relações na entrada e 2 na saída; mídia: 0 → 0.
- Marcador `12-LO-LIC` na saída: **preservado**.

### XLSX: edição → round-trip ODS

- Entrada: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/outputs/edited/licensed-edited.xlsx`
- Saída: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/outputs/roundtrip/xlsx-ods/licensed-edited.xlsx`
- Membros ZIP: 13 → 13; adicionados: `nenhum`; removidos: `nenhum`.
- Partes com bytes diferentes: **7**; partes XML diferentes após normalização: **6**.
- Propriedades core/app alteradas: **não**.
- Texto semântico alterado: **não**; delta de itens textuais: **0**.
- Métricas de estrutura (delta saída − entrada): `{'sheet': 0, 'v': 0, 'drawing': 0, 'row': 4, 'dimension': 0, 'f': 0, 'c': 0, 'mergeCell': 0}`.
- Relações: 2 arquivos de relações na entrada e 2 na saída; mídia: 0 → 0.
- Marcador `12-LO-LIC` na saída: **preservado**.

### PPTX: entrada → edição LibreOffice

- Entrada: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/inputs/fixture-apache-poi.pptx`
- Saída: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/outputs/edited/licensed-edited.pptx`
- Membros ZIP: 46 → 74; adicionados: `docProps/custom.xml, ppt/slideMasters/_rels/slideMaster10.xml.rels, ppt/slideMasters/_rels/slideMaster11.xml.rels, ppt/slideMasters/_rels/slideMaster2.xml.rels, ppt/slideMasters/_rels/slideMaster3.xml.rels, ppt/slideMasters/_rels/slideMaster4.xml.rels, ppt/slideMasters/_rels/slideMaster5.xml.rels, ppt/slideMasters/_rels/slideMaster6.xml.rels, ppt/slideMasters/_rels/slideMaster7.xml.rels, ppt/slideMasters/_rels/slideMaster8.xml.rels, ppt/slideMasters/_rels/slideMaster9.xml.rels, ppt/slideMasters/slideMaster10.xml, ppt/slideMasters/slideMaster11.xml, ppt/slideMasters/slideMaster2.xml, ppt/slideMasters/slideMaster3.xml, ppt/slideMasters/slideMaster4.xml, ppt/slideMasters/slideMaster5.xml, ppt/slideMasters/slideMaster6.xml, ppt/slideMasters/slideMaster7.xml, ppt/slideMasters/slideMaster8.xml, ppt/slideMasters/slideMaster9.xml, ppt/theme/theme10.xml, ppt/theme/theme11.xml, ppt/theme/theme12.xml, ppt/theme/theme3.xml, ppt/theme/theme4.xml, ppt/theme/theme5.xml, ppt/theme/theme6.xml, ppt/theme/theme7.xml, ppt/theme/theme8.xml, ppt/theme/theme9.xml`; removidos: `docProps/thumbnail.jpeg, ppt/tableStyles.xml, ppt/viewProps.xml`.
- Partes com bytes diferentes: **43**; partes XML diferentes após normalização: **24**.
- Propriedades core/app alteradas: **sim**.
- Texto semântico alterado: **sim**; delta de itens textuais: **38**.
- Métricas de estrutura (delta saída − entrada): `{'txBody': 36, 'pic': 0, 'tbl': 0, 'sld': 0, 'sp': 36, 't': 48, 'graphicFrame': 0, 'notes': 0}`.
- Relações: 19 arquivos de relações na entrada e 29 na saída; mídia: 0 → 0.
- Marcador `LO-P0-LIC` na saída: **preservado**.

### PPTX: edição → round-trip ODP

- Entrada: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/outputs/edited/licensed-edited.pptx`
- Saída: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/outputs/roundtrip/pptx-odp/licensed-edited.pptx`
- Membros ZIP: 74 → 62; adicionados: `nenhum`; removidos: `ppt/slideLayouts/_rels/slideLayout10.xml.rels, ppt/slideLayouts/_rels/slideLayout11.xml.rels, ppt/slideLayouts/_rels/slideLayout6.xml.rels, ppt/slideLayouts/_rels/slideLayout7.xml.rels, ppt/slideLayouts/_rels/slideLayout8.xml.rels, ppt/slideLayouts/_rels/slideLayout9.xml.rels, ppt/slideLayouts/slideLayout10.xml, ppt/slideLayouts/slideLayout11.xml, ppt/slideLayouts/slideLayout6.xml, ppt/slideLayouts/slideLayout7.xml, ppt/slideLayouts/slideLayout8.xml, ppt/slideLayouts/slideLayout9.xml`.
- Partes com bytes diferentes: **54**; partes XML diferentes após normalização: **36**.
- Propriedades core/app alteradas: **sim**.
- Texto semântico alterado: **sim**; delta de itens textuais: **-49**.
- Métricas de estrutura (delta saída − entrada): `{'txBody': -33, 'pic': 0, 'tbl': 0, 'sld': 0, 'sp': -33, 't': -55, 'graphicFrame': 0, 'notes': 0}`.
- Relações: 29 arquivos de relações na entrada e 23 na saída; mídia: 0 → 0.
- Marcador `LO-P0-LIC` na saída: **preservado**.

### PDF: entrada → exportação LibreOffice

- Entrada: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/inputs/fixture-apache-poi.pdf`
- Saída: `docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-31-fixtures-licenciadas/outputs/edited/licensed-exported.pdf`
- Páginas: **1 → 1**; tamanho: `595 x 842 pts (A4) → 594.992 x 841.975 pts (A4)`.
- Texto extraído alterado: **não**; delta de caracteres: **0**.
- Propriedades alteradas: `{'Page size': ['595 x 842 pts (A4)', '594.992 x 841.975 pts (A4)'], 'PDF version': ['1.3', '1.7'], 'Producer': ['OpenOffice.org 1.1.4', 'LibreOffice 24.2'], 'Creator': ['Writer', 'Draw']}`.
- Fontes alteradas: **sim**; páginas iguais: **sim**.

## Veredito técnico das comparações

**Aprovado com diferenças documentadas:** as operações reais do LibreOffice produziram alterações esperadas de conteúdo, propriedades e partes internas; os marcadores inseridos foram preservados nos round-trips de DOCX, XLSX e PPTX, e o PDF manteve uma página válida. Diferenças de metadados, relações e XML são registradas como efeitos observados, não ocultadas.

Estas comparações são abrangentes dentro do que foi efetivamente extraído, mas não equivalem a uma prova de igualdade integral de todos os recursos Office. Permanecem fora deste relatório a inspeção visual pixel a pixel e a segunda referência externa sobre as mesmas fixtures. O Portão P0 continua aberto até o laudo do Carrasco e o veredito formal do Juiz.
