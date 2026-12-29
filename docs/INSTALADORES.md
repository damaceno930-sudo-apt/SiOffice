# Instaladores do SiOffice

## Objetivo e plataformas suportadas

A distribuição principal do SiOffice terá quatro artefatos nativos. Para Ubuntu, o formato `.deb` é obrigatório e constitui o único formato de instalação Linux documentado para essa plataforma:

| Plataforma | Arquitetura | Artefato planejado | Ambiente de construção recomendado |
|---|---:|---|---|
| Ubuntu | AMD64/x86_64 | **pacote `.deb` obrigatório** | runner Ubuntu x86_64 ou máquina Ubuntu da mesma família da imagem-alvo |
| Fedora | AMD64/x86_64 | pacote `.rpm` | runner Fedora x86_64 ou container Fedora da imagem-alvo |
| Windows 10 ou posterior | x64 | instalador `.msi` ou `.exe` assinado | runner Windows x64, compilação nativa MSVC |

O requisito de compatibilidade é **Ubuntu AMD64**, **Fedora AMD64** e **Windows 10 x64 ou posterior**. A versão exata de Ubuntu/Fedora deve ser fixada na matriz de release de cada versão do SiOffice; não se deve inferir compatibilidade de uma distribuição a partir de outra.

Para Ubuntu, não publicar `.rpm`, AppImage ou arquivo compactado como substituto do instalador principal. Esses formatos só podem ser considerados em uma decisão futura separada e não alteram o requisito de entrega `.deb`.

> Estado atual: o checkout ainda não contém scripts de empacotamento nem instaladores. O workflow existente (`.github/workflows/ci.yml`) executa somente `scripts/auditar.sh`. Este documento descreve a implementação planejada e os critérios de aceite; não declara artefatos já produzidos.

## Requisitos comuns

Toda compilação de release deve:

1. usar o commit exato publicado e `Cargo.lock` com `--locked`;
2. executar `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace`;
3. executar `./scripts/auditar.sh` antes do empacotamento;
4. produzir `SHA256SUMS` para os artefatos;
5. incluir `LICENSE`, `NOTICE` completo e os avisos de terceiros aplicáveis;
6. registrar versão do Rust, sistema operacional, arquitetura, commit Git e flags de build;
7. gerar o pacote em diretório limpo, sem incluir `target/`, `.git/`, fixtures de teste ou credenciais;
8. executar uma instalação e desinstalação reais em uma máquina/VM limpa da plataforma-alvo;
9. testar a abertura do binário, criação de um documento mínimo de cada módulo e encerramento sem erro;
10. assinar os artefatos somente em uma etapa separada, com segredo de release protegido no GitHub Actions.

A build de release não deve adicionar GenOffice, credenciais, arquivos temporários do LibreOffice ou qualquer conteúdo de `docs/agentes/fase-2-3/evidencias` ao instalador.

## Build comum do binário

Na raiz do checkout:

```bash
rustup show active-toolchain
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release --locked -p sioffice
```

O binário esperado é `target/release/sioffice` no Linux e `target/release/sioffice.exe` no Windows. Antes de empacotar, validar:

```bash
file target/release/sioffice
ldd target/release/sioffice       # Linux; registrar bibliotecas ausentes
./target/release/sioffice --version  # implementar/validar antes de tornar critério obrigatório
```

Se o comando `--version` ainda não existir no binário, a etapa deve registrar a limitação e usar o commit/manifest como identificação provisória; não se deve inventar uma saída de versão.

## Ubuntu AMD64 — pacote DEB

### Ambiente

Construir no mesmo baseline de Ubuntu definido para o release, ou em uma imagem/container compatível. Não usar um binário compilado em Fedora como pacote Ubuntu. Registrar:

- versão de Ubuntu;
- `uname -m` e `uname -a`;
- versão do Rust (`rustc --version --verbose`);
- bibliotecas de runtime instaladas;
- commit Git e hash do pacote.

As bibliotecas de desenvolvimento necessárias ao backend gráfico devem ser instaladas no ambiente de build conforme o backend efetivamente habilitado pelo `eframe` (`x11`/`wayland`). A lista final deve ser derivada por `ldd`/inspeção do binário e fixada no job; não declarar uma dependência sem testá-la.

### Empacotamento

O pacote deve instalar:

```text
/usr/bin/sioffice
/usr/share/applications/sioffice.desktop
/usr/share/icons/hicolor/.../sioffice.png ou SVG aprovado
/usr/share/doc/sioffice/LICENSE
/usr/share/doc/sioffice/NOTICE
/usr/share/doc/sioffice/README.md
```

A implementação deve escolher uma ferramenta de empacotamento reproduzível, preferencialmente `cargo-deb` ou uma etapa equivalente controlada no repositório. A versão da ferramenta precisa ser fixada no workflow. O `control` deve declarar arquitetura `amd64`, dependências reais de runtime e uma descrição que não prometa recursos ainda parciais.

Exemplo de sequência, depois que a configuração do pacote for adicionada ao projeto:

```bash
cargo install cargo-deb --version <versao-fixada> --locked
cargo deb --locked --no-build
sha256sum target/debian/*.deb > SHA256SUMS
```

O placeholder `<versao-fixada>` é intencional: a ferramenta não deve ser instalada sem uma versão escolhida e validada pelo projeto.

### Aceite Ubuntu

Em uma VM limpa da versão-alvo:

```bash
sudo apt install ./sioffice_<versao>_amd64.deb
sioffice
sudo apt remove sioffice
```

Registrar instalação, inicialização, criação de um DOCX/XLSX/PPTX/PDF mínimo, desinstalação e mensagens de erro. O teste deve ser repetido sem `sudo apt install` de dependências não declaradas pelo pacote; se uma dependência externa for necessária, ela deve estar no metadata do pacote.

## Fedora AMD64 — pacote RPM

### Ambiente

Construir em Fedora x86_64 da versão-alvo ou em container Fedora equivalente. Registrar versão de Fedora, kernel, `uname -m`, Rust, commit e dependências gráficas de runtime.

### Empacotamento

O pacote deve instalar os mesmos arquivos funcionais do DEB, usando a convenção RPM e `%post`/`%postun` somente quando forem realmente necessários. A arquitetura declarada deve ser `x86_64`. A implementação deve escolher uma ferramenta reproduzível e fixada, como `cargo-rpm` ou uma especificação RPM mantida no repositório.

Exemplo de sequência, depois que a configuração RPM for adicionada:

```bash
cargo install cargo-rpm --version <versao-fixada> --locked
cargo rpm build --release
sha256sum target/release/rpmbuild/RPMS/x86_64/*.rpm > SHA256SUMS
```

Não usar o comando acima como prova de funcionamento antes de adicionar e testar a configuração RPM. Dependências de runtime precisam ser verificadas no pacote e em uma VM limpa.

### Aceite Fedora

Em uma VM limpa da versão-alvo:

```bash
sudo dnf install ./sioffice-<versao>.x86_64.rpm
sioffice
sudo dnf remove sioffice
```

Verificar abertura, criação dos quatro tipos mínimos, presença de `LICENSE`/`NOTICE`, atualização para uma versão posterior e remoção sem deixar o executável ou o desktop entry para trás.

## Windows 10+ x64 — instalador

### Ambiente e target

A compilação deve ser nativa em runner Windows x64 usando o target MSVC:

```powershell
rustup toolchain install 1.95.0-x86_64-pc-windows-msvc
rustup default 1.95.0-x86_64-pc-windows-msvc
cargo build --release --locked -p sioffice
```

A configuração atual de `eframe` precisa ser validada no Windows antes de fixar o workflow: os recursos gráficos `x11` e `wayland` presentes no manifest são específicos de Linux e podem exigir condicionamento por target. A correção deve ser feita no `Cargo.toml` antes de chamar o instalador Windows de suportado; não mascarar uma falha de compilação no CI.

### Formato do instalador

Escolher um formato principal:

- **MSI:** preferível para instalação administrada e inventário corporativo; usar WiX Toolset com versão fixada.
- **EXE:** aceitável para instalação simples; usar NSIS ou ferramenta equivalente com versão fixada.

O instalador deve:

- instalar o executável em `Program Files\SiOffice`;
- criar atalho no menu Iniciar, sem criar atalho na área de trabalho por padrão;
- registrar desinstalador;
- incluir `LICENSE`, `NOTICE` e documentação;
- não exigir privilégios administrativos além do necessário para `Program Files`;
- preservar configurações do usuário durante atualização e removê-las somente em desinstalação completa explicitamente escolhida;
- rejeitar ou tratar corretamente instalação sobre uma versão em execução;
- ter versão, publisher e identificador de upgrade estáveis.

### Aceite Windows

Em uma VM limpa do Windows 10 x64 e em uma versão posterior suportada:

1. instalar o pacote sem ferramentas de desenvolvimento;
2. iniciar pelo menu Iniciar;
3. criar um documento mínimo em cada módulo;
4. abrir e salvar uma saída `.docx`, `.xlsx`, `.pptx` e `.pdf` quando o recurso estiver disponível;
5. atualizar para uma versão posterior;
6. desinstalar e confirmar a remoção do programa;
7. verificar o Event Viewer e o código de saída do instalador;
8. registrar se o Windows Defender ou SmartScreen sinalizar o artefato;
9. validar assinatura Authenticode antes da publicação pública.

Não declarar suporte a Windows 10 até que essa sequência seja executada em uma VM Windows 10 x64 real.

## GitHub Actions — desenho do pipeline de release

O workflow futuro deve separar validação de empacotamento:

```text
ci.yml
  └─ fmt, clippy, testes, auditoria

release-installers.yml
  ├─ build-ubuntu-amd64 → .deb → smoke test → SHA256SUMS
  ├─ build-fedora-amd64 → .rpm → smoke test → SHA256SUMS
  ├─ build-windows-x64 → .msi/.exe → smoke test → SHA256SUMS
  ├─ validação de NOTICE/LICENSE
  ├─ assinatura (somente em tag e ambiente protegido)
  └─ publicação de release (somente após aprovação)
```

O job de publicação deve rodar apenas em tag de release aprovada. Pull requests podem compilar e testar, mas não podem assinar nem publicar. Os artefatos intermediários devem ser retidos com prazo definido e os logs devem informar plataforma, imagem, toolchain, commit e hashes.

Antes de adicionar `release-installers.yml`, o projeto precisa ter:

1. configuração DEB e RPM testada;
2. condicionamento de dependências Linux/Windows no Cargo;
3. `LICENSE`/`NOTICE` completo e inventário de ativos aprovado;
4. ferramenta de instalador escolhida e fixada;
5. smoke tests automatizados e uma evidência manual por plataforma;
6. segredo de assinatura configurado fora do repositório.

## Estado e próximos passos

Esta documentação foi sincronizada com o estado observado em 29/12/2026. O próximo trabalho de implementação é um commit separado para a matriz de targets e para o condicionamento do `Cargo.toml`, seguido por configuração DEB/RPM/Windows e somente depois pelo workflow de release. Até esses itens serem executados, a distribuição deve ser tratada como **não liberada**.
