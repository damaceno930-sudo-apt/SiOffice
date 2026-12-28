# Agente 6 — build, CI, integração e empacotamento futuro

**Escopo da rodada:** levantamento técnico executável das Fases 2 e 3, com foco em build, CI, integração do workspace e preparação de empacotamento. Nenhum arquivo de código compartilhado foi alterado; não houve commit nem push.

## 1. Parecer executivo

**Status: BLOQUEADO para liberação das Fases 2 e 3 e para empacotamento.**

O checkout está na branch `fase-1`, no commit `601541b` (`feat: renderizar páginas PDF no SiPDF`). A toolchain declarada e efetivamente utilizada é Rust/Cargo `1.95.0`; o portão local `./scripts/auditar.sh` passou com zero falhas:

- `cargo fmt --all --check`: aprovado;
- `cargo clippy --workspace --all-targets -- -D warnings`: aprovado;
- `cargo test --workspace`: aprovado;
- verificação de uma única versão de `egui`: aprovada.

Isso confirma apenas a saúde técnica básica do workspace atual. Não confirma os portões visuais da Fase 2, edição/preservação da Fase 3, interoperabilidade com Microsoft Office/LibreOffice, acessibilidade, origem/licença de ativos, instalação offline ou geração de instaladores.

O CI existente (`.github/workflows/ci.yml`) é mínimo: checkout, Rust 1.95 e execução do script de auditoria em `ubuntu-latest`. Não há jobs separados para integração, matriz de plataformas, auditoria de licenças, inspeção de ativos, fixtures, interoperabilidade ou empacotamento. Não há configuração para `.deb`, `.exe`, `.msi`, AppImage, artefatos de release, assinatura, checksum, associação de arquivos ou teste em máquina limpa.

O workspace possui somente o binário `apps/sioffice` e quatro crates de suporte (`si-i18n`, `si-db`, `si-theme`, `si-ui`). Os motores Craft entram como dependências Git fixadas diretamente em `apps/sioffice/Cargo.toml`; a árvore `third_party/` documentada não existe no checkout. O aplicativo embute PNGs e fontes com `include_bytes!`/`include_image!`, o que favorece distribuição offline, mas ainda não há inventário operacional que associe cada ativo a origem, licença, uso em runtime e destino do pacote.

## 2. Estado real observado

### 2.1 Workspace e toolchain

- Workspace Rust com edição 2024, versão mínima Rust 1.95 e licença Apache-2.0 no `Cargo.toml` raiz.
- Membros atuais: `apps/sioffice`, `crates/servicos/si-i18n`, `crates/servicos/si-db`, `crates/ui/si-theme` e `crates/ui/si-ui`.
- `rust-toolchain.toml` fixa `1.95` e os componentes `rustfmt` e `clippy`.
- `si-db` usa `rusqlite` com feature `bundled`, uma boa base para operação local sem depender de SQLite instalado no sistema.
- O binário usa `eframe`/`egui` 0.37, com `glow`, X11 e Wayland. O CI só valida Linux; Windows não é compilado no workflow.
- Não há perfil `[profile.release]`, metadados de repositório/descrição/autores, `build.rs`, `xtask`, `Makefile`, `justfile` ou convenção de diretório `dist/`/`release/`.

### 2.2 CI e portão

O workflow atual tem apenas um job em `ubuntu-latest`:

```yaml
- uses: actions/checkout@v4
- uses: dtolnay/rust-toolchain@master
  with:
    toolchain: 1.95
- run: ./scripts/auditar.sh
```

O script `scripts/auditar.sh` redireciona a saída dos comandos para `/dev/null`, portanto informa somente `OK`/`FALHA` e não preserva logs detalhados como artefato. A checagem de `egui` usa `grep` em `Cargo.lock`, uma proteção útil contra duplicação, mas não existe verificação equivalente de licenças, ativos, fixtures, binário executável ou reprodutibilidade.

O workflow é acionado em `push` e `pull_request`, mas não há `permissions` explícitas, cache de Cargo, chave de dependências, timeout, upload de logs, retenção de artefatos ou job de release. Conforme `AGENTS.md`, mudanças futuras em `.github/workflows/` devem ocorrer em PR próprio.

### 2.3 Integração do aplicativo

`apps/sioffice/src/main.rs` compõe os quatro módulos dentro de um único binário e embute `apps/sioffice/assets/sioffice.png` como ícone de janela. `inicio.rs` embute imagens e fontes (`inter.ttf` e `jakarta.ttf`) em tempo de compilação. Isso evita dependência de caminhos externos para esses recursos, mas exige que o inventário de licença e a inspeção do binário façam parte do release.

A criação de arquivo em `apps/sioffice/src/arquivo.rs` usa `OpenOptions::create_new`, portanto não sobrescreve destinos existentes. Ainda não existe contrato integrado de abrir, salvar, salvar como, confirmação de substituição, escrita atômica, backup ou recuperação. O shell também não liga os recentes do `si-db` à tela inicial.

Os botões da ribbon são em grande parte decorativos e estão em `main.rs`; não há registro comum de comandos, CLI/MCP, IDs estáveis, matriz de capacidades ou teste que prove o mesmo comportamento por clique, menu, atalho e automação. Isso afeta diretamente o critério da Fase 2 e impede que o CI declare integração concluída.

### 2.4 Dependências de terceiros e licenças

`apps/sioffice/Cargo.toml` fixa commits Git para WordCraft, GridCraft, DeckCraft e PdfCraft. Os commits efetivos do manifesto não coincidem integralmente com os commits listados em `docs/THIRD_PARTY.md`/`scripts/importar-bases.sh` (em especial WordCraft, DeckCraft e PdfCraft). A documentação afirma que `third_party/` contém cópias/subtrees, mas o diretório não existe no checkout; o build depende das URLs Git e do cache de Cargo.

`NOTICE` contém apenas o copyright do SiOffice. `docs/LICENCAS.md` é um inventário agregado de `cargo metadata`, mas não cobre fontes, ícones, dicionários, NOTICE transitivos ou o ativo `LICENSE_FOXIT` citado nos laudos anteriores. Antes de distribuir, é obrigatório reconciliar commit, licença e NOTICE de todas as dependências efetivas e decidir se o arquivo transitivo é empacotado.

`scripts/importar-bases.sh` termina com `git commit` e adiciona um submódulo GenOffice. Isso conflita com o levantamento controlado desta rodada e é arriscado como ferramenta de integração automática: não deve ser chamado por CI/release sem uma opção explícita, árvore limpa e autorização para modificar o histórico. O GenOffice permanece somente referência e não pode entrar no build.

### 2.5 Empacotamento

Não existe configuração ou artefato de instalador no repositório. No ambiente atual, `dpkg-deb` está disponível, mas `cargo-deb`, `cargo-about`, `cargo-bundle`, NSIS (`makensis`) e WiX (`candle`/`light`) não estão disponíveis. Também não existem `.deb`, `.exe` ou `.msi` produzidos em `target`.

A promessa do Manual (`.deb` e `.exe`) não é atendível ainda. A geração de `.exe` exige job Windows ou cross-compilação com toolchain e bibliotecas nativas equivalentes; o workflow Linux sozinho não prova execução Windows. A instalação em máquina limpa ainda depende de definição de nome de pacote, versão, ícone, desktop entry, diretórios de dados/configuração, associações, desinstalação, upgrade e política de assinatura.

## 3. Lacunas das Fases 2 e 3 relevantes a build/integração

### Fase 2 — telas iguais aos protótipos

1. Não há job ou artefato de captura visual na resolução dos protótipos. O CI não compara shell, ribbon dos três editores ou layout do SiPDF.
2. Não há teste de ativos em runtime: o uso efetivo dos SVGs/PNGs não é verificado, nem há validação de que ícones de aplicativo, PDF, documentos e modelos usam o `S` aprovado.
3. Não há teste de fontes embutidas, origem OFL, carregamento em ambiente limpo ou fallback determinístico.
4. Não há teste de teclado, foco, nome/papel/estado, contraste dos estados reais ou sinalização não baseada somente em cor.
5. Textos continuam literais nos módulos, sem contrato verificável com `si-i18n`.
6. O SiPDF ainda não tem barra dupla, miniaturas/estrutura e inspetor previstos no Manual.
7. Os comandos da ribbon não possuem IDs estáveis nem despacho comum; recursos ainda não implementados são anunciados como se fossem ações.

### Fase 3 — edição essencial

1. O CI não executa matriz de fixtures por extensão/operação nem testes de round-trip.
2. DOCX é reduzido a texto simples e perde runs/estilos/tabelas; ODT e modelos não demonstram caminho funcional.
3. XLSX usa grade limitada e primeira aba; estilos, múltiplas abas, ODS/CSV/modelos e casos hostis de fórmula não estão cobertos.
4. PPTX é reduzido a título/corpo; objetos, imagens, layouts e notas não são preservados; ODP/modelos não estão cobertos.
5. PDF permite validar/renderizar/navegar, mas não demonstra edição persistível, anotações, estrutura/bookmarks, assinatura ou formulários.
6. Não há evidência de abrir saídas no Microsoft Office e no LibreOffice, exigida pelo portão anterior.
7. Não há teste de arquivos corrompidos/truncados, extensão incompatível, arquivo vazio, falta de permissão, destino existente ou ausência de saída parcial.
8. Não há matriz de capacidade publicada para diferenciar `suportado`, `parcial` e `não suportado` em UI, CLI e automação.

## 4. Arquivos exatos a alterar em rodadas futuras

### P0 — contratos e evidência

- `/home/ubuntu/SiOffice/.github/workflows/ci.yml`: separar jobs de qualidade, integração, licenças/ativos, build Linux e build Windows; anexar logs e artefatos; manter alteração em PR próprio.
- `/home/ubuntu/SiOffice/scripts/auditar.sh`: preservar o portão atual e adicionar apenas verificações reproduzíveis já respaldadas por fixtures/matrizes; não substituir inspeção visual.
- `/home/ubuntu/SiOffice/Cargo.toml`: adicionar metadados de pacote, perfis de release e, quando definidos, crates de contratos/serviços; não adicionar dependência sem licença compatível registrada.
- `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml`: definir metadados do binário, `description`, `repository`, `readme`, versão e eventualmente features de plataforma; manter commits upstream reconciliados.
- `/home/ubuntu/SiOffice/rust-toolchain.toml`: manter Rust 1.95 até decisão documentada; validar a mesma versão nos jobs.
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md` e `/home/ubuntu/SiOffice/docs/DECISOES.md`: registrar contratos de comando, capacidades, salvamento seguro, diretórios por SO e estratégia de release.

### P1 — integração funcional

- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`: trocar ribbons inline por componentes/registro de comandos e integrar ciclo de vida de abertura/salvamento.
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`: contrato tipado de abrir/salvar/salvar como, overwrite confirmado, escrita atômica, backup e erros localizados.
- `/home/ubuntu/SiOffice/apps/sioffice/src/inicio.rs`: recentes reais via `si-db`, configuração de diretório por plataforma e ações de shell.
- `/home/ubuntu/SiOffice/apps/sioffice/src/texto.rs`, `planilha.rs`, `apresentacao.rs`, `pdf.rs`: adaptadores sem lógica de build/empacotamento na UI, matriz de capacidades e round-trip por recurso.
- `/home/ubuntu/SiOffice/crates/servicos/si-db/src/lib.rs`: persistência integrada de recentes/configuração, se os contratos do shell exigirem novas operações.
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`: mensagens de build/arquivo/erro/capacidade usadas também em CLI/automação.
- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs` e `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`: tokens e componentes que serão alvo de captura visual e testes de acessibilidade.

### P2 — release e conformidade

- `/home/ubuntu/SiOffice/docs/THIRD_PARTY.md`, `/home/ubuntu/SiOffice/docs/LICENCAS.md`, `/home/ubuntu/SiOffice/NOTICE`: reconciliar commits reais, licenças transitivas, fontes, SVG/PNG e `LICENSE_FOXIT`.
- `/home/ubuntu/SiOffice/scripts/importar-bases.sh`: remover o commit implícito ou separar importação de alteração de histórico; tornar o comportamento seguro para CI.
- `/home/ubuntu/SiOffice/assets/identidade/` e `/home/ubuntu/SiOffice/apps/sioffice/assets/`: catalogar origem, licença, checksum/versão, uso e destino no pacote.
- `/home/ubuntu/SiOffice/packaging/` (novo diretório recomendado): manifestos `.deb` e Windows, desktop entry, ícones PNG/SVG/ICO, associações, scripts de instalação/desinstalação e arquivos de licença.
- `/home/ubuntu/SiOffice/tests/fixtures/` (novo diretório recomendado): fixtures sintéticas licenciadas, matrizes de capacidades, casos hostis e resultados de interoperabilidade.
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/`: logs de CI, capturas comparativas, matriz de formatos, laudos de instalação e evidências Office/LibreOffice.

## 5. Entregas prioritárias

1. **Bloqueio formal e evidência da Fase 1:** obter o veredito `Manter` exigido pelo plano e registrar abertura/saída no Office e LibreOffice, com versões, arquivos, mensagens de reparo e logs.
2. **Reconciliar dependências e licenças:** alinhar `Cargo.toml`, `Cargo.lock`, `docs/THIRD_PARTY.md`, `scripts/importar-bases.sh`, `NOTICE` e a existência (ou não) de `third_party/`; não empacotar antes dessa decisão.
3. **Contratos comuns:** definir IDs de comandos, matriz de capacidades, contrato de arquivo e política de salvamento; fazer UI, CLI/MCP e automação chamarem o mesmo serviço.
4. **Fixtures e testes de integração:** criar corpus mínimo próprio para DOCX/XLSX/PPTX/PDF, entradas hostis e testes abrir → editar → salvar → reabrir, sem declarar suporte onde houver perda.
5. **CI em camadas:** manter o job rápido do portão e adicionar integração, licenças/ativos, fixtures, build release Linux e build Windows; publicar binários e logs somente após os testes passarem.
6. **Empacotamento Linux:** escolher ferramenta/manifesto, gerar `.deb` em ambiente controlado, instalar em container/máquina limpa, verificar execução offline, ícone, desktop entry, associações, desinstalação e upgrade.
7. **Empacotamento Windows:** usar runner Windows para compilar e gerar `.exe`/instalador; testar associações, ícones, diretórios de dados, desinstalação e execução sem rede.
8. **Reprodutibilidade e distribuição:** gerar SHA-256, versão derivada do manifesto/tag, SBOM/inventário de licenças, NOTICE no pacote e política de assinatura; não publicar sem aprovação explícita.
9. **Evidência visual e acessibilidade:** capturar shell e quatro módulos na resolução aprovada, anexar divergências e registrar navegação por teclado, foco, semântica e contraste.

## 6. Riscos e dependências

- **Portão de fases:** Fase 2 só começa após `Manter` da Fase 1; o checkout não contém a evidência Office/LibreOffice.
- **Dependências Git e rede:** o build limpo depende de acesso às URLs e commits upstream; para distribuição reprodutível é necessário espelho/subtree ou política explícita de cache, sem duplicar código antes de resolver licenças.
- **Divergência de commits:** documentos e manifesto resolvem versões diferentes dos motores; um pacote pode conter código diferente do inventário legal.
- **Ativo transitivo Foxit:** verificar se `hayro-interpret/assets/LICENSE_FOXIT` chega ao binário/pacote e atualizar NOTICE ou remover/substituir o caminho antes de distribuição.
- **Plataformas nativas:** X11/Wayland e dependências gráficas do `eframe` precisam ser validadas em Linux limpo; Windows precisa de runner e toolchain próprios.
- **Fontes e ícones embutidos:** `include_bytes!` reduz dependências de runtime, mas não elimina obrigação de licença, atribuição e inspeção de conteúdo.
- **SQLite:** `rusqlite` bundled evita dependência externa, mas requer teste de versão mínima do sistema de arquivos e diretório gravável para banco/configuração.
- **Salvamento inseguro/incompleto:** `create_new` impede sobrescrita mas ainda não constitui fluxo de salvar; empacotar antes do contrato pode cristalizar mensagens e comportamento incorretos.
- **Falsa capacidade:** comandos decorativos podem ser interpretados como recursos entregues; o CI deve testar estado de capacidade e mensagem explícita.
- **Sem assinatura:** artefatos sem assinatura/checksum e sem teste de máquina limpa não devem ser tratados como prontos para distribuição.
- **Escopo de CI:** capturas visuais e Office/LibreOffice podem depender de ambientes externos; devem ser jobs/relatórios explicitamente marcados, nunca ocultados como `cargo test`.

## 7. Critérios de aceite executáveis

### Build e CI

- `rustc --version` e `cargo --version` reportam Rust 1.95 nos jobs suportados.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `./scripts/auditar.sh` passam sem silenciar erros.
- O CI publica logs legíveis e identifica claramente testes não executados; não declara verde apenas por compilação.
- O binário release inicia em ambiente limpo/offline e carrega ícone/fontes embutidos sem arquivo auxiliar inesperado.
- A matriz de dependências/licenças efetiva coincide com `Cargo.lock`, commits fixados, NOTICE e ativos usados.

### Fase 2

- Há capturas do shell, SiTexto, SiPlanilhas, SiApresentação e SiPDF na mesma resolução dos protótipos, com todas as divergências listadas.
- Ribbon, menu, atalho e automação usam o mesmo ID estável; ações não implementadas aparecem desabilitadas ou com mensagem pt-BR.
- Contraste, foco, teclado, nome/papel/estado e sinalização não cromática são testados nos estados reais.
- O SiPDF tem chrome escuro, barra dupla, painel lateral e inspetor conforme protótipo, sem recolorir páginas do documento.

### Fase 3

- Cada extensão e operação está na matriz como `suportado`, `parcial` ou `não suportado`.
- Cada recurso `suportado` tem fixture e teste abrir → editar → salvar → reabrir, incluindo entradas hostis e ausência de saída parcial em erro.
- Saídas declaradas no portão abrem no Microsoft Office e LibreOffice sem reparo inesperado; versões e evidências ficam registradas.
- Arquivos inválidos, sem permissão, truncados, vazios ou com extensão incompatível retornam erro localizado sem panic.

### Instaladores futuros

- `.deb` é instalado em Ubuntu limpo, executa offline, registra desktop entry/ícone e associa `.docx`, `.odt`, `.xlsx`, `.ods`, `.pptx`, `.odp`, `.pdf` e modelos conforme capacidade publicada.
- Instalador Windows é produzido em runner Windows, instala/desinstala sem rede, registra ícones e associações e não depende de caminhos do checkout.
- Ambos incluem licença/NOTICE necessários, versão, checksum e relatório de dependências; upgrade e rollback têm comportamento definido.
- Os pacotes não incluem GenOffice nem código/ativos não aprovados, e não prometem formatos proibidos (`.doc`, `.xls`, `.ppt`).

## 8. Testes planejados

1. Regressão do portão oficial na toolchain declarada, com logs preservados.
2. `cargo build --workspace --release` em Linux e Windows, seguido de execução do binário em ambiente limpo.
3. Teste de matriz de dependências: `Cargo.toml`/`Cargo.lock`/commits upstream versus `THIRD_PARTY.md`, `LICENCAS.md` e `NOTICE`.
4. Inspeção de binário/artefato para comprovar que ícone e fontes embutidos carregam sem rede e sem caminhos absolutos.
5. Testes de contrato de comandos, capacidades e mensagens localizadas por clique, menu, atalho e CLI/MCP quando disponível.
6. Testes de round-trip para fixtures de DOCX, XLSX, PPTX e PDF; incluir múltiplas abas/slides/páginas, formatação, objetos, metadados e dados desconhecidos.
7. Testes hostis: bytes aleatórios, ZIP/XML/PDF truncados, arquivo vazio, extensão errada, destino existente, falta de permissão e diretório de configuração não gravável.
8. Testes de abertura das saídas no Microsoft Office e LibreOffice com registro de versões, reparos e diferenças.
9. Testes visuais de captura na resolução aprovada e inspeção de foco/ordem de tabulação/semântica/contraste.
10. Teste de empacotamento `.deb` em container/máquina limpa: instalação, execução, associação, upgrade, desinstalação e ausência de rede.
11. Teste de instalador Windows em runner/VM limpa: instalação, execução offline, associações, ícones, upgrade e desinstalação.
12. Verificação de SHA-256, conteúdo de NOTICE, SBOM/inventário e ausência do GenOffice nos artefatos finais.
13. Teste de `scripts/importar-bases.sh` em modo somente verificação, garantindo que CI não faça commit nem altere histórico.

## 9. Conclusão

A base atual é tecnicamente compilável e o portão mínimo está verde, mas o Agente 6 não pode declarar integração concluída nem iniciar empacotamento. A ordem segura é: fechar Fase 1 com evidência externa; reconciliar upstream/licenças/ativos; definir contratos e capacidades; entregar testes de round-trip e UI/acessibilidade; ampliar CI; somente então gerar e validar `.deb` e `.exe` em ambientes limpos. O próximo laudo deve distinguir explicitamente o que foi executado em Linux, Windows, Office, LibreOffice e inspeção visual, sem promover o job atual de Cargo a prova de distribuição.

## 10. Arquivos revisados

- `/home/ubuntu/SiOffice/docs/PLANO_DE_FASES.md`
- `/home/ubuntu/SiOffice/docs/agentes/MANUAL.md`
- `/home/ubuntu/SiOffice/AGENTS.md`
- `/home/ubuntu/SiOffice/.github/workflows/ci.yml`
- `/home/ubuntu/SiOffice/Cargo.toml`
- `/home/ubuntu/SiOffice/Cargo.lock`
- `/home/ubuntu/SiOffice/rust-toolchain.toml`
- `/home/ubuntu/SiOffice/scripts/auditar.sh`
- `/home/ubuntu/SiOffice/scripts/importar-bases.sh`
- `/home/ubuntu/SiOffice/apps/sioffice/Cargo.toml`
- `/home/ubuntu/SiOffice/apps/sioffice/src/main.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/arquivo.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/inicio.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/texto.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/planilha.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/apresentacao.rs`
- `/home/ubuntu/SiOffice/apps/sioffice/src/pdf.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-db/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/servicos/si-db/migracoes/0001_inicial.sql`
- `/home/ubuntu/SiOffice/crates/servicos/si-i18n/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-theme/src/lib.rs`
- `/home/ubuntu/SiOffice/crates/ui/si-ui/src/lib.rs`
- `/home/ubuntu/SiOffice/docs/ARQUITETURA.md`
- `/home/ubuntu/SiOffice/docs/FRONTEND.md`
- `/home/ubuntu/SiOffice/docs/DECISOES.md`
- `/home/ubuntu/SiOffice/docs/THIRD_PARTY.md`
- `/home/ubuntu/SiOffice/docs/LICENCAS.md`
- `/home/ubuntu/SiOffice/NOTICE`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/01-arquitetura.md`
- `/home/ubuntu/SiOffice/docs/agentes/fase-2-3/05-qa.md`
- ativos em `/home/ubuntu/SiOffice/assets/identidade/` e `/home/ubuntu/SiOffice/apps/sioffice/assets/`

## 11. Evidências executadas nesta rodada

- `git status --short --branch`: `fase-1...origin/fase-1`, com apenas `docs/agentes/fase-2-3/` não rastreado pelos relatórios desta rodada.
- `git log --oneline --decorate -12`: HEAD `601541b`; fase 0 fechada em `f14faae`.
- `rustc --version`: `rustc 1.95.0 (59807616e 2026-04-14)`.
- `cargo --version`: `cargo 1.95.0 (f2d3ce0bd 2026-03-21)`.
- `./scripts/auditar.sh`: `OK formatação`, `OK clippy`, `OK testes`, `OK uma só versão do egui`, `Falhas: 0`.
- Ferramentas de empacotamento encontradas: `/usr/bin/dpkg-deb`.
- Ferramentas não encontradas: `cargo-deb`, `cargo-about`, `cargo-bundle`, `makensis`, `wix`, `candle`, `light`.
- Artefatos `.deb`, `.exe` e `.msi`: nenhum encontrado em `target`.
