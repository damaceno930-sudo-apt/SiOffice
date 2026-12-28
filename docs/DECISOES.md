# Registro de decisões (resumo)

| ID | Decisão |
|---|---|
| ADR-01 | Núcleo em Rust, UI nativa egui herdada da família Craft |
| ADR-02 | Base de código: forks de WordCraft, GridCraft, DeckCraft e PdfCraft |
| ADR-03 | GenOffice é referência de produto e IA, não base de código |
| ADR-04 | Dados pt-BR vêm de LibreOffice/dictionaries (pasta pt_BR) |
| ADR-05 | IA como camada externa aos motores, via comandos e MCP |
| ADR-06 | Nuvem atrás do trait CloudStorage, um backend por serviço |
| ADR-07 | IA e nuvem desligadas por padrão |
| ADR-08 | Remover nome e logos ArtCraft nos forks |
| ADR-09 | Identidade visual adotada (nomes, paleta, tipografia) |
| ADR-10 | Telas de referência por app como alvo de UI |
| ADR-11 | Fontes e ícones: OFL para fontes; Lucide, Phosphor e Material Symbols para UI |
| ADR-12 | Catálogo de ícones do autor; app de planilhas se chama SiPlanilhas |
| ADR-13 | Catálogo de ícones versão 2: glifo de PDF de terceiros removido |
| ADR-14 | Sem extensões próprias; só formatos abertos e universais (ver ADR-0021) |
| ADR-15 | Guia oficial de cores é a referência visual |
| ADR-16 | Guia versão 2 |
| ADR-17 | Guia versão 3, vigente, com WCAG e ícones de modelos |
| ADR-0022 | Contratos de comandos, capacidades, erros, preservação e fronteira UI/motor para as Fases 2 e 3 |

## Pendências abertas
- Ler e registrar as licenças dos arquivos de data/pt_BR antes de embutir.
- Validar no código dos forks: ODS, ODP, CSV, edição de texto em PDF, assinatura e formulários.
- Gramática pt-BR: reescrever em Rust a partir das regras do Lightproof.
- Busca de anterioridade do nome SiOffice no INPI e revisão jurídica da marca.
- Confirmar Navy #0F2A44 e Azul Aço #2B6CB0, ausentes do guia v3.
- Auditar contraste de texto desabilitado, cinza secundário e anel de foco.
- Obter arquivos vetoriais dos ícones (SVG, PNG, ICO, ICNS).
