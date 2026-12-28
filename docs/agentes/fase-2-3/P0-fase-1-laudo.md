# Laudo do Portão P0 — Fase 1

**Data:** 28/12/2026
**Repositório:** `damaceno930-sudo-apt/SiOffice`
**Branch:** `fase-1`
**HEAD:** `a22dc1e feat: preservar modelo de pdf no SiPDF`
**Veredito:** **BLOQUEADO — não é possível emitir `Manter` nesta máquina**

## Critério do P0

O plano exige, antes da Fase 2, evidência de ida e volta dos formatos principais no Microsoft Office e no LibreOffice, com versões, arquivos usados, operações e eventuais mensagens de reparo, além do veredito formal do Juiz.

## Evidências executadas nesta rodada

| Verificação | Resultado | Evidência |
|---|---|---|
| `./scripts/auditar.sh` | APROVADO | Formatação, clippy, testes do workspace e versão única do egui: 0 falhas |
| LibreOffice | DISPONÍVEL | `LibreOffice 24.2.7.2 420(Build:2)` |
| Microsoft Office | NÃO DISPONÍVEL | `winword`, `microsoft365` e `office` ausentes |
| Fixtures sintéticas DOCX/XLSX/PPTX/PDF | EXECUTADAS TEMPORARIAMENTE | Geradas pelos motores fixados do SiOffice em `/tmp/sioffice-qa`; evidência detalhada em `P0-qa-libreoffice-2026-12-28.md` |
| Ida e volta no Microsoft Office | NÃO EXECUTADA | Ambiente sem Microsoft Office |
| Ida e volta no LibreOffice | EXECUTADA PARCIALMENTE | DOCX, XLSX e PPTX passaram por ODF e retornaram a OOXML; PDF foi aberto/exportado; XLSX revelou lacuna de recálculo registrada no relatório |
| Veredito do Juiz | PENDENTE | Não há sentença formal `Manter`, `Atualizar` ou `Trocar` registrada para a Fase 1 |

## O que foi comprovado

- O workspace compila e passa o portão automatizado local.
- Os testes existentes cobrem fatias internas de geração, leitura, reabertura ou renderização pelos próprios motores.
- Esses testes não substituem a abertura e o salvamento em aplicativos externos.
- A rodada de 28/12/2026 gerou fixtures sintéticas pelos motores do SiOffice, executou conversões headless no LibreOffice 24.2.7.2 e reabriu os resultados com os adaptadores WordCraft, GridCraft e DeckCraft.
- DOCX e PPTX preservaram o conteúdo textual coberto; XLSX preservou os valores e teve a fórmula recalculada pelo LibreOffice, revelando que a exportação inicial do SiOffice precisa recalcular antes de declarar o resultado preservado.

## O que permanece pendente

1. Gerar ou reunir fixtures reais licenciadas para DOCX, XLSX, PPTX e PDF/ODF conforme o escopo efetivo.
2. Ampliar a rodada do LibreOffice 24.2.7.2 com fixtures persistidas/licenciadas e operações abrir → editar → salvar → reabrir, registrando arquivos, operações e avisos; a rodada sintética inicial já está documentada.
3. Executar o mesmo corpus no Microsoft Office em uma máquina Windows/ambiente autorizado, registrando versão, reparos e resultado.
4. Comparar conteúdo e propriedades cobertas pelo escopo, sem declarar preservação não testada.
5. Registrar o laudo do Carrasco e a sentença formal do Juiz.

## Decisão operacional

O P0 **não deve ser marcado como concluído**. A Fase 2 permanece bloqueada pelo plano até que a evidência externa seja produzida e o Juiz emita um veredito. Nenhum código de Fase 2/3 foi alterado por este laudo, e nenhum commit ou push foi feito nesta rodada.
