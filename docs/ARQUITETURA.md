# Arquitetura

## Bases analisadas (27/12/2026)
- Família Craft (storytold: WordCraft, GridCraft, DeckCraft, PdfCraft): Rust puro, UI egui, MIT ou Apache-2.0, estado alpha. Base dos motores.
- GenOffice (genspark-ai/genoffice): Electron e TypeScript, Apache-2.0. Referência de produto e de IA; não é base de código.
- LibreOffice/dictionaries (pasta pt_BR): ortografia (Hunspell), hifenização, tesauro e regras de gramática (Lightproof, Python). Fonte dos dados pt-BR.

## Camadas
1. Base: geometria, fontes, render, formatos (docx, xlsx, pptx, pdf, odf, rtf).
2. Motores sem UI: documento, cálculo, slides, PDF.
3. Serviços transversais: si-i18n, si-proof, si-ai, si-cloud, si-index, si-mcp, si-secrets.
4. UI egui por app e tema (si-theme).
5. Shell/launcher (sioffice).

## Estrutura do monorepo (alvo)
```
apps/        sioffice, sitexto, siplanilhas, siapresentacao, sipdf, si-cli
crates/      core, formatos, motores, servicos, ui
data/        pt_BR, fonts, icons
third_party/ forks espelhados (craft-i18n, craft-fonts, craft-pdf, craft-libs)
xtask/       ci, camadas, atribuição, release
```

## IA (si-ai)
Camada externa aos motores, via comandos e MCP. Edições como alterações revisáveis (rastreadas no texto, lote único nas planilhas), reversão por turno, trechos ocultáveis do modelo, provedores com chave própria e endpoint compatível com OpenAI. Desligada por padrão.

## Nuvem (si-cloud)
Trait CloudStorage (listar, baixar, enviar, mover, apagar, stat) com backends: Nextcloud (WebDAV em /remote.php/dav), OneDrive (Microsoft Graph, driveItem) e Google Drive (Drive API v3, a validar). Trabalho em cópia local, conflito por ETag ou data, tokens no cofre do sistema. Ordem: Nextcloud, OneDrive, Google Drive.

## Formatos
| App | Principal | Leitura adicional | Modelos |
|---|---|---|---|
| SiTexto | .docx | .odt, .rtf, .html, .md, .txt | .dotx, .ott |
| SiPlanilhas | .xlsx | .ods, .csv | .xltx, .ots |
| SiApresentação | .pptx | .odp | .potx, .otp |
| SiPDF | .pdf | PDFs com senha | n/d |

Gravação padrão em OOXML; os binários antigos (.doc, .xls, .ppt) não são suportados (ADR-0021). Suporte a ODS, ODP e CSV nos forks ainda precisa ser validado no código.

## Fontes
UI: Plus Jakarta Sans e Inter (OFL 1.1). Documentos: Carlito (Calibri), Caladea (Cambria), Liberation (Arial, Times, Courier), todas OFL. Aptos e outras fontes proprietárias não são distribuídas.

## Ícones de interface
Lucide (ISC), Phosphor (MIT) e Material Symbols (Apache 2.0), importados como SVG.
