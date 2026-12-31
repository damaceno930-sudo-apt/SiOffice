# Fixtures reais com proveniência licenciada — P0 Fase 1

**Fonte:** Apache POI (`https://github.com/apache/poi`)  
**Licença declarada do repositório:** Apache License 2.0  
**Commit fixado:** `66a1e95e8f467db58ff934bae0223f661e66ad0d`  
**Página da licença:** `https://github.com/apache/poi/blob/66a1e95e8f467db58ff934bae0223f661e66ad0d/legal/LICENSE`

## Arquivos importados

| Formato | Caminho no repositório Apache POI | URL raw fixada | Uso P0 |
|---|---|---|---|
| DOCX | `test-data/document/SampleDoc.docx` | `https://raw.githubusercontent.com/apache/poi/66a1e95e8f467db58ff934bae0223f661e66ad0d/test-data/document/SampleDoc.docx` | WordCraft / LibreOffice |
| XLSX | `test-data/spreadsheet/SampleSS.xlsx` | `https://raw.githubusercontent.com/apache/poi/66a1e95e8f467db58ff934bae0223f661e66ad0d/test-data/spreadsheet/SampleSS.xlsx` | GridCraft / LibreOffice |
| PPTX | `test-data/slideshow/SampleShow.pptx` | `https://raw.githubusercontent.com/apache/poi/66a1e95e8f467db58ff934bae0223f661e66ad0d/test-data/slideshow/SampleShow.pptx` | DeckCraft / LibreOffice |
| PDF | `test-data/hmef/quick-contents/quick.pdf` | `https://raw.githubusercontent.com/apache/poi/66a1e95e8f467db58ff934bae0223f661e66ad0d/test-data/hmef/quick-contents/quick.pdf` | PdfCraft / LibreOffice |

Os arquivos foram baixados diretamente das URLs raw fixadas, sem conversão ou alteração, e seus hashes SHA-256 estão em `SHA256SUMS`. A validação local com `file` confirmou os tipos DOCX, XLSX, PPTX e PDF; o PDF foi identificado como versão 1.3 com uma página.

## Nota de conformidade

A licença Apache-2.0 foi copiada do arquivo `legal/LICENSE` do commit fixado para `LICENSE-APACHE-2.0.txt`, e o aviso do projeto foi copiado para `NOTICE-APACHE-POI.txt`. As fixtures permanecem identificadas como arquivos de teste distribuídos no repositório Apache POI, com origem e commit imutáveis registrados. Antes da distribuição final do SiOffice, o inventário de terceiros deve confirmar se algum arquivo de teste contém material incorporado de terceiros com aviso específico; por isso esta importação não, sozinha, fecha o P0.
