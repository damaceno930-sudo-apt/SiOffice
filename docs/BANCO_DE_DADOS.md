# Banco de dados local

Arquivo SQLite por usuário, em modo WAL. Esquema na migração `0001_inicial.sql`.

| Tabela | Finalidade |
|---|---|
| configuracao | pares chave/valor (idioma, tema, módulo padrão) |
| arquivo_recente | arquivos abertos, únicos por caminho, com módulo e data |
| conta_nuvem | contas Nextcloud, OneDrive e Google Drive, sem segredos |
| documento_indexado | metadados dos documentos indexados (caminho, data, hash) |
| busca_texto | índice FTS5 (título e conteúdo); rowid = documento_indexado.id |

Módulos aceitos: texto, planilhas, apresentacao, pdf.

Para evoluir o esquema: criar `0002_*.sql`, incluir em `MIGRACOES` e adicionar teste.
