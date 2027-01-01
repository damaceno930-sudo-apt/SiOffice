# Inspeção visual pixel a pixel

Rasterização a 144 DPI com Poppler após conversão pelo LibreOffice. `changed_ratio` mede pixels com qualquer canal diferente e `strong_changed_ratio` mede pixels com delta de canal ≥ 32.

| Formato | Página | Páginas/dimensões compatíveis | Pixels alterados | Razão alterada | Razão forte | MAE |
|---|---:|---|---:|---:|---:|---:|
| DOCX | 1 | sim | 3,139 / 2,005,644 | 0.0016 | 0.0013 | 0.2361 |
| DOCX | 2 | sim | 0 / 2,005,644 | 0.0000 | 0.0000 | 0.0000 |
| XLSX | 1 | sim | 0 / 2,005,644 | 0.0000 | 0.0000 | 0.0000 |
| XLSX | 2 | sim | 809 / 2,005,644 | 0.0004 | 0.0003 | 0.0604 |
| PPTX | 1 | sim | 50,858 / 1,555,200 | 0.0327 | 0.0309 | 7.1110 |
| PPTX | 2 | sim | 0 / 1,555,200 | 0.0000 | 0.0000 | 0.0000 |
| PDF | 1 | sim | 3,603 / 2,003,960 | 0.0018 | 0.0015 | 0.2330 |

## Critério de inspeção

As montagens lado a lado e máscaras de diferença estão em `visual/montagens/`. A igualdade de pixels não é esperada quando o conteúdo foi editado; foram avaliadas dimensões, quantidade de páginas e legibilidade, além das métricas.
