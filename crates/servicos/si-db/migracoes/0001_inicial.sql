-- Esquema inicial do SiOffice (SQLite, modo STRICT, exige SQLite 3.37 ou superior).
-- Tokens e senhas de nuvem NUNCA ficam aqui: usam o cofre do sistema (si-secrets).

CREATE TABLE configuracao (
    chave TEXT PRIMARY KEY NOT NULL,
    valor TEXT NOT NULL
) STRICT;

CREATE TABLE arquivo_recente (
    id INTEGER PRIMARY KEY,
    caminho TEXT NOT NULL UNIQUE,
    modulo TEXT NOT NULL CHECK (modulo IN ('texto', 'planilhas', 'apresentacao', 'pdf')),
    aberto_em INTEGER NOT NULL
) STRICT;

CREATE INDEX idx_recente_aberto ON arquivo_recente (aberto_em DESC);

CREATE TABLE conta_nuvem (
    id INTEGER PRIMARY KEY,
    provedor TEXT NOT NULL CHECK (provedor IN ('nextcloud', 'onedrive', 'googledrive')),
    rotulo TEXT NOT NULL,
    url_base TEXT,
    criado_em INTEGER NOT NULL,
    UNIQUE (provedor, rotulo)
) STRICT;

CREATE TABLE documento_indexado (
    id INTEGER PRIMARY KEY,
    caminho TEXT NOT NULL UNIQUE,
    modulo TEXT NOT NULL CHECK (modulo IN ('texto', 'planilhas', 'apresentacao', 'pdf')),
    modificado_em INTEGER NOT NULL,
    hash TEXT NOT NULL
) STRICT;

-- O rowid de busca_texto é o id de documento_indexado.
-- unicode61 com remove_diacritics: "relatorio" encontra "Relatório".
CREATE VIRTUAL TABLE busca_texto USING fts5 (
    titulo,
    conteudo,
    tokenize = 'unicode61 remove_diacritics 2'
);
