# Laudo do Portão P0 — Fase 1

**Data:** 28/12/2026
**Repositório:** `damaceno930-sudo-apt/SiOffice`
**Branch:** `fase-1`
**HEAD:** `f7f6db7 docs: formalizar opcao B e fallback GenOffice`
**Veredito:** **BLOQUEADO — não é possível emitir `Manter` nesta máquina**

## Critério do P0

O plano exige, antes da Fase 2, evidência de ida e volta dos formatos principais no LibreOffice e no ONLYOFFICE. Se o ONLYOFFICE permanecer indisponível após tentativa registrada, a Opção B aceita o GenOffice como fallback da segunda referência, sempre com execução real, identidade própria, versões, arquivos usados, operações e eventuais mensagens de reparo, além do veredito formal do Juiz.

## Evidências executadas nesta rodada

| Verificação | Resultado | Evidência |
|---|---|---|
| `./scripts/auditar.sh` | APROVADO | Formatação, clippy, testes do workspace e versão única do egui: 0 falhas |
| LibreOffice | DISPONÍVEL | `LibreOffice 24.2.7.2 420(Build:2)` |
| ONLYOFFICE | NÃO EXECUTADO | Tentativa de instalação ARM64 interrompida por erro de leitura do servidor; resíduos removidos e indisponibilidade registrada |
| GenOffice | EXECUTADO PARCIALMENTE | CLI `0.10.0` compilado em ARM64; DOCX/XLSX/PPTX/PDF executados com entradas e saídas persistidas; relatório em `evidencias/p0-opcao-b/2026-12-28-genoffice/RELATORIO.md` |
| Fixtures sintéticas DOCX/XLSX/PPTX/PDF | EXECUTADAS TEMPORARIAMENTE | Geradas pelos motores fixados do SiOffice em `/tmp/sioffice-qa`; evidência detalhada em `P0-qa-libreoffice-2026-12-28.md` |
| Ida e volta no LibreOffice | EXECUTADA PARCIALMENTE | DOCX, XLSX e PPTX passaram por ODF e retornaram a OOXML; PDF foi aberto/exportado; XLSX revelou lacuna de recálculo registrada no relatório |
| Ida e volta no GenOffice fallback | EXECUTADA PARCIALMENTE | DOCX, XLSX, PPTX e PDF foram lidos/editados ou convertidos e reabertos pelo GenOffice; a reabertura posterior no SiOffice ainda não foi automatizada |
| Veredito do Juiz | PENDENTE | Não há sentença formal `Manter`, `Atualizar` ou `Trocar` registrada para a Fase 1 |

## O que foi comprovado

- O workspace compila e passa o portão automatizado local.
- Os testes existentes cobrem fatias internas de geração, leitura, reabertura ou renderização pelos próprios motores.
- Esses testes não substituem a abertura e o salvamento em aplicativos externos.
- A rodada de 28/12/2026 gerou fixtures sintéticas pelos motores do SiOffice, executou conversões headless no LibreOffice 24.2.7.2 e reabriu os resultados com os adaptadores WordCraft, GridCraft e DeckCraft.
- DOCX e PPTX preservaram o conteúdo textual coberto; XLSX preservou os valores e teve a fórmula recalculada pelo LibreOffice. A lacuna de recálculo descoberta foi corrigida no commit `36178bb`, com teste que verifica o resultado `15` antes da exportação.
- O catálogo pt-BR e sua integração inicial ao shell foram adicionados nos commits `20beca9` e `3efdcae`; os recursos sem serviço comprovado continuam desabilitados.
- A rodada GenOffice de 28/12/2026 executou uma matriz externa real no CLI `0.10.0` em ARM64: DOCX preservou o parágrafo não editado e a alteração textual; XLSX preservou fórmulas e recalculou `C2` para `24`; PPTX preservou dois slides e passou auditoria geométrica; PDF foi lido e convertido para DOCX sem avisos. Todos os casos foram classificados como `parcial`, conforme o relatório da rodada.

## O que permanece pendente

1. **Aberto:** gerar ou reunir fixtures reais licenciadas para DOCX, XLSX, PPTX e PDF/ODF conforme o escopo efetivo.
2. **Aberto:** ampliar a rodada do LibreOffice 24.2.7.2 com fixtures persistidas/licenciadas e operações abrir → editar → salvar → reabrir, registrando arquivos, operações e avisos; a rodada sintética inicial já está documentada.
3. **Aberto:** reabrir os outputs GenOffice pelos adaptadores do SiOffice e repetir a execução com fixtures persistidas/licenciadas conforme o escopo final; a rodada sintética fallback já foi executada.
4. **Aberto:** ampliar a comparação de conteúdo e propriedades cobertas, sem declarar preservação não testada.
5. **Aberto:** registrar o laudo do Carrasco e a sentença formal do Juiz.

## Decisão operacional

O P0 **não deve ser marcado como concluído**. A Fase 2 permanece bloqueada pelo plano até que as pendências acima sejam tratadas e o Juiz emita um veredito. O Microsoft Office está fora do escopo desta decisão; a execução GenOffice cumpriu a referência externa fallback apenas no subconjunto sintético documentado. A preparação técnica continuou em commits locais, sem push; este laudo é uma observação explícita do que permanece em aberto.
