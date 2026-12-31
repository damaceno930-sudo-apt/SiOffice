# Evidência B2 — integração dos tokens semânticos no `si-ui`

**Data:** 2026-12-31  
**Branch:** `fase-1`  
**Escopo:** integração visual comum do `si-ui`, sem alteração nos motores WordCraft, GridCraft, DeckCraft ou PdfCraft e sem alteração do conteúdo dos documentos.

## Implementação

`crates/ui/si-ui/src/lib.rs` passou a:

- aplicar tokens de borda, separador, painel, aviso, erro, seleção e desabilitado em `egui::Visuals`;
- configurar estados de controle `inactive`, `hovered`, `active` e `open` com superfícies semânticas, bordas e raio de controle;
- usar o token `foco` com largura semântica de foco no contorno do estado ativo;
- criar `estilo(modulo, modo)`, integrando espaçamento entre itens, margem de janela, padding de botão, tamanho mínimo de interação e papéis tipográficos;
- aplicar o `Style` completo ao tema claro ou escuro com `Context::set_style_of`;
- preservar `visuais(modulo, modo)` como API existente, ampliando sua conversão de tokens.

O estilo governa o chrome e os controles da aplicação. A área de conteúdo de texto, planilha, apresentação e PDF continua sob responsabilidade dos adaptadores e não é recolorida por estes tokens.

## Testes executados

```text
cargo fmt --all --check                         OK
./scripts/auditar.sh                            OK
cargo test --workspace                          OK
git diff --check                                OK
```

A auditoria retornou:

```text
OK    formatação
OK    clippy
OK    testes
OK    uma só versão do egui
Falhas: 0
```

Os testes reais do workspace foram aprovados: 8 em `si-db`, 5 em `si-i18n`, 10 em `si-theme`, 7 em `si-ui` e 17 na aplicação. Os novos testes de `si-ui` verificam escala de espaçamento, tamanhos tipográficos, estados claro/escuro, painel PDF, foco, borda, estado pressionado e transparência semântica.

Os avisos do Cargo sobre patches não utilizados (`hayro-*`, `kurbo` e `linesweeper`) permanecem informativos e não foram introduzidos por B2.

## Limites e veredito da evidência

**Resultado técnico de B2: aprovado para integração subsequente das telas.** Isso comprova compilação, integração contratual e testes unitários dos tokens no `si-ui`; não constitui aprovação visual lado a lado, teste completo de teclado/acessibilidade ou fechamento da Fase 2.

O P0 da Fase 1 continua formalmente bloqueado conforme seu laudo. As Fases 2 e 3 permanecem abertas e não concluídas. O fechamento dependerá de testes reais, evidências visuais e de acessibilidade e laudo/veredito formal do Juiz. Nenhum instalador foi gerado e nenhum workflow de instalador foi executado.
