# Histórico do desenvolvimento (27/12/2026)

## Decisões
- Licença Apache-2.0, para permitir a comercialização.
- Sem os formatos binários antigos .doc, .xls e .ppt (ADR-0021).
- Interface igual aos protótipos HTML aprovados.
- Motores da família Craft como dependências em versões fixas (ver THIRD_PARTY.md).
- Agentes: 1 a 8, motores 3.1 a 3.4, Juiz e Carrasco (ver agentes/MANUAL.md).

## Evolução
1. Tela inicial com os quatro módulos.
2. Ícones da identidade visual.
3. Fórmulas em português com o motor do GridCraft.
4. SiTexto abre e salva .docx.
5. Tela inicial refeita conforme o protótipo.
6. SiPlanilhas, SiApresentação e SiPDF passam a gravar .xlsx, .pptx e .pdf.
7. SiPlanilhas passa a abrir .xlsx (primeira aba, grade de 8 x 20).

## Pendências
- Abrir .pptx e .pdf; negrito, itálico e formatação no SiTexto.
- Telas dos quatro editores iguais aos protótipos.
- Alinhar a versão do egui entre o app (0.32) e o si-ui (0.37).
- Inventário de licenças de todas as dependências e NOTICE dos apps Craft.
- Testar os arquivos no Microsoft Office e no LibreOffice.
- Validar com Rust 1.95 (os testes foram feitos com versão mais nova).
