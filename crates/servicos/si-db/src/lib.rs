//! Banco de dados local do SiOffice (SQLite via rusqlite).
//!
//! Guarda configurações, arquivos recentes, contas de nuvem (sem segredos)
//! e o índice de busca local. O tempo é sempre recebido como parâmetro
//! (segundos Unix), o que mantém tudo testável.

use std::fmt;
use std::path::Path;

use rusqlite::{params, Connection};

/// Migrações em ordem. O índice + 1 é o valor de `PRAGMA user_version`.
const MIGRACOES: &[&str] = &[include_str!("../migracoes/0001_inicial.sql")];

#[derive(Debug)]
pub enum ErroBanco {
    Sqlite(rusqlite::Error),
    /// O arquivo foi criado por uma versão mais nova do SiOffice.
    VersaoFutura {
        encontrada: usize,
        suportada: usize,
    },
}

impl fmt::Display for ErroBanco {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroBanco::Sqlite(e) => write!(f, "erro do SQLite: {e}"),
            ErroBanco::VersaoFutura {
                encontrada,
                suportada,
            } => write!(
                f,
                "banco na versão {encontrada}, mas esta versão do SiOffice suporta até {suportada}"
            ),
        }
    }
}

impl std::error::Error for ErroBanco {}

impl From<rusqlite::Error> for ErroBanco {
    fn from(e: rusqlite::Error) -> Self {
        ErroBanco::Sqlite(e)
    }
}

pub type Resultado<T> = Result<T, ErroBanco>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recente {
    pub caminho: String,
    pub modulo: String,
    pub aberto_em: i64,
}

pub struct Banco {
    conn: Connection,
}

impl Banco {
    pub fn abrir(caminho: &Path) -> Resultado<Self> {
        Self::preparar(Connection::open(caminho)?)
    }

    pub fn em_memoria() -> Resultado<Self> {
        Self::preparar(Connection::open_in_memory()?)
    }

    fn preparar(mut conn: Connection) -> Resultado<Self> {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
        Self::migrar(&mut conn)?;
        Ok(Self { conn })
    }

    fn migrar(conn: &mut Connection) -> Resultado<()> {
        let atual: i64 = conn.query_row("PRAGMA user_version", [], |linha| linha.get(0))?;
        let atual = usize::try_from(atual).unwrap_or(0);
        if atual > MIGRACOES.len() {
            return Err(ErroBanco::VersaoFutura {
                encontrada: atual,
                suportada: MIGRACOES.len(),
            });
        }
        for (indice, sql) in MIGRACOES.iter().enumerate().skip(atual) {
            let tx = conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.execute_batch(&format!("PRAGMA user_version = {};", indice + 1))?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn versao(&self) -> Resultado<usize> {
        let v: i64 = self
            .conn
            .query_row("PRAGMA user_version", [], |linha| linha.get(0))?;
        Ok(usize::try_from(v).unwrap_or(0))
    }

    pub fn definir_config(&self, chave: &str, valor: &str) -> Resultado<()> {
        self.conn.execute(
            "INSERT INTO configuracao (chave, valor) VALUES (?1, ?2)
             ON CONFLICT (chave) DO UPDATE SET valor = excluded.valor",
            params![chave, valor],
        )?;
        Ok(())
    }

    pub fn obter_config(&self, chave: &str) -> Resultado<Option<String>> {
        let mut instrucao = self
            .conn
            .prepare("SELECT valor FROM configuracao WHERE chave = ?1")?;
        let mut linhas = instrucao.query(params![chave])?;
        match linhas.next()? {
            Some(linha) => Ok(Some(linha.get(0)?)),
            None => Ok(None),
        }
    }

    /// Registra a abertura de um arquivo; reabrir atualiza a data e o módulo.
    pub fn registrar_recente(&self, caminho: &str, modulo: &str, agora: i64) -> Resultado<()> {
        self.conn.execute(
            "INSERT INTO arquivo_recente (caminho, modulo, aberto_em) VALUES (?1, ?2, ?3)
             ON CONFLICT (caminho) DO UPDATE
             SET modulo = excluded.modulo, aberto_em = excluded.aberto_em",
            params![caminho, modulo, agora],
        )?;
        Ok(())
    }

    /// Recentes do mais novo para o mais antigo.
    pub fn listar_recentes(&self, limite: usize) -> Resultado<Vec<Recente>> {
        let limite = i64::try_from(limite).unwrap_or(i64::MAX);
        let mut instrucao = self.conn.prepare(
            "SELECT caminho, modulo, aberto_em FROM arquivo_recente
             ORDER BY aberto_em DESC, id DESC LIMIT ?1",
        )?;
        let linhas = instrucao.query_map(params![limite], |linha| {
            Ok(Recente {
                caminho: linha.get(0)?,
                modulo: linha.get(1)?,
                aberto_em: linha.get(2)?,
            })
        })?;
        let mut saida = Vec::new();
        for linha in linhas {
            saida.push(linha?);
        }
        Ok(saida)
    }

    /// Insere ou atualiza um documento no índice de busca.
    pub fn indexar_documento(
        &mut self,
        caminho: &str,
        modulo: &str,
        modificado_em: i64,
        hash: &str,
        titulo: &str,
        conteudo: &str,
    ) -> Resultado<()> {
        let tx = self.conn.transaction()?;
        let id: i64 = tx.query_row(
            "INSERT INTO documento_indexado (caminho, modulo, modificado_em, hash)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (caminho) DO UPDATE
             SET modulo = excluded.modulo,
                 modificado_em = excluded.modificado_em,
                 hash = excluded.hash
             RETURNING id",
            params![caminho, modulo, modificado_em, hash],
            |linha| linha.get(0),
        )?;
        tx.execute("DELETE FROM busca_texto WHERE rowid = ?1", params![id])?;
        tx.execute(
            "INSERT INTO busca_texto (rowid, titulo, conteudo) VALUES (?1, ?2, ?3)",
            params![id, titulo, conteudo],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Busca por frase, sem diferenciar maiúsculas nem acentos.
    /// Devolve os caminhos dos documentos encontrados.
    pub fn buscar(&self, termo: &str) -> Resultado<Vec<String>> {
        let consulta = format!("\"{}\"", termo.replace('"', "\"\""));
        let mut instrucao = self.conn.prepare(
            "SELECT d.caminho FROM busca_texto
             JOIN documento_indexado d ON d.id = busca_texto.rowid
             WHERE busca_texto MATCH ?1
             ORDER BY d.caminho",
        )?;
        let linhas = instrucao.query_map(params![consulta], |linha| linha.get::<_, String>(0))?;
        let mut saida = Vec::new();
        for linha in linhas {
            saida.push(linha?);
        }
        Ok(saida)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn migracao_cria_versao_1() {
        let banco = Banco::em_memoria().unwrap();
        assert_eq!(banco.versao().unwrap(), MIGRACOES.len());
    }

    #[test]
    fn configuracao_grava_e_atualiza() {
        let banco = Banco::em_memoria().unwrap();
        assert_eq!(banco.obter_config("idioma").unwrap(), None);
        banco.definir_config("idioma", "pt-BR").unwrap();
        banco.definir_config("idioma", "pt-PT").unwrap();
        assert_eq!(
            banco.obter_config("idioma").unwrap().as_deref(),
            Some("pt-PT")
        );
    }

    #[test]
    fn recentes_ordenados_e_sem_duplicata() {
        let banco = Banco::em_memoria().unwrap();
        banco.registrar_recente("/a.docx", "texto", 10).unwrap();
        banco.registrar_recente("/b.xlsx", "planilhas", 20).unwrap();
        banco.registrar_recente("/a.docx", "texto", 30).unwrap();
        let recentes = banco.listar_recentes(10).unwrap();
        let caminhos: Vec<&str> = recentes.iter().map(|r| r.caminho.as_str()).collect();
        assert_eq!(caminhos, ["/a.docx", "/b.xlsx"]);
        assert_eq!(recentes[0].aberto_em, 30);
        assert_eq!(banco.listar_recentes(1).unwrap().len(), 1);
    }

    #[test]
    fn modulo_invalido_e_recusado() {
        let banco = Banco::em_memoria().unwrap();
        assert!(banco.registrar_recente("/x", "inexistente", 1).is_err());
    }

    #[test]
    fn busca_ignora_acento_e_caixa() {
        let mut banco = Banco::em_memoria().unwrap();
        banco
            .indexar_documento(
                "/relatorio.docx",
                "texto",
                1,
                "h1",
                "Relatório de Desempenho",
                "Análise operacional da diretoria",
            )
            .unwrap();
        assert_eq!(banco.buscar("relatorio").unwrap(), ["/relatorio.docx"]);
        assert_eq!(banco.buscar("ANALISE").unwrap(), ["/relatorio.docx"]);
        assert!(banco.buscar("inexistente").unwrap().is_empty());
    }

    #[test]
    fn reindexar_substitui_o_conteudo() {
        let mut banco = Banco::em_memoria().unwrap();
        banco
            .indexar_documento("/d.docx", "texto", 1, "h1", "Antigo", "alfa")
            .unwrap();
        banco
            .indexar_documento("/d.docx", "texto", 2, "h2", "Novo", "beta")
            .unwrap();
        assert!(banco.buscar("alfa").unwrap().is_empty());
        assert_eq!(banco.buscar("beta").unwrap(), ["/d.docx"]);
    }

    #[test]
    fn aspas_na_busca_nao_quebram() {
        let banco = Banco::em_memoria().unwrap();
        assert!(banco.buscar("a\"b").unwrap().is_empty());
    }

    #[test]
    fn banco_de_versao_futura_e_recusado() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA user_version = 99;").unwrap();
        assert!(matches!(
            Banco::migrar(&mut conn),
            Err(ErroBanco::VersaoFutura { .. })
        ));
    }
}
