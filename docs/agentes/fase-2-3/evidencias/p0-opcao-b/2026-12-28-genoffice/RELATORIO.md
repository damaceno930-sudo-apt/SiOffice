# Relatório de execução — GenOffice fallback

**Data:** 28/12/2026
**Repositório:** `/home/ubuntu/SiOffice`
**Branch:** `fase-1`
**Commit do SiOffice:** `f7f6db7e6633818328bd4d7308d4e8d4c145df7a`
**Ambiente:** Linux ARM64 (`aarch64`), Node `v22.23.4`
**GenOffice:** CLI compilado do commit público `77a0e5fa8fdc05dc1ef3b29012a2d8caabbfb29d`, versão `0.10.0`
**CLI SHA-256:** `f412536d8893c1d78eb3ca8079d7c0cf92843b1e69c93e17e8c2f57e0c4af6cd`
**Sidecar XLSX SHA-256:** `6b9bd3bd9b203db835031352248fa6a5968184a8bdc1fa2a92a92390803e3d2a`

## Método

O GenOffice não foi adicionado ao workspace Cargo, ao build, ao CI ou aos instaladores. O CLI foi compilado fora do repositório, em `/tmp/genoffice-src`, a partir do código público. O sidecar XLSX foi compilado em ARM64 a partir de `apps/sheets/native/xlsx-engine` e usado exclusivamente pela variável `XLSX_SIDECAR_PATH`.

As fixtures foram sintéticas e originais desta rodada, persistidas neste diretório. Não são fixtures licenciadas de terceiros. Os hashes de entradas e saídas estão em `input-sha256.txt` e `all-sha256.txt`; os logs brutos estão em `logs/`.

A sequência executada foi abrir/ler → editar → salvar nova cópia → reabrir/ler novamente no GenOffice. A reabertura posterior pelos adaptadores do SiOffice não foi automatizada nesta rodada; por isso nenhum caso é promovido a `suportado`.

## Matriz executada

| Formato | Operação real | Resultado observado | Estado | Limitação que impede `suportado` |
|---|---|---|---|---|
| DOCX | `replace_blocks` alterou o segundo bloco; saída salva em `outputs/output.docx`; saída reaberta com `docs read --full` | Cabeçalho preservado; texto editado preservado; parágrafo não editado preservado; 3 blocos | `parcial` | Não houve reabertura do output pelo SiOffice nesta rodada; estilos, relações, cabeçalho/rodapé e metadados não foram comparados integralmente |
| XLSX | Célula `B2`: `10 → 12`; fórmula `C2 = B2*2` reaplicada; saída salva em `outputs/output.xlsx`; sidecar recalculou e reabriu | Fórmulas `C2`/`C3` preservadas; resultados `24`/`10`; `B3` permaneceu `5` | `parcial` | Não houve reabertura do output pelo SiOffice; formatos, dimensões, abas fora da faixa e propriedades avançadas não foram cobertos |
| PPTX | `findReplace` alterou o texto do primeiro slide; saída salva em `outputs/output.pptx`; 2 slides reabertos; auditoria geométrica executada | Texto editado preservado; título e tabela preservados; 2 slides; auditoria sem erros/avisos | `parcial` | Não houve reabertura do output pelo SiOffice; tema, notas, imagens, relações e propriedades completas não foram comparados |
| PDF | PDF lido com `pdf read --full`; texto, 1 página, dimensões e metadados observados; conversão PDF → DOCX executada; DOCX convertido reaberto | Texto extraído; 1 página A4; conversão para DOCX sem avisos; saída lida pelo GenOffice | `parcial` | O contrato PDF atual não autoriza afirmar edição preservável nem equivalência visual pixel a pixel; PDF original não foi reaberto pelo SiOffice |

## Evidências principais

- Criação e leitura das entradas: `logs/create-*.json`, `logs/info-*-input.json` e `logs/read-*-input.json`.
- Operações de edição/conversão: `logs/apply-docx.json`, `logs/apply-xlsx.json`, `logs/apply-pptx.json` e `logs/convert-pdf-docx.json`.
- Reabertura pelo GenOffice: `logs/read-docx-output.json`, `logs/read-xlsx-output.json`, `logs/read-pptx-output.json` e `logs/read-pdf-converted-docx.json`.
- Auditoria PPTX: `logs/audit-pptx-output.json`, com `error: 0` e `warning: 0`.
- Entrada original preservada: as entradas estão em `fixtures/`; as saídas estão em `outputs/`.

## Veredito da rodada

**GenOffice fallback: EXECUTADO COM SUCESSO TÉCNICO NO SUBCONJUNTO SINTÉTICO.**

**Classificação normativa:** DOCX, XLSX, PPTX e PDF ficam `parcial`. A execução confirma uma rodada externa real no GenOffice e pode substituir a linha de indisponibilidade do ONLYOFFICE como fallback da Opção B, mas não fecha o P0: ainda faltam fixtures licenciadas/persistidas conforme o escopo final, comparação integral de propriedades, reabertura dos outputs no SiOffice, atualização do laudo do Carrasco e veredito formal do Juiz.
