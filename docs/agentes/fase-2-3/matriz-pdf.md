# Matriz de capacidades do SiPDF — Fases 2 e 3

**Data do levantamento:** 28/12/2026  
**Checkout:** `/home/ubuntu/SiOffice`  
**Branch/HEAD:** `fase-1`, `601541b` (`feat: renderizar páginas PDF no SiPDF`)  
**Escopo:** registrar somente capacidades observadas no checkout e os critérios necessários para promover cada uma. Este documento não habilita código, não aprova dependências e não fecha nenhuma fase.

## Classificação usada

- **Suportado:** a fatia descrita existe no checkout e tem evidência de teste local correspondente.
- **Parcial:** a operação existe apenas para uma fatia limitada, ou falta evidência para generalizar o resultado a PDFs externos e estruturas não testadas.
- **Não suportado:** não há modelo, comando ou escrita comprovada. A UI, a CLI ou a automação devem manter o recurso desabilitado ou informar a limitação localizada.

A classificação vale para a operação descrita, não para a extensão `.pdf` em abstrato. Validar bytes ou renderizar uma página não comprova edição, preservação, anotações, bookmarks ou salvamento do documento aberto.

## Matriz atual por operação

| Extensão e operação | Estado atual | O que funciona de fato | Evidência no checkout | Limite e mensagem de produto |
|---|---|---|---|---|
| `.pdf` — validar entrada | Parcial | `pdfcraft_create::source_kind("arquivo.pdf", bytes)` reconhece a entrada como PDF. | `apps/sioffice/src/pdf.rs`, função `validar`; teste `gera_e_abre_pdf_com_acentos`. | O teste usa PDF gerado localmente. Ainda faltam fixtures externas, vazias, truncadas, corrompidas e com extensão incompatível. Não tratar bytes aceitos pelo parser como prova de preservação. |
| `.pdf` — abrir para leitura | Parcial | `Pdf::carregar` valida os bytes, cria `PageRenderer`, obtém a contagem de páginas e renderiza a primeira página. | `Pdf::carregar` e `abrir` em `apps/sioffice/src/pdf.rs`. | O estado guarda bytes e renderizador, não um modelo PDF editável, catálogo, metadados ou estrutura. Informar que o documento foi aberto somente para leitura quando a capacidade de preservação não estiver comprovada. |
| `.pdf` — renderizar página | Suportado na fatia atual | Renderização raster de uma página carregada, com escala e textura egui. A primeira página do PDF gerado retorna pixels não vazios. | `renderizar`, `PageRenderer`, `RenderRequest { kind: Pixels }`; teste `gera_e_renderiza_primeira_pagina`. | A evidência cobre a fatia atual e a primeira página gerada. Antes de ampliar o estado, testar todas as páginas, escalas, páginas vazias, rotação, caixas de recorte e erros de renderização. O tema não pode recolorir os pixels da página. |
| `.pdf` — navegar anterior/próxima | Suportado na fatia atual | `pagina_atual` muda pelos botões “Página anterior” e “Próxima página”; os limites desabilitam o botão correspondente. | `Pdf::mostrar`, campos `pagina_atual` e `total_paginas`. | Não há seleção direta por número, miniatura ou teclado. A navegação atual não implica estrutura, seleção persistível ou edição. |
| `.pdf` — ir para página por número | Não suportado | Não existe comando nem campo de página que execute essa operação. | Ausência de operação em `pdf.rs`; o ADR-0022 apenas reserva o ID `pdf.ir_para_pagina`. | Manter desabilitado até haver contrato, validação de limites, comando estável e teste sem UI. |
| `.pdf` — miniaturas | Não suportado | Não há coleção, cache ou painel de miniaturas. | Relatório `docs/agentes/fase-2-3/03-4-pdf.md`, seção 3; ausência de modelo no código. | Não exibir uma lista fictícia. Para promover: fixture multipágina, geração/cache, seleção de página, invalidação ao trocar documento e teste de que a seleção altera a página principal. |
| `.pdf` — estrutura/bookmarks | Não suportado no app | Não há árvore de outlines/bookmarks nem navegação por destinos. | Ausência de catálogo/árvore em `pdf.rs`; API consumível não foi integrada no commit efetivo. | Não apresentar árvore vazia como se fosse estrutura real. Primeiro confirmar API e preservação no PdfCraft; se só houver leitura, manter a operação somente leitura e classificá-la separadamente. |
| `.pdf` — metadados | Não suportado no app | O estado atual não lê, edita nem expõe Title, Author, Subject, Creator ou equivalentes. | Relatório `03-4-pdf.md`, seção 3; `Pdf` não possui campos de metadados. | Não prometer preservação de metadados ao salvar. Qualquer suporte futuro exige contrato e fixture que compare leitura e preservação. |
| `.pdf` — adicionar nota/comentário | Não suportado | Não há estado, geometria, autor, conteúdo, comando ou serialização de anotação. | `pdfcraft-annot` e XFDF não estão nas dependências diretas do app; nenhum comando funcional em `pdf.rs`. | O ID `pdf.adicionar_nota` permanece desabilitado. Só promover após auditoria de API/licença, contrato de coordenadas, salvar cópia, reabrir e comparar página, geometria, conteúdo e estado. |
| `.pdf` — adicionar marca-texto | Não suportado | O rótulo “Marca-texto” aparece em uma ribbon estática, mas não executa ação. | Relatório `03-4-pdf.md`, seções 2.2 e 3; ausência de modelo e serialização. | Remover, desabilitar ou marcar explicitamente como não implementado. Não confundir presença do renderer ou de crates upstream com anotação persistível. |
| `.pdf` — outras anotações/desenho | Não suportado | Não há desenho, retângulo, seta, seleção ou coleção de anotações. | Ausência de modelo e comandos no app. | Fora da menor fatia até que o contrato de anotações e preservação seja aprovado. |
| `.pdf` — editar texto, formas ou imagens | Não suportado | O campo de texto do app alimenta a criação de um PDF novo; não altera o conteúdo do PDF aberto. | `gerar` usa `pdfcraft_create::from_text`; não existe modelo mutável do PDF aberto. | PDF não deve ser tratado como editor de texto corrido. Não ativar “Editar Texto”, formas ou imagens por causa da renderização. |
| `.pdf` — assinatura | Não suportado | O rótulo “Assinar” é inerte; não há fluxo criptográfico ou comando funcional. | Relatório `03-4-pdf.md`, seção 3. | Manter desabilitado. Assinatura exige política de segurança e contrato próprio. |
| `.pdf` — formulários | Não suportado | Não há modelo de campos/widgets nem operação de preenchimento. | Relatório `03-4-pdf.md`, seção 3. | Não declarar suporte por uma eventual API de renderização. |
| `.pdf` — salvar PDF aberto após edição | Não suportado | Não existe documento mutável nem estado sujo. O fluxo atual não salva alterações no PDF carregado. | `Pdf` armazena bytes/renderizador; `arquivo::criar` é usado para criação nova e recusa destino existente. | Não ativar `arquivo.salvar`. Sem preservação comprovada, a operação deve retornar limitação e manter o original intacto. |
| `.pdf` — salvar como cópia preservando o PDF aberto | Não suportado | Não há serialização do documento carregado nem contrato de cópia preservável. | `Pdf::mostrar` chama `gerar(&self.texto)` e `arquivo::criar`; isso cria PDF textual novo, não copia o PDF aberto. | Distinguir criação de PDF novo de `salvar_como`. Exigir escrita segura, política de destino existente, reabertura e invariantes de preservação. |
| `.pdf` — criar PDF novo a partir de texto | Suportado de forma limitada | `pdfcraft_create::from_text` cria um PDF A4 textual e `pdfcraft_cos::write_full` serializa os bytes. | Função `gerar`; teste `gera_e_abre_pdf_com_acentos`. | É geração simples, não edição nem exportação preservável de um PDF aberto. A saída deve continuar sujeita à política de destino novo (`create_new`). |
| `.pdf` — PDF com senha | Não suportado | Não há fluxo de senha ou descriptografia no app. | Relatório `03-4-pdf.md`, seção 3. | Informar não suporte em vez de tentar abrir como PDF comum. |

## Comandos previstos e estado de ativação

O ADR-0022 registra os IDs canônicos abaixo. A existência do ID não é uma promessa de implementação.

| ID | Estado atual | Condição para ativar |
|---|---|---|
| `pdf.abrir` | Parcial | Serviço de abertura separado da UI, erros tipados/localizados e fixtures de PDFs externos e hostis. |
| `pdf.proxima_pagina` | Suportado na fatia atual | Comando comum, limites testados e execução também sem UI. |
| `pdf.pagina_anterior` | Suportado na fatia atual | Comando comum, limites testados e execução também sem UI. |
| `pdf.ir_para_pagina` | Não suportado | Validação de índice, estado acessível e teste de página inexistente. |
| `pdf.selecionar_pagina` | Não suportado | Miniaturas ou outra seleção real, com sincronização da página principal. |
| `pdf.adicionar_nota` | Não suportado | API, licença, coordenadas, serialização, round-trip e preservação comprovados. |
| `pdf.adicionar_marca_texto` | Não suportado | Geometria, escala, rotação, escrita e reabertura comprovadas. |
| `pdf.salvar_como` | Não suportado para o PDF aberto | Contrato de cópia, escrita segura, destino existente e invariantes de preservação comprovados. |

A ribbon, os menus, os atalhos e a automação devem despachar o mesmo ID estável. Um controle sem serviço correspondente deve ficar desabilitado ou mostrar mensagem localizada de recurso não suportado. Não há suporte atual a CLI/MCP de PDF neste checkout.

## Critérios de promoção para a Fase 3

Uma capacidade só pode mudar para **Suportado** depois de cumprir todos os itens aplicáveis:

1. O serviço ou adaptador funciona sem `egui` e respeita as camadas do repositório.
2. Existe fixture sintética ou de origem licenciada, com proveniência registrada.
3. O teste cobre abertura, operação, resultado e erro sem pânico.
4. Quando houver escrita, o fluxo é abrir → editar/anotar → salvar cópia → reabrir → comparar o modelo normalizado.
5. Conteúdo e objetos fora do escopo permanecem preservados conforme invariantes declarados. Se isso não for possível, a operação permanece parcial ou não suportada.
6. Coordenadas de anotação são testadas em escalas, tamanhos de página e rotações diferentes.
7. Destino existente, permissão, falha de escrita e arquivo parcial não comprometem o original.
8. Mensagens de limitação aparecem em pt-BR na UI e nos pontos de entrada existentes.
9. A API, o commit, a licença e os `LICENSE`/`NOTICE` das dependências efetivas foram auditados antes de alterar manifests.
10. Compatibilidade externa exigida pelo portão é registrada com aplicativo, versão, arquivo, operação e reparos. `cargo test` ou reabertura no mesmo motor não substitui essa evidência.

## Ordem segura de implementação

1. Aguardar o veredito **Manter** da Fase 1 e registrar a evidência externa exigida pelo plano.
2. Aprovar o contrato PDF de comandos, capacidades, erros, preservação e salvamento.
3. Separar o serviço/modelo PDF da UI, mantendo a renderização como uma capacidade distinta.
4. Implementar navegação por seleção e miniaturas somente com fixture multipágina e cache testado.
5. Confirmar a API de estrutura/bookmarks antes de desenhar uma árvore; sem API comprovada, exibir limitação explícita.
6. Auditar `pdfcraft-annot`/XFDF e integrar uma única anotação mínima somente após round-trip e preservação.
7. Manter edição de texto, formas, imagens, assinatura e formulários fora do escopo anunciado até contratos próprios.

## Evidência registrada

- `apps/sioffice/src/pdf.rs` contém validação, abertura, renderização, navegação sequencial e geração de PDF textual novo.
- Os testes locais existentes são `gera_e_abre_pdf_com_acentos` e `gera_e_renderiza_primeira_pagina`.
- O manifest atual depende de `pdfcraft-cos`, `pdfcraft-create` e `pdfcraft-render`; não depende diretamente de `pdfcraft-annot` nem de XFDF.
- O portão consolidado e o relatório específico registram que não foram executados testes externos, fixtures hostis, round-trip de anotações, preservação ou capturas visuais nesta preparação.
- Rust 1.95 permanece a toolchain declarada. A execução deve continuar offline/local e as mensagens devem ser honestas.

## Referências

- `AGENTS.md`
- `docs/PLANO_DE_FASES.md`
- `docs/agentes/MANUAL.md`
- `docs/agentes/fase-2-3/00-sintese.md`
- `docs/agentes/fase-2-3/03-4-pdf.md`
- `docs/ADR/0022-contratos-fase-2-3.md`
- `apps/sioffice/src/pdf.rs`
- `apps/sioffice/Cargo.toml`
