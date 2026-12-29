# Evidência de QA — SiOffice e LibreOffice

**Data:** 28/12/2026  
**Repositório:** `/home/ubuntu/SiOffice`  
**Branch:** `fase-1`  
**Versão do LibreOffice:** `24.2.7.2 420 (Build:2)`  
**Modo:** headless para conversões e `xvfb-run` para iniciar a UI do SiOffice

## Escopo

Foram geradas fixtures sintéticas pelos motores fixados do próprio SiOffice — WordCraft, GridCraft, DeckCraft e PdfCraft — e armazenadas temporariamente em `/tmp/sioffice-qa/source`. Nenhum arquivo externo de terceiros foi usado.

Arquivos gerados:

- `sioffice.docx` — texto com acento e run em negrito;
- `sioffice.xlsx` — valores `10`, `5` e fórmula `SUM(A1:A2)`;
- `sioffice.pptx` — título e corpo;
- `sioffice.pdf` — página A4 com texto.

O harness temporário foi removido após a execução. Os arquivos de trabalho permanecem em `/tmp/sioffice-qa` apenas nesta máquina e não fazem parte da distribuição.

## Operações executadas

### DOCX

```text
SiOffice DOCX -> LibreOffice DOCX para ODT
ODT -> LibreOffice DOCX
DOCX resultante -> wordcraft_docx::read
```

Resultado: **aprovado no escopo coberto**. O texto reaberto pelo WordCraft foi igual:

```text
"SiOffice QA\nOrçamento da obra"
```

### XLSX

```text
SiOffice XLSX -> LibreOffice ODS
ODS -> LibreOffice XLSX
XLSX resultante -> gridcraft_xlsx::read_xlsx
```

Resultado: **parcial, com observação registrada**.

- Os valores `10` e `5` foram preservados.
- O LibreOffice recalculou a fórmula e reabriu o resultado como `15`.
- O arquivo XLSX inicial, lido antes do round-trip, expôs a célula da fórmula como `Empty` no GridCraft porque o harness não executou recálculo antes da exportação.

Isso demonstra interoperabilidade básica, mas também uma lacuna real: a exportação do SiOffice deve recalcular fórmulas antes de declarar o resultado como preservado.

### PPTX

```text
SiOffice PPTX -> LibreOffice ODP
ODP -> LibreOffice PPTX
PPTX resultante -> deckcraft_pptx::import
```

Resultado: **aprovado no escopo coberto**. O título `SiOffice QA` e o corpo `Round-trip LibreOffice` foram reabertos pelo DeckCraft após a ida e volta. Em rodada complementar de 29/12/2026, o output GenOffice com tabela passou por `PPTX → ODP → PPTX` no LibreOffice e foi reaberto pelo adaptador corrigido com `Item | Valor`, `A | 10` e `B | 5`; evidência persistida em `evidencias/p0-opcao-b/2026-12-29-libreoffice-pptx/`.

### PDF

O PDF gerado pelo PdfCraft foi validado com `pdfinfo`:

```text
Pages: 1
Page size: 595 x 842 pts (A4)
```

Também foi testada a abertura dos DOCX, XLSX e PPTX gerados pelo SiOffice no LibreOffice e a exportação deles para PDF. O LibreOffice produziu PDFs de uma página para os três formatos. As dimensões mudaram conforme o formato/página padrão do LibreOffice, portanto isso comprova abertura/exportação, não equivalência visual pixel a pixel.

## Execução da aplicação

O binário foi compilado com:

```text
cargo build -p sioffice
```

A aplicação foi iniciada com:

```text
timeout 10s xvfb-run -a ./target/debug/sioffice
```

Resultado: processo permaneceu ativo até o timeout (`exit=124`), sem erro de inicialização. Isso comprova inicialização da UI em display virtual, mas não substitui teste manual de interação visual.

## Portões executados

- `cargo fmt --all --check`: passou;
- `cargo clippy --workspace --all-targets -- -D warnings`: passou;
- `cargo test --workspace`: passou;
- `./scripts/auditar.sh`: passou com zero falhas;
- `git diff --check`: passou.

## Limites e veredito

Esta rodada fecha a lacuna de evidência que existia especificamente para **LibreOffice**, dentro do escopo sintético testado. Ela não aprova automaticamente todos os recursos ou formatos do SiOffice.

O P0 permanece **BLOQUEADO** porque ainda falta:

1. ida e volta equivalente no Microsoft Office;
2. comparação visual e manual completa;
3. fixtures com múltiplas abas, estilos, objetos e estruturas fora do subconjunto mínimo; a tabela PPTX coberta na rodada complementar passou, mas a comparação de propriedades ainda é limitada;
4. correção ou classificação formal da lacuna de recálculo do GridCraft;
5. sentença formal do Juiz após a matriz completa de evidências.

Não houve push para o GitHub.
