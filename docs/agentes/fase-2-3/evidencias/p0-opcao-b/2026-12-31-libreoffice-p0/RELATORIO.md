# Rodada real do P0 — LibreOffice + SiOffice

**Data:** 31/12/2026  
**Repositório:** `/home/ubuntu/SiOffice`  
**Branch:** `fase-1`  
**Commit do SiOffice:** `0788a96364c153c82ff296a9b2f21913164eb97e`  
**LibreOffice:** `24.2.7.2 420(Build:2)`  
**Ambiente:** Linux ARM64, modo headless/UNO

## Ambiente executado

O LibreOffice já estava instalado no sandbox e foi executado com perfil isolado. O SiOffice foi compilado no modo release com:

```text
cargo build --release --bin sioffice
```

O binário real `target/release/sioffice` também foi iniciado em Xvfb. A execução permaneceu viva até o timeout controlado de 15 segundos, sem erro de inicialização ou saída de erro; o timeout foi usado porque a aplicação é gráfica e não possui comando CLI de encerramento.

ONLYOFFICE não está instalado nesta máquina. O GenOffice continua sendo o fallback documentado e já possui rodada real anterior em `2026-12-28-genoffice`.

## Fixtures e ressalva de licenciamento

As entradas desta rodada foram copiadas e persistidas de:

```text
docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-28-genoffice/fixtures/
```

Elas são fixtures sintéticas originais da rodada anterior, não fixtures licenciadas de terceiros. Portanto, esta rodada amplia a evidência operacional real, mas não resolve ainda a pendência de fixtures licenciadas exigida pelo P0.

## Matriz LibreOffice

| Formato | Operação LibreOffice | Resultado | Reabertura pelo adaptador SiOffice |
|---|---|---|---|
| DOCX | abrir via UNO, inserir `Edição real executada pelo LibreOffice no P0.`, salvar DOCX; converter DOCX → ODT → DOCX | aprovado | aprovado; WordCraft encontrou `LibreOffice` no corpo |
| XLSX | abrir via UNO, alterar `B2` para `12-LO`, salvar XLSX; converter XLSX → ODS → XLSX | aprovado | aprovado; GridCraft encontrou a célula editada e `fora = 0` |
| PPTX | abrir via UNO, alterar o primeiro texto para incluir `LO-P0`, salvar PPTX; converter PPTX → ODP → PPTX | aprovado | aprovado; DeckCraft/SiOffice reabriu a edição no título do primeiro slide |
| PDF | abrir via UNO/Draw, exportar novamente como PDF; converter/inspecionar por LibreOffice e `pdfinfo` | aprovado para abertura/exportação | aprovado; PdfCraft carregou o PDF exportado e confirmou página válida |

Os quatro testes de reabertura foram executados pelos adaptadores reais em harness temporário dentro dos módulos do SiOffice:

```text
pdf::p0_lo_external::reabre_pdf_exportado_pelo_libreoffice ... ok
planilha::p0_lo_external::reabre_xlsx_editado_pelo_libreoffice ... ok
apresentacao::p0_lo_external::reabre_pptx_editado_pelo_libreoffice ... ok
texto::p0_lo_external::reabre_docx_editado_pelo_libreoffice ... ok

4 passed; 0 failed
```

O harness foi removido imediatamente após a execução e os quatro arquivos-fonte foram restaurados ao commit original. Nenhum harness entrou no commit.

## Arquivos e evidências

- `inputs/`: cópias das quatro entradas usadas;
- `outputs/docx/`, `outputs/xlsx/`, `outputs/pptx/`: conversões de ida e volta LibreOffice;
- `outputs/edited/`: DOCX, XLSX, PPTX e PDF editados/exportados via UNO;
- `logs/`: logs das conversões, do UNO e da reabertura pelos adaptadores;
- `all-sha256.txt`: hashes das entradas e saídas;
- `ENVIRONMENT.txt`: identificação do ambiente;
- `file-list.txt`: inventário dos arquivos persistidos.

O LibreOffice registrou apenas o aviso de ambiente `failed to launch javaldx - java may not function correctly`. Não houve mensagem de reparo ou erro de compatibilidade nos quatro arquivos nesta rodada.

## Veredito desta rodada

**LibreOffice + SiOffice: aprovado operacionalmente no subconjunto sintético coberto.** Foi comprovado abrir, editar quando aplicável, salvar, converter em ida e volta e reabrir pelos adaptadores reais dos quatro formatos.

Esta rodada **não fecha o P0**. Permanecem abertas:

1. substituir ou complementar as entradas com fixtures reais licenciadas;
2. ampliar comparação integral de conteúdo, propriedades, estilos, relações, temas, notas, imagens, metadados e dimensões;
3. executar uma matriz mais abrangente de operações em arquivos reais;
4. emitir o laudo do Carrasco;
5. registrar o veredito formal do Juiz (`Manter`, `Atualizar` ou `Trocar`).

Nenhum instalador foi gerado e nenhum workflow de instalador foi executado.
