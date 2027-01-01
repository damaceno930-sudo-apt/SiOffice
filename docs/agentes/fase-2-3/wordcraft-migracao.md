# Migração da base WordCraft

## Estado desta etapa

O SiOffice já reutilizava `wordcraft-doc` e `wordcraft-docx`, mas o módulo SiTexto expunha somente um campo de caminho digitado manualmente, leitura simplificada e um editor de texto corrido. Nesta etapa, a interface ganhou diálogos nativos de **Abrir** e **Salvar como** (`rfd`), e a abertura continua preservando o modelo DOCX quando o conteúdo não é alterado.

O protótipo HTML dos editores não foi localizado no checkout, nas branches disponíveis nem no histórico recuperado. A referência visual disponível continua sendo a tela inicial implementada em `apps/sioffice/src/inicio.rs`, os tokens de `si-theme` e a documentação de `docs/FRONTEND.md`.

## WordCraft completo localizado

A revisão `e9eecb18a2bb6430f630fa8cd52a4695115437cc` contém, além de `wordcraft-doc` e `wordcraft-docx`:

- `wordcraft-engine`: sessão, comandos, I/O por extensão, undo/redo e estado de edição;
- `wordcraft-layout` e `wordcraft-render`: paginação, layout e renderização do documento;
- `wordcraft-ui-egui`: ribbon, canvas, seleção, acessibilidade, diálogos e fluxo completo de arquivos;
- `apps/wordcraft`: host desktop e ciclo de vida do runtime Craft.

A integração correta do `WordApp` não é uma chamada isolada de widget. Ela exige instalar o runtime `craft::ui::shell::embed`, um `Host`, `Services`, `Session` e o ciclo `frame_input -> logic -> ui`.

## Bloqueio de integração identificado

Adicionar `wordcraft-engine` ao app SiOffice puxa `wordcraft-pdf` e `craft-libs` na revisão `c09cc994ba803972cbf7ae7f0c911035a6f43ce4`. O workspace SiOffice já usa outra revisão de `craft-pdf` (`7c33613bb36839aa0d4a471174e29d14babd4b26`) para a família PdfCraft. Em Rust 1.97, a compilação falha porque a primeira revisão espera APIs de `krilla`/`SerializeSettings` que não existem na combinação resolvida pelo workspace. Em Rust 1.95, o conjunto WordCraft também puxa `parlance 0.1.2`, que exige Rust 1.96.

Não foi aplicado patch local em crates de terceiros nem alterada a revisão fixada do WordCraft para mascarar o problema. A próxima etapa deve escolher uma destas soluções verificáveis:

1. alinhar toda a família Craft/PdfCraft para um conjunto de revisões compatível e testar o workspace completo;
2. separar o SiTexto/WordCraft em um crate ou binário com lockfile próprio, mantendo o shell SiOffice como host;
3. extrair um adaptador de `wordcraft-engine` sem o backend PDF, somente se o upstream aceitar essa separação de feature/dependência.

Até essa decisão, o branch deve permanecer compilável com os leitores WordCraft já existentes e não prometer que o `WordApp` completo foi embutido.
