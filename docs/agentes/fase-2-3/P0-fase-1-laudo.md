# Laudo do Portão P0 — Fase 1

**Data:** 01/01/2027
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
| GenOffice em fixtures licenciadas | EXECUTADA COM SUCESSO TÉCNICO | DOCX, XLSX, PPTX e PDF lidos; DOCX/XLSX/PPTX editados e reabertos pelo GenOffice; evidência em `evidencias/p0-opcao-b/2026-12-31-genoffice-licenciadas/RELATORIO.md` |
| Inspeção visual pixel a pixel | EXECUTADA COM DIFERENÇAS LOCALIZADAS | 2 páginas DOCX/XLSX, 2 slides PPTX e 1 página PDF comparados a 144 DPI; montagens e métricas persistidas em `evidencias/p0-opcao-b/2026-12-31-genoffice-licenciadas/visual/` |
| Veredito do Juiz | PENDENTE | Não há sentença formal `Manter`, `Atualizar` ou `Trocar` registrada para a Fase 1 |

## O que foi comprovado

- O workspace compila e passa o portão automatizado local na rodada registrada anteriormente.
- Os testes existentes cobrem fatias internas de geração, leitura, reabertura ou renderização pelos próprios motores.
- Esses testes não substituem a abertura e o salvamento em aplicativos externos.
- A rodada GenOffice de 28/12/2026 executou uma matriz externa real no CLI `0.10.0` em ARM64.
- A reabertura posterior pelos adaptadores reais confirmou DOCX no WordCraft, XLSX no GridCraft e a validação/rejeição esperada no PdfCraft.
- O DeckCraft preservou a tabela do segundo slide como `ShapeKind::Table`; o adaptador SiOffice passou a extrair e reabrir `Item`, `Valor`, `A | 10` e `B | 5`, inclusive após exportação e nova reabertura. A mesma tabela também passou pelo round-trip externo LibreOffice `PPTX → ODP → PPTX` e foi reaberta com sucesso pelo adaptador; evidência em `evidencias/p0-opcao-b/2026-12-29-libreoffice-pptx/RELATORIO.md`.
- A rodada GenOffice de 01/01/2027 foi executada nas fixtures licenciadas do Apache POI. O GenOffice confirmou a edição `B2 = 12-GEN-LIC` na segunda aba da planilha; a limitação do adaptador GridCraft, que atualmente expõe apenas a primeira aba, foi registrada sem transformar o resultado em aprovação integral.
- A inspeção visual rasterizada confirmou dimensões e quantidade de páginas preservadas; diferenças ficaram localizadas nas edições. O renderizador nativo do GenOffice não foi usado porque o aplicativo Electron compilado não estava disponível; a rasterização independente pelo LibreOffice/Poppler foi persistida.
- Todos os casos permanecem classificados como `parcial`, conforme o relatório da rodada.

## O que permanece pendente

1. **Tratado nesta rodada:** fixtures reais licenciadas foram importadas e persistidas para os quatro formatos.
2. **Tratado nesta rodada:** LibreOffice e GenOffice foram executados nas fixtures licenciadas; operações, reaberturas, comparações e hashes estão persistidos.
3. **Tratado parcialmente:** comparação de conteúdo/propriedades e inspeção visual foram ampliadas; permanecem limitações específicas do GridCraft para abas além da primeira e do GenOffice para renderização nativa/PDF editável.
4. **Aberto:** executar a inspeção visual nativa do GenOffice quando o Electron compilado estiver disponível e ampliar a verificação de recursos ricos não presentes nas fixtures selecionadas.
5. **Aberto:** registrar o laudo do Carrasco e a sentença formal do Juiz.

## Decisão operacional

O P0 **não deve ser marcado como concluído**. A Fase 2 permanece bloqueada pelo plano até que as pendências acima sejam tratadas e o Juiz emita um veredito. O Microsoft Office está fora do escopo desta decisão; a execução GenOffice cumpriu a referência externa fallback no subconjunto sintético documentado, e a falha textual do segundo slide PPTX foi corrigida e testada. A preparação técnica continuou em commits locais, sem push; este laudo é uma observação explícita do que permanece em aberto.
