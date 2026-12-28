//! Formatação e textos pt-BR do SiOffice.

/// Formata um valor em centavos como moeda: `1245000` vira `R$ 12.450,00`.
pub fn formatar_moeda(centavos: i64) -> String {
    let abs = centavos.unsigned_abs();
    let inteiro = (abs / 100).to_string();
    let mut agrupado = String::new();
    for (i, c) in inteiro.chars().enumerate() {
        if i > 0 && (inteiro.len() - i).is_multiple_of(3) {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    let sinal = if centavos < 0 { "-" } else { "" };
    format!("{sinal}R$ {agrupado},{:02}", abs % 100)
}

/// Abas de ribbon previstas para as telas do SiOffice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aba {
    Arquivo,
    Inicio,
    Inserir,
    Layout,
    Referencias,
    Formulas,
    Dados,
    Revisao,
    Exibir,
    Design,
    Transicoes,
    Objetos,
    Comentarios,
    Ferramentas,
}

impl Aba {
    /// Chave estável usada por UI, testes e automações.
    pub const fn chave(self) -> &'static str {
        match self {
            Self::Arquivo => "aba.arquivo",
            Self::Inicio => "aba.inicio",
            Self::Inserir => "aba.inserir",
            Self::Layout => "aba.layout",
            Self::Referencias => "aba.referencias",
            Self::Formulas => "aba.formulas",
            Self::Dados => "aba.dados",
            Self::Revisao => "aba.revisao",
            Self::Exibir => "aba.exibir",
            Self::Design => "aba.design",
            Self::Transicoes => "aba.transicoes",
            Self::Objetos => "aba.objetos",
            Self::Comentarios => "aba.comentarios",
            Self::Ferramentas => "aba.ferramentas",
        }
    }

    /// Texto pt-BR da aba.
    pub const fn texto(self) -> &'static str {
        match self {
            Self::Arquivo => "Arquivo",
            Self::Inicio => "Início",
            Self::Inserir => "Inserir",
            Self::Layout => "Layout",
            Self::Referencias => "Referências",
            Self::Formulas => "Fórmulas",
            Self::Dados => "Dados",
            Self::Revisao => "Revisão",
            Self::Exibir => "Exibir",
            Self::Design => "Design",
            Self::Transicoes => "Transições",
            Self::Objetos => "Objetos",
            Self::Comentarios => "Comentários",
            Self::Ferramentas => "Ferramentas",
        }
    }
}

/// Comandos principais do vocabulário comum e das telas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comando {
    ArquivoNovo,
    ArquivoAbrir,
    ArquivoSalvar,
    ArquivoSalvarComo,
    ArquivoFechar,
    TextoEditar,
    TextoSelecionar,
    TextoNegrito,
    TextoItalico,
    TextoDesfazer,
    TextoRefazer,
    TextoLocalizar,
    PlanilhaEditarCelula,
    PlanilhaConfirmarFormula,
    PlanilhaCancelarEdicao,
    PlanilhaSelecionarAba,
    PlanilhaNovaAba,
    PlanilhaInserirLinha,
    PlanilhaInserirColuna,
    PlanilhaFormatarCelula,
    PlanilhaAutoSoma,
    ApresentacaoNovoSlide,
    ApresentacaoExcluirSlide,
    ApresentacaoDuplicarSlide,
    ApresentacaoMoverSlide,
    ApresentacaoEditarTexto,
    ApresentacaoNegrito,
    ApresentacaoItalico,
    ApresentacaoAplicarLayout,
    ApresentacaoInserirForma,
    ApresentacaoInserirImagem,
    PdfAbrir,
    PdfProximaPagina,
    PdfPaginaAnterior,
    PdfIrParaPagina,
    PdfSelecionarPagina,
    PdfAdicionarNota,
    PdfAdicionarMarcaTexto,
    PdfSalvarComo,
}

impl Comando {
    /// ID ASCII estável do comando, conforme ADR-0022.
    pub const fn id(self) -> &'static str {
        match self {
            Self::ArquivoNovo => "arquivo.novo",
            Self::ArquivoAbrir => "arquivo.abrir",
            Self::ArquivoSalvar => "arquivo.salvar",
            Self::ArquivoSalvarComo => "arquivo.salvar_como",
            Self::ArquivoFechar => "arquivo.fechar",
            Self::TextoEditar => "texto.editar",
            Self::TextoSelecionar => "texto.selecionar",
            Self::TextoNegrito => "texto.negrito",
            Self::TextoItalico => "texto.italico",
            Self::TextoDesfazer => "texto.desfazer",
            Self::TextoRefazer => "texto.refazer",
            Self::TextoLocalizar => "texto.localizar",
            Self::PlanilhaEditarCelula => "planilha.editar_celula",
            Self::PlanilhaConfirmarFormula => "planilha.confirmar_formula",
            Self::PlanilhaCancelarEdicao => "planilha.cancelar_edicao",
            Self::PlanilhaSelecionarAba => "planilha.selecionar_aba",
            Self::PlanilhaNovaAba => "planilha.nova_aba",
            Self::PlanilhaInserirLinha => "planilha.inserir_linha",
            Self::PlanilhaInserirColuna => "planilha.inserir_coluna",
            Self::PlanilhaFormatarCelula => "planilha.formatar_celula",
            Self::PlanilhaAutoSoma => "planilha.auto_soma",
            Self::ApresentacaoNovoSlide => "apresentacao.novo_slide",
            Self::ApresentacaoExcluirSlide => "apresentacao.excluir_slide",
            Self::ApresentacaoDuplicarSlide => "apresentacao.duplicar_slide",
            Self::ApresentacaoMoverSlide => "apresentacao.mover_slide",
            Self::ApresentacaoEditarTexto => "apresentacao.editar_texto",
            Self::ApresentacaoNegrito => "apresentacao.negrito",
            Self::ApresentacaoItalico => "apresentacao.italico",
            Self::ApresentacaoAplicarLayout => "apresentacao.aplicar_layout",
            Self::ApresentacaoInserirForma => "apresentacao.inserir_forma",
            Self::ApresentacaoInserirImagem => "apresentacao.inserir_imagem",
            Self::PdfAbrir => "pdf.abrir",
            Self::PdfProximaPagina => "pdf.proxima_pagina",
            Self::PdfPaginaAnterior => "pdf.pagina_anterior",
            Self::PdfIrParaPagina => "pdf.ir_para_pagina",
            Self::PdfSelecionarPagina => "pdf.selecionar_pagina",
            Self::PdfAdicionarNota => "pdf.adicionar_nota",
            Self::PdfAdicionarMarcaTexto => "pdf.adicionar_marca_texto",
            Self::PdfSalvarComo => "pdf.salvar_como",
        }
    }

    /// Rótulo pt-BR do comando. O rótulo não é o ID de despacho.
    pub const fn texto(self) -> &'static str {
        match self {
            Self::ArquivoNovo => "Novo",
            Self::ArquivoAbrir | Self::PdfAbrir => "Abrir",
            Self::ArquivoSalvar => "Salvar",
            Self::ArquivoSalvarComo | Self::PdfSalvarComo => "Salvar como",
            Self::ArquivoFechar => "Fechar",
            Self::TextoEditar | Self::ApresentacaoEditarTexto => "Editar texto",
            Self::TextoSelecionar => "Selecionar",
            Self::TextoNegrito => "Negrito",
            Self::TextoItalico => "Itálico",
            Self::TextoDesfazer => "Desfazer",
            Self::TextoRefazer => "Refazer",
            Self::TextoLocalizar => "Localizar",
            Self::PlanilhaEditarCelula => "Editar célula",
            Self::PlanilhaConfirmarFormula => "Confirmar fórmula",
            Self::PlanilhaCancelarEdicao => "Cancelar edição",
            Self::PlanilhaSelecionarAba => "Selecionar aba",
            Self::PlanilhaNovaAba => "Nova aba",
            Self::PlanilhaInserirLinha => "Inserir linha",
            Self::PlanilhaInserirColuna => "Inserir coluna",
            Self::PlanilhaFormatarCelula => "Formatar célula",
            Self::PlanilhaAutoSoma => "AutoSoma",
            Self::ApresentacaoNovoSlide => "Novo slide",
            Self::ApresentacaoExcluirSlide => "Excluir slide",
            Self::ApresentacaoDuplicarSlide => "Duplicar slide",
            Self::ApresentacaoMoverSlide => "Mover slide",
            Self::ApresentacaoNegrito => "Negrito",
            Self::ApresentacaoItalico => "Itálico",
            Self::ApresentacaoAplicarLayout => "Aplicar layout",
            Self::ApresentacaoInserirForma => "Inserir forma",
            Self::ApresentacaoInserirImagem => "Inserir imagem",
            Self::PdfProximaPagina => "Próxima página",
            Self::PdfPaginaAnterior => "Página anterior",
            Self::PdfIrParaPagina => "Ir para a página",
            Self::PdfSelecionarPagina => "Selecionar página",
            Self::PdfAdicionarNota => "Adicionar nota",
            Self::PdfAdicionarMarcaTexto => "Adicionar marca-texto",
        }
    }
}

/// Estado honesto de uma capacidade implementada ou planejada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoCapacidade {
    Suportado,
    Parcial,
    NaoSuportado,
}

impl EstadoCapacidade {
    pub const fn chave(self) -> &'static str {
        match self {
            Self::Suportado => "capacidade.suportado",
            Self::Parcial => "capacidade.parcial",
            Self::NaoSuportado => "capacidade.nao_suportado",
        }
    }

    pub const fn texto(self) -> &'static str {
        match self {
            Self::Suportado => "Suportado",
            Self::Parcial => "Parcial",
            Self::NaoSuportado => "Não suportado",
        }
    }
}

/// Erros de arquivo semanticamente estáveis, conforme ADR-0022.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroArquivo {
    ExtensaoIncompativel,
    FormatoNaoSuportado,
    FormatoParcial,
    Invalido,
    Corrompido,
    Vazio,
    LeituraFalhou,
    EscritaFalhou,
    DestinoExistente,
    SomenteLeitura,
    PreservacaoIndisponivel,
}

impl ErroArquivo {
    pub const fn chave(self) -> &'static str {
        match self {
            Self::ExtensaoIncompativel => "arquivo.extensao_incompativel",
            Self::FormatoNaoSuportado => "arquivo.formato_nao_suportado",
            Self::FormatoParcial => "arquivo.formato_parcial",
            Self::Invalido => "arquivo.invalido",
            Self::Corrompido => "arquivo.corrompido",
            Self::Vazio => "arquivo.vazio",
            Self::LeituraFalhou => "arquivo.leitura_falhou",
            Self::EscritaFalhou => "arquivo.escrita_falhou",
            Self::DestinoExistente => "arquivo.destino_existente",
            Self::SomenteLeitura => "arquivo.somente_leitura",
            Self::PreservacaoIndisponivel => "arquivo.preservacao_indisponivel",
        }
    }

    pub const fn texto(self) -> &'static str {
        match self {
            Self::ExtensaoIncompativel => "A extensão não é compatível com este sistema.",
            Self::FormatoNaoSuportado => "Este formato não é suportado.",
            Self::FormatoParcial => "Este formato é suportado apenas parcialmente.",
            Self::Invalido => "O arquivo não é válido.",
            Self::Corrompido => "O arquivo está corrompido ou incompleto.",
            Self::Vazio => "O arquivo está vazio.",
            Self::LeituraFalhou => "Não foi possível ler o arquivo.",
            Self::EscritaFalhou => "Não foi possível salvar o arquivo.",
            Self::DestinoExistente => "O destino já existe.",
            Self::SomenteLeitura => "O arquivo ou destino é somente leitura.",
            Self::PreservacaoIndisponivel => "A preservação deste conteúdo não está disponível.",
        }
    }
}

/// Extensões binárias antigas rejeitadas pelo contrato do SiOffice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensaoProibida {
    Doc,
    Xls,
    Ppt,
}

impl ExtensaoProibida {
    pub const fn extensao(self) -> &'static str {
        match self {
            Self::Doc => ".doc",
            Self::Xls => ".xls",
            Self::Ppt => ".ppt",
        }
    }

    pub const fn mensagem(self) -> &'static str {
        match self {
            Self::Doc | Self::Xls | Self::Ppt => {
                "Este formato antigo não é suportado; escolha um formato aberto."
            }
        }
    }
}

impl TryFrom<&str> for ExtensaoProibida {
    type Error = ();

    fn try_from(extensao: &str) -> Result<Self, Self::Error> {
        match extensao.to_ascii_lowercase().as_str() {
            ".doc" => Ok(Self::Doc),
            ".xls" => Ok(Self::Xls),
            ".ppt" => Ok(Self::Ppt),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::{Aba, Comando, ErroArquivo, EstadoCapacidade, ExtensaoProibida, formatar_moeda};

    #[test]
    fn moeda_brasileira() {
        assert_eq!(formatar_moeda(1_245_000), "R$ 12.450,00");
        assert_eq!(formatar_moeda(5), "R$ 0,05");
        assert_eq!(formatar_moeda(-100_000_000), "-R$ 1.000.000,00");
    }

    #[test]
    fn chaves_de_abas_sao_estaveis_e_textos_sao_pt_br() {
        assert_eq!(Aba::Arquivo.chave(), "aba.arquivo");
        assert_eq!(Aba::Inicio.texto(), "Início");
        assert_eq!(Aba::Referencias.texto(), "Referências");
        assert_eq!(Aba::Transicoes.chave(), "aba.transicoes");
    }

    #[test]
    fn ids_de_comandos_sao_estaveis_e_rotulos_nao_sao_ids() {
        assert_eq!(Comando::ArquivoAbrir.id(), "arquivo.abrir");
        assert_eq!(Comando::PlanilhaAutoSoma.id(), "planilha.auto_soma");
        assert_eq!(
            Comando::PdfAdicionarMarcaTexto.id(),
            "pdf.adicionar_marca_texto"
        );
        assert_eq!(
            Comando::PdfAdicionarMarcaTexto.texto(),
            "Adicionar marca-texto"
        );
    }

    #[test]
    fn estados_e_erros_expoem_chaves_e_textos_pt_br() {
        assert_eq!(EstadoCapacidade::Parcial.chave(), "capacidade.parcial");
        assert_eq!(EstadoCapacidade::NaoSuportado.texto(), "Não suportado");
        assert_eq!(ErroArquivo::Corrompido.chave(), "arquivo.corrompido");
        assert_eq!(
            ErroArquivo::DestinoExistente.texto(),
            "O destino já existe."
        );
    }

    #[test]
    fn extensoes_proibidas_sao_reconhecidas_sem_inventar_formatos() {
        assert_eq!(
            ExtensaoProibida::try_from(".DOC"),
            Ok(ExtensaoProibida::Doc)
        );
        assert_eq!(
            ExtensaoProibida::try_from(".xls").unwrap().extensao(),
            ".xls"
        );
        assert!(ExtensaoProibida::try_from(".odt").is_err());
        assert_eq!(
            ExtensaoProibida::Ppt.mensagem(),
            "Este formato antigo não é suportado; escolha um formato aberto."
        );
    }
}
