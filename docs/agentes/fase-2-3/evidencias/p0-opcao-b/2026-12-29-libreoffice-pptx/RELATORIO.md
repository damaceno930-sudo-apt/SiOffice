# Evidência de QA — round-trip LibreOffice do PPTX corrigido

**Data:** 29/12/2026
**Repositório:** `/home/ubuntu/SiOffice`
**Branch:** `fase-1`
**Commit do SiOffice:** `28b24cd fix: preservar texto de tabelas PPTX`
**Aplicativo:** LibreOffice `24.2.7.2 420(Build:2)`
**Ambiente:** Linux ARM64 (`aarch64`), modo headless

## Origem e arquivos

A entrada foi o output GenOffice já persistido em:

`../2026-12-28-genoffice/outputs/output.pptx`

A cópia usada nesta rodada está em `input/genoffice-output.pptx`. A fixture é sintética, original da rodada GenOffice, e não é fixture licenciada de terceiros.

Hashes de todas as etapas: `all-sha256.txt`.

## Operação real

```text
input/genoffice-output.pptx
→ LibreOffice --convert-to odp
→ outputs/genoffice-output.odp
→ LibreOffice --convert-to pptx
→ outputs/genoffice-output.pptx
→ reabertura pelo adaptador DeckCraft/SiOffice
```

O LibreOffice registrou apenas o aviso de ambiente `failed to launch javaldx - java may not function correctly`; não houve mensagem de reparo do documento, erro de compatibilidade ou aviso de perda de conteúdo.

## Reabertura pelo SiOffice

O teste temporário usou caminhos absolutos e foi removido imediatamente após a execução. Resultado:

```text
LibreOffice PPTX adapter OK slides=2 table_body="Item | Valor\nA | 10\nB | 5"
test ... ok
exit_status=0
```

Verificações realizadas:

- dois slides preservados;
- corpo textual do primeiro slide preservado;
- tabela do segundo slide preservada;
- textos `Item`, `Valor`, `A | 10` e `B | 5` recuperados pelo adaptador;
- fontes produtivos restaurados após o harness temporário;
- original preservado.

## Evidências

- `logs/convert-to-odp.txt`
- `logs/convert-back-to-pptx.txt`
- `logs/sioffice-reopen.txt`
- `all-sha256.txt`
- `input/genoffice-output.pptx`
- `outputs/genoffice-output.odp`
- `outputs/genoffice-output.pptx`

## Veredito

**PPTX no LibreOffice: aprovado no subconjunto coberto.** A correção do adaptador SiOffice para extrair texto de `ShapeKind::Table` resistiu ao round-trip externo LibreOffice `PPTX → ODP → PPTX`.

A classificação global continua `parcial`: esta rodada não compara integralmente temas, layouts, notas, imagens, geometrias, relações, metadados ou fixtures licenciadas.
