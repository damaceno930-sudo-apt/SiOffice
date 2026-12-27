# SiOffice (Sistema Integrado Office)

Suíte de escritório local-first, em Rust e com português do Brasil como idioma de primeira classe.

Apps: SiTexto (texto), SiPlanilhas (planilhas), SiApresentação (apresentações) e SiPDF (PDF).

Formatos: apenas formatos abertos e universais (.docx, .xlsx, .pptx, .pdf, ODF e modelos). Os binários antigos .doc, .xls e .ppt não são suportados. Não há formato próprio.

Estado: início do código. Workspace Rust com os crates `si-i18n`, `si-db`, `si-theme` e `si-ui`.

## Começar

    cargo test --workspace
    ./scripts/importar-bases.sh   # depois do primeiro commit, com a árvore limpa

## Documentação
- [Regras para agentes e colaboradores](AGENTS.md)
- [Arquitetura](docs/ARQUITETURA.md)
- [Decisões (resumo)](docs/DECISOES.md)
- [Banco de dados](docs/BANCO_DE_DADOS.md)
- [Front-end](docs/FRONTEND.md)
- [Marca e interface](docs/MARCA.md)
- [Roadmap](docs/ROADMAP.md)
- [Código de terceiros](docs/THIRD_PARTY.md)
- ADRs em `docs/ADR/`

O documento mestre completo (plano, marca e histórico) ainda deve ser adicionado em `docs/DOCUMENTO_MESTRE.md`.

## Licença
Apache 2.0. Veja `LICENSE` e `NOTICE`.
