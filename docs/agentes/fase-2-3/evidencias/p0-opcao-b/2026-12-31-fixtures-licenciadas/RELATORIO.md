# Rodada licenciada P0 — Apache POI + LibreOffice + SiOffice

**Data:** 31/12/2026  
**Fonte das fixtures:** Apache POI, commit `66a1e95e8f467db58ff934bae0223f661e66ad0d`  
**LibreOffice:** 24.2.7.2 420(Build:2)  
**Licença registrada:** Apache License 2.0, com cópias em `LICENSE-APACHE-2.0.txt` e `NOTICE-APACHE-POI.txt`

## Fixtures importadas

Foram importadas quatro fixtures reais do repositório oficial Apache POI: `SampleDoc.docx`, `SampleSS.xlsx`, `SampleShow.pptx` e `quick.pdf`. As URLs raw, o commit, a licença, o aviso, os tipos reconhecidos e os hashes estão registrados em `PROVENIENCIA.md`, `SHA256SUMS` e `all-sha256.txt`.

`file` identificou DOCX como Microsoft Word 2007+, XLSX como Microsoft Excel 2007+, PPTX como Microsoft PowerPoint 2007+ e PDF como PDF 1.3 com uma página. `unzip -t` passou nos três contêineres OOXML. O hash SHA-256 foi conferido com `sha256sum -c`.

## Operações executadas

| Formato | Entrada | Operações reais | Saída |
|---|---|---|---|
| DOCX | `inputs/fixture-apache-poi.docx` | abrir via UNO; inserir `SiOffice-LO-LIC`; salvar DOCX; converter DOCX → ODT → DOCX | `outputs/edited/licensed-edited.docx` e `outputs/roundtrip/docx-odt/licensed-edited.docx` |
| XLSX | `inputs/fixture-apache-poi.xlsx` | abrir via UNO; alterar `B2` para `12-LO-LIC`; salvar XLSX; converter XLSX → ODS → XLSX | `outputs/edited/licensed-edited.xlsx` e `outputs/roundtrip/xlsx-ods/licensed-edited.xlsx` |
| PPTX | `inputs/fixture-apache-poi.pptx` | abrir via UNO; acrescentar `LO-P0-LIC` ao primeiro texto; salvar PPTX; converter PPTX → ODP → PPTX | `outputs/edited/licensed-edited.pptx` e `outputs/roundtrip/pptx-odp/licensed-edited.pptx` |
| PDF | `inputs/fixture-apache-poi.pdf` | abrir via Draw/UNO; exportar novamente como PDF; validar com `pdfinfo` | `outputs/edited/licensed-exported.pdf` |

## Comparações efetivamente executadas

As comparações não inferem preservação: procuram os marcadores introduzidos pela operação real e validam que permanecem nas saídas. Resultado: `1` ocorrência do marcador na saída editada e `1` ocorrência na saída round-trip para DOCX, XLSX e PPTX. O PDF exportado foi carregado por PdfCraft e `pdfinfo` confirmou 1 página, PDF 1.7, não criptografado, sem JavaScript e sem suspeitas.

A comparação abrangente de conteúdo e propriedades está em `COMPARACOES-ABRANGENTES.md`, com dados estruturados em `comparacoes.json`. Ela cobre membros ZIP, hashes por parte, XML normalizado, texto semântico, propriedades core/app, relações, mídia, estilos, temas, dimensões, fórmulas, notas e métricas de estrutura nos formatos OOXML; para PDF, cobre propriedades do `pdfinfo`, texto extraído, fontes e páginas. As diferenças observadas foram registradas, incluindo a remoção/adição de partes internas pelo LibreOffice e alterações esperadas de metadados.

A reabertura pelos quatro adaptadores reais passou em harness temporário, removido após a execução e com os fontes restaurados: WordCraft/DOCX, GridCraft/XLSX, DeckCraft/PPTX e PdfCraft/PDF — **4 passed; 0 failed**. O log está em `logs/sioffice-adapter-reopen.log`.

## Veredito operacional da rodada

**Aprovada operacionalmente para abrir, editar/salvar quando aplicável, exportar, executar round-trip LibreOffice e reabrir pelos quatro adaptadores nas quatro fixtures licenciadas selecionadas.**

Este é um veredito da rodada, não o fechamento do Portão P0. A comparação abrangente foi executada dentro dos elementos efetivamente presentes e extraíveis, mas não substitui inspeção visual pixel a pixel nem a segunda referência externa sobre estas mesmas fixtures. Também continua pendente o laudo formal do Carrasco e o veredito formal do Juiz. A ressalva de terceiros incorporados aos arquivos de teste permanece documentada em `PROVENIENCIA.md`.

Nenhum instalador foi gerado.
