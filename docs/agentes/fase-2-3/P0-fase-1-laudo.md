# Laudo do Portão P0 — Fase 1

**Data:** 28/12/2026
**Repositório:** `damaceno930-sudo-apt/SiOffice`
**Branch:** `fase-1`
**HEAD de referência da formalização:** `f7f6db7 docs: formalizar opcao B e fallback GenOffice`
**Veredito:** **BLOQUEADO — não é possível emitir `Manter` nesta máquina**

## Critério do P0

O plano exige, antes da Fase 2, evidência de ida e volta dos formatos principais no LibreOffice e no ONLYOFFICE. Se o ONLYOFFICE permanecer indisponível após tentativa registrada, a Opção B aceita o GenOffice como fallback da segunda referência, sempre com execução real, identidade própria, versões, arquivos usados, operações e eventuais mensagens de reparo, além do veredito formal do Juiz.

## Evidências executadas nesta rodada

| Verificação | Resultado | Evidência |
|---|---|---|
| `./scripts/auditar.sh` | APROVADO na rodada anterior | Formatação, clippy, testes do workspace e versão única do egui: 0 falhas |
| LibreOffice | DISPONÍVEL | `LibreOffice 24.2.7.2 420(Build:2)` |
| ONLYOFFICE | NÃO EXECUTADO | Tentativa de instalação ARM64 interrompida por erro de leitura do servidor; resíduos removidos e indisponibilidade registrada |
| GenOffice | EXECUTADO PARCIALMENTE | CLI `0.10.0` compilado em ARM64; DOCX/XLSX/PPTX/PDF executados com entradas e saídas persistidas; relatório em `evidencias/p0-opcao-b/2026-12-28-genoffice/RELATORIO.md` |
| Fixtures sintéticas DOCX/XLSX/PPTX/PDF | EXECUTADAS TEMPORARIAMENTE | Geradas pelos motores fixados do SiOffice e persistidas na evidência GenOffice desta rodada |
| Ida e volta no LibreOffice | EXECUTADA PARCIALMENTE | DOCX, XLSX e PPTX passaram por ODF e retornaram a OOXML; PDF foi aberto/exportado; XLSX revelou lacuna de recálculo registrada no relatório |
| Reabertura dos outputs GenOffice no SiOffice | EXECUTADA COM SUCESSO NO SUBCONJUNTO COBERTO | WordCraft: DOCX aprovado; GridCraft: XLSX aprovado; PdfCraft: fixture PDF aprovada e DOCX convertido rejeitado; DeckCraft/SiOffice: 2 slides e textos da tabela preservados após round-trip |
| Veredito do Juiz | PENDENTE | Não há sentença formal `Manter`, `Atualizar` ou `Trocar` registrada para a Fase 1 |

## O que foi comprovado

- O workspace compila e passa o portão automatizado local na rodada registrada anteriormente.
- Os testes existentes cobrem fatias internas de geração, leitura, reabertura ou renderização pelos próprios motores.
- Esses testes não substituem a abertura e o salvamento em aplicativos externos.
- A rodada GenOffice de 28/12/2026 executou uma matriz externa real no CLI `0.10.0` em ARM64.
- A reabertura posterior pelos adaptadores reais confirmou DOCX no WordCraft, XLSX no GridCraft e a validação/rejeição esperada no PdfCraft.
- O DeckCraft preservou a tabela do segundo slide como `ShapeKind::Table`; o adaptador SiOffice passou a extrair e reabrir `Item`, `Valor`, `A | 10` e `B | 5`, inclusive após exportação e nova reabertura. A mesma tabela também passou pelo round-trip externo LibreOffice `PPTX → ODP → PPTX` e foi reaberta com sucesso pelo adaptador; evidência em `evidencias/p0-opcao-b/2026-12-29-libreoffice-pptx/RELATORIO.md`.
- Todos os casos permanecem classificados como `parcial`, conforme o relatório da rodada.

## O que permanece pendente

1. **Aberto:** gerar ou reunir fixtures reais licenciadas para DOCX, XLSX, PPTX e PDF/ODF conforme o escopo efetivo.
2. **Aberto:** ampliar a rodada do LibreOffice 24.2.7.2 com fixtures persistidas/licenciadas e operações abrir → editar → salvar → reabrir, registrando arquivos, operações e avisos; as rodadas sintéticas estão documentadas, incluindo o round-trip PPTX complementar de 29/12/2026.
3. **Aberto:** ampliar a comparação PPTX para temas, notas, imagens, relações, propriedades e fixtures licenciadas; a falha textual da tabela coberta nesta rodada foi corrigida.
4. **Aberto:** ampliar a comparação de conteúdo e propriedades cobertas, sem declarar preservação não testada.
5. **Aberto:** registrar o laudo do Carrasco e a sentença formal do Juiz.

## Decisão operacional

O P0 **não deve ser marcado como concluído**. A Fase 2 permanece bloqueada pelo plano até que as pendências acima sejam tratadas e o Juiz emita um veredito. O Microsoft Office está fora do escopo desta decisão; a execução GenOffice cumpriu a referência externa fallback no subconjunto sintético documentado, e a falha textual do segundo slide PPTX foi corrigida e testada. A preparação técnica continuou em commits locais, sem push; este laudo é uma observação explícita do que permanece em aberto.
