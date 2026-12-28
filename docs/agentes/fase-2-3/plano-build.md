# Plano técnico de build para as Fases 2 e 3

## Parecer atual

O checkout está na branch `fase-1`, no commit `601541b`, com alterações locais fora do escopo desta entrega. A toolchain declarada e executada é Rust `1.95.0`, com edição 2024. O build usa dependências Git fixadas por revisão e depende do cache local ou de rede durante uma primeira resolução.

O portão atual não está verde nesta execução. `cargo fmt --all --check`, Clippy e a verificação de uma única versão de `egui` passaram. `cargo test --workspace` falhou em `si-ui::testes::pdf_escuro_usa_grafite`: o valor observado foi `#0D_11_17_FF`, mas o teste espera `#1E_24_2B_FF`. A mesma falha ocorre em modo offline. Nenhum instalador foi gerado e nenhum workflow foi alterado.

A entrada solicitada `PLANO_DE_FASES.md` não existe na raiz. A fonte efetiva é `docs/PLANO_DE_FASES.md`. `MANUAL.md` também não existe na raiz; o manual efetivo está em `docs/agentes/MANUAL.md`.

## Checks reproduzíveis do portão local

Executar na raiz do repositório, com a árvore e a revisão registradas:

```bash
git branch --show-current
git rev-parse HEAD
git status --short
rustc --version
cargo --version
```

O resultado esperado para esta fase é branch `fase-1` até o Juiz registrar `Manter`, commit explicitamente identificado, e `rustc`/`cargo` na série `1.95`. Alterações locais devem ser separadas da evidência histórica e não podem ser apresentadas como conteúdo do commit auditado.

O portão definido em `AGENTS.md` deve continuar sendo executado sem silenciar a decisão final:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash -n scripts/auditar.sh
./scripts/auditar.sh
```

`./scripts/auditar.sh` atualmente redireciona a saída dos três comandos para `/dev/null`. Ele deve ser usado como resumo, mas a investigação de uma falha deve repetir o comando individualmente para preservar a mensagem real. A checagem de `egui` atualmente é:

```bash
test "$(grep -c '^name = \"egui\"$' Cargo.lock)" = 1
```

Ela detecta duplicidade no lockfile, mas não prova compatibilidade visual nem que a API usada pelos módulos respeita os tokens atuais.

### Resultado desta auditoria

| Check | Resultado observado | Evidência ou pendência |
|---|---|---|
| `rustc --version` | Passou | `rustc 1.95.0 (59807616e 2026-04-14)` |
| `cargo --version` | Passou | `cargo 1.95.0 (f2d3ce0bd 2026-03-21)` |
| `cargo fmt --all --check` | Passou | Executado como parte de `scripts/auditar.sh` |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passou | Executado como parte de `scripts/auditar.sh` |
| `cargo test --workspace` | Falhou | `si-ui::testes::pdf_escuro_usa_grafite`; esperado `#1E242B`, observado `#0D1117` |
| `cargo test --workspace --offline` | Falhou | Mesma falha funcional; as dependências necessárias estavam no cache |
| uma versão de `egui` | Passou | O lockfile contém uma entrada nominal de `egui` |
| `bash -n scripts/auditar.sh` | Passou | Sintaxe shell válida |
| `cargo metadata --offline` | Passou | Workspace e dependências resolvidos no cache local |

O `cargo test` também emitiu avisos de patches não usados para `hayro-cmap`, `hayro-postscript`, `kurbo` e `linesweeper`. Esses avisos devem ser reconciliados antes de transformar o check em evidência de build limpo.

## Checks técnicos para a Fase 2

Os checks abaixo devem ser acrescentados somente quando o contrato correspondente existir. A execução deve produzir logs legíveis e classificar cada item como executado, não executado ou bloqueado.

1. **Toolchain fixa:** conferir `rust-toolchain.toml`, `Cargo.toml` e os manifests dos membros. Falhar se algum membro divergir de Rust `1.95` ou edição 2024 sem decisão registrada.
2. **Camadas:** usar `cargo tree -p <crate>` e inspeção dos manifests para garantir que `si-theme` não recebe dependências, serviços não dependem de `egui`/`si-ui`, e `si-ui` não depende de `si-db`. Esse check não deve ser substituído por busca ampla que gere falsos positivos em comentários ou documentação.
3. **Composição de comandos:** depois do ADR de comandos, testar que ribbon, menu, atalho e automação encaminham o mesmo ID estável. O build não pode declarar essa capacidade apenas porque a tela compila.
4. **i18n e mensagens:** verificar que mensagens de capacidade, erro e formato proibido vêm de `si-i18n`, em pt-BR. Recursos parciais ou inertes devem aparecer desabilitados ou com mensagem explícita.
5. **Ativos embutidos:** validar presença, licença, checksum e carregamento dos PNGs e fontes embutidos. O teste deve funcionar sem rede e sem caminhos absolutos do checkout.
6. **Tema e PDF:** corrigir ou decidir formalmente a divergência entre `si-theme` e `si-ui` antes de aceitar o portão. O teste precisa comprovar que o chrome usa o grafite definido e que os pixels da página PDF não são recoloridos.
7. **Acessibilidade:** executar testes de teclado, foco visível, nome/papel/estado e contraste nas telas reais. CI de Rust sozinho não substitui captura ou inspeção de acessibilidade.
8. **Comparação visual:** registrar resolução, DPI, estado de dados, captura de referência, captura atual e divergências por tela. Office/LibreOffice e comparação visual devem ficar identificados como evidência externa, não como resultado de `cargo test`.

## Checks técnicos para a Fase 3

Criar primeiro os contratos e fixtures previstos nos portões P1 e P2. Depois executar os checks por capacidade e por extensão:

```bash
cargo test --workspace --all-targets
cargo test -p <crate-do-adaptador> --test <teste-de-round-trip>
```

Cada capacidade marcada como `suportado` deve ter fixture sintética com origem/licença registrada e teste `abrir -> editar -> salvar -> reabrir`. O teste deve comparar somente propriedades cobertas pelo contrato e deve detectar perda silenciosa de estrutura.

A matriz mínima deve cobrir:

- DOCX: parágrafos, runs, propriedades de texto e estruturas não editadas dentro do contrato.
- XLSX: múltiplas abas, dimensões fora de `8x20`, valores, fórmulas e separadores brasileiros.
- PPTX: múltiplos slides, ordem, layouts e objetos não editados cobertos pelo contrato.
- PDF: contagem de páginas, navegação e somente estrutura/anotação cuja API e round-trip estejam comprovados.
- Entradas hostis: vazio, truncado, ZIP/XML/PDF inválido, extensão incompatível, destino existente, permissão insuficiente e diretório local não gravável.

Todo erro deve ser localizado, não causar pânico e não deixar saída parcial. `.doc`, `.xls` e `.ppt` devem ser rejeitados sem gerar saída. O build não deve anunciar ODF, modelos, edição de PDF, anotações, imagens, formas, gráficos, bookmarks ou assinatura sem teste e preservação correspondentes.

O portão também exige ida e volta em Microsoft Office e LibreOffice. Esse resultado deve registrar versão, arquivo, operação, mensagem de reparo e diferenças. Não deve ser inferido do sucesso do Cargo, de bytes válidos ou da reabertura no mesmo motor.

## CI existente e evolução controlada

O workflow atual (`.github/workflows/ci.yml`) tem um único job em `ubuntu-latest`, instala Rust `1.95` e chama `./scripts/auditar.sh`. Isso cobre apenas o portão local no ambiente Linux do runner. Não cobre fixtures, licenças, ativos, interoperabilidade, acessibilidade, Windows, instaladores ou máquina limpa.

Qualquer mudança futura em `.github/workflows/` deve ocorrer em PR próprio, conforme `AGENTS.md`. O desenho recomendado, depois que os contratos existirem, é separar:

- portão rápido de formato, Clippy, testes e unicidade de `egui`;
- fixtures e round-trips;
- auditoria de manifests, commits, licenças, `NOTICE` e ativos;
- build release Linux e execução offline em ambiente limpo;
- build Windows em runner Windows;
- evidências externas de Office/LibreOffice e comparação visual, marcadas como tais.

Cada job deve imprimir versões, preservar logs e identificar checks não executados. O uso de `dtolnay/rust-toolchain@master` deve ser avaliado para reprodutibilidade do instalador da toolchain; a versão do compilador continua fixada em `1.95` e não deve ser elevada nesta preparação.

## Offline/local e dependências

`cargo metadata --offline` e `cargo test --workspace --offline` demonstram somente que o cache atual contém o material necessário para este checkout. Os manifests ainda usam URLs Git para Craft, GridCraft, WordCraft, DeckCraft e PdfCraft. Um clone novo sem cache não é offline por construção.

Antes de distribuição, reconciliar as revisões efetivas entre `Cargo.toml`, `Cargo.lock`, `docs/THIRD_PARTY.md`, `docs/LICENCAS.md`, `NOTICE` e `scripts/importar-bases.sh`. Preservar os avisos de terceiros. Não adicionar `third_party/` por cópia informal. O script de importação contém efeitos de histórico e não deve ser chamado automaticamente por CI ou release.

Não há, nesta auditoria, código de rede obrigatório em runtime nos crates inspecionados. Isso não substitui um teste de execução sem rede. O teste futuro deve iniciar o binário em ambiente sem conectividade e verificar carregamento dos ativos e acesso aos dados locais.

## Empacotamento: fora do escopo atual

Não empacotar nesta rodada. Não há configuração de pacote no checkout. `dpkg-deb` está disponível, mas `cargo-deb`, `cargo-about`, `cargo-bundle`, NSIS e WiX não estão disponíveis. Não existem artefatos `.deb`, `.exe`, `.msi` ou AppImage em `target`.

A Fase 4 deve definir separadamente nome, versão, ícone, desktop entry, diretórios locais, associações, instalação, atualização, remoção, checksum, SBOM, `NOTICE` e execução em máquina limpa. A geração de `.deb` ou `.exe` não deve ser tratada como prova de suporte de formato nem iniciada antes dos portões P0, P1, P2 e dos testes de round-trip.

## Pendências bloqueadoras

- Corrigir ou alinhar a divergência do tema PDF que faz `si-ui::testes::pdf_escuro_usa_grafite` falhar; repetir o portão completo depois.
- Obter o veredito `Manter` da Fase 1 e registrar ida e volta real em Microsoft Office e LibreOffice.
- Reconciliar commits Git efetivos, lockfile, documentação de terceiros, `NOTICE` e ativos; manter GenOffice fora do build.
- Aprovar ADRs de comandos, capacidades, contrato de arquivo, preservação e salvamento seguro.
- Criar fixtures licenciadas e casos hostis antes de ampliar `scripts/auditar.sh`.
- Definir e publicar a matriz `suportado`/`parcial`/`não suportado` por extensão e operação.
- Implementar os testes de round-trip e os erros sem pânico, sem saída parcial e com mensagens pt-BR.
- Separar futuras alterações de CI em PR próprio e preservar logs sem declarar aprovação por compilação isolada.
- Produzir evidência visual e de acessibilidade conforme referência aprovada.
- Adiar empacotamento até a Fase 4 e até haver ambiente Linux/Windows limpo para validação.

## Escopo e evidência desta entrega

Arquivo criado apenas em `docs/agentes/fase-2-3/plano-build.md`. Não foram editados workflows, manifests, código, scripts de auditoria ou arquivos de empacotamento. Não houve commit, push ou geração de pacote.
