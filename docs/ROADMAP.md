# Roadmap

| Fase | Entregas |
|---|---|
| 0 | Forks importados, workspace unificado, renomeação, CI verde, licenças auditadas |
| 1 | pt-BR completo: interface, dicionários embutidos, funções de planilha em português, ABNT |
| 2 | Shell unificado: launcher, tema, recentes e configurações |
| 3 | si-cloud com Nextcloud |
| 4 | si-cloud com OneDrive e Google Drive |
| 5 | si-ai v1: provedores, agente, edições revisáveis no SiTexto e SiPlanilhas |
| 6 | si-ai v2: SiApresentação e SiPDF, busca local, perguntas com citação, MCP unificado |
| 7 | Fidelidade com corpus real de documentos brasileiros |
| 8 | Empacotamento (msi, dmg, deb, rpm, AppImage, flatpak) e web WASM |

Riscos: bases em alpha (50% a 63% de prontidão segundo os autores), bibliotecas compartilhadas dos forks, fidelidade OOXML, OAuth e verificação do Google, gramática pt-BR em Rust.

Próximos passos: ler as licenças de pt_BR; clonar os quatro Craft e rodar o CI; ler os documentos de lacunas de cada projeto; escrever os ADRs em arquivos; prototipar o trait CloudStorage com Nextcloud.
