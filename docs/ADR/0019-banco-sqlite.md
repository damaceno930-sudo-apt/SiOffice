# ADR-19: Banco de dados local em SQLite

Status: aceito (27/12/2026)

## Contexto
O SiOffice é local-first e precisa guardar configurações, arquivos recentes, contas de nuvem e um índice de busca, sem servidor.

## Decisão
SQLite via `rusqlite` (recurso `bundled`), no crate `si-db`. Migrações numeradas em `crates/servicos/si-db/migracoes/`, controladas por `PRAGMA user_version`. Busca com FTS5 e `unicode61 remove_diacritics`, para achar "Relatório" digitando "relatorio".

## Regras
- Tokens e senhas de nuvem nunca entram no banco; usam o cofre do sistema.
- O conteúdo dos documentos continua nos arquivos (.docx, .xlsx, .pptx, .pdf, ODF). O banco guarda só metadados e o índice, e pode ser apagado e reconstruído.
- Banco criado por versão mais nova é recusado, sem alterar o arquivo.

## Consequências
Depende de FTS5 e do modo STRICT (SQLite 3.37 ou superior), ambos incluídos no SQLite embutido.
