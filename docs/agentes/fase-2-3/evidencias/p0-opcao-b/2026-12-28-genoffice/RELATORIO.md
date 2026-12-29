# Relatório de execução — GenOffice fallback

**Data:** 28/12/2026
**Repositório:** `/home/ubuntu/SiOffice`
**Branch:** `fase-1`
**Commit do SiOffice na formalização da Opção B:** `f7f6db7e6633818328bd4d7308d4e8d4c145df7a`
**Ambiente:** Linux ARM64 (`aarch64`), Node `v22.23.4`
**GenOffice:** CLI compilado do commit público `77a0e5fa8fdc05dc1ef3b29012a2d8caabbfb29d`, versão `0.10.0`
**CLI SHA-256:** `f412536d8893c1d78eb3ca8079d7c0cf92843b1e69c93e17e8c2f57e0c4af6cd`
**Sidecar XLSX SHA-256:** `6b9bd3bd9b203db835031352248fa6a5968184a8bdc1fa2a92a92390803e3d2a`

## Método

O GenOffice não foi adicionado ao workspace Cargo, ao build, ao CI ou aos instaladores. O CLI foi compilado fora do repositório, em `/tmp/genoffice-src`, a partir do código público. O sidecar XLSX foi compilado em ARM64 a partir de `apps/sheets/native/xlsx-engine` e usado exclusivamente pela variável `XLSX_SIDECAR_PATH`.

As fixtures foram sintéticas e originais desta rodada, persistidas neste diretório. Não são fixtures licenciadas de terceiros. Os hashes de entradas e saídas estão em `input-sha256.txt` e `all-sha256.txt`; os logs brutos estão em `logs/`.

A sequência externa foi abrir/ler → editar → salvar nova cópia → reabrir/ler novamente no GenOffice. Em seguida, os outputs foram reabertos pelos adaptadores reais do SiOffice: WordCraft (`texto.rs`), GridCraft (`planilha.rs`), DeckCraft (`apresentacao.rs`) e PdfCraft (`pdf.rs`). O harness foi temporário, restaurado imediatamente ao conteúdo do `HEAD` e não entrou como alteração de fonte.

## Matriz executada

| Formato | Operação real | Reabertura pelo adaptador SiOffice | Estado | Limitação observada |
|---|---|---|---|---|
| DOCX | `replace_blocks` alterou o segundo bloco; saída salva em `outputs/output.docx`; saída reaberta com `docs read --full` | WordCraft encontrou `Texto editado pelo GenOffice` e `Parágrafo não editado`; texto do corpo com 168 caracteres | `parcial` | Estilos, relações, cabeçalho/rodapé e metadados não foram comparados integralmente; fixtures ainda são sintéticas |
| XLSX | `B2: 10 → 12`; fórmula `C2 = B2*2`; saída salva em `outputs/output.xlsx`; sidecar recalculou e reabriu | GridCraft encontrou `B2 = 12`, fórmula `C2 =B2*2`, valor recalculado `24` e `fora = 0` | `parcial` | Formatos, dimensões, abas fora da faixa e propriedades avançadas não foram cobertos; fixtures ainda são sintéticas |
| PPTX | `findReplace` alterou o primeiro slide; saída salva em `outputs/output.pptx`; 2 slides reabertos; auditoria geométrica sem erros/avisos | DeckCraft preservou a tabela como `ShapeKind::Table`; SiOffice extraiu `Item`, `Valor`, `A | 10` e `B | 5` para o corpo do segundo slide; exportação e nova reabertura preservaram esses textos | `parcial` | Tema, notas, imagens, relações e propriedades completas não foram comparados; fixtures ainda são sintéticas |
| PDF | PDF lido com `pdf read --full`; conversão PDF → DOCX executada; `output-from-pdf.docx` persistido | PdfCraft rejeitou corretamente `output-from-pdf.docx` como não-PDF; a fixture `input.pdf` carregou com 1 página e 1539 bytes | `parcial` | Não houve output PDF GenOffice nesta rodada; não foi afirmada edição preservável nem equivalência visual pixel a pixel |

## Evidências principais

- Criação e leitura das entradas: `logs/create-*.json`, `logs/info-*-input.json` e `logs/read-*-input.json`.
- Operações de edição/conversão: `logs/apply-docx.json`, `logs/apply-xlsx.json`, `logs/apply-pptx.json` e `logs/convert-pdf-docx.json`.
- Reabertura pelo GenOffice: `logs/read-docx-output.json`, `logs/read-xlsx-output.json`, `logs/read-pptx-output.json` e `logs/read-pdf-converted-docx.json`.
- Reabertura pelos adaptadores SiOffice: `logs/sioffice-adapter-reopen-final.txt`.
- Auditoria PPTX: `logs/audit-pptx-output.json`, com `error: 0` e `warning: 0`.
- Entrada original preservada: as entradas estão em `fixtures/`; as saídas estão em `outputs/`.

## Veredito da rodada

**GenOffice fallback: EXECUTADO COM SUCESSO TÉCNICO PARCIAL NO SUBCONJUNTO SINTÉTICO.**

DOCX, XLSX, PPTX e PDF passaram as verificações específicas de reabertura pelos adaptadores correspondentes no subconjunto coberto. No PPTX, a correção foi feita no adaptador SiOffice: o DeckCraft já preservava a tabela como estrutura nativa, e o SiOffice passou a extrair o texto das células e validar o round-trip. Todos os casos permanecem `parcial` por cobertura limitada e fixtures sintéticas; a rodada confirma uma referência externa real para o fallback da Opção B, mas não fecha o P0.

Continuam pendentes fixtures licenciadas/persistidas conforme o escopo final, comparação integral de propriedades, ampliação da cobertura PPTX, laudo do Carrasco e veredito formal do Juiz.
