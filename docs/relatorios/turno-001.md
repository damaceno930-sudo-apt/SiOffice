# Relatório do turno 001 (27/12/2026)

## Feito
Plano por fases, portão `scripts/auditar.sh`, protocolo de turno, inventário de licenças.

## Laudo do Carrasco (fase 0): REFAZER
- OK: formatação, clippy, testes (versão do Rust mais nova que a 1.95).
- FALHA: duas versões do egui (0.32 no app, 0.37 no si-ui).
- FALHA: commits ainda não estão no GitHub; CI não rodou.
- Pendências: telas dos editores diferentes dos protótipos; textos da interface fora do si-i18n.

## Sentença do Juiz
Autoavaliação: implementador e avaliadores foram o mesmo Claude.

| Agente | Veredito | Evidência |
|---|---|---|
| 1 Arquiteto | Atualizar | Deixou o app fora do si-ui, com outro egui |
| 2 Licenças | Atualizar | Inventário feito; falta NOTICE dos apps Craft e das fontes |
| 3.1 a 3.4 Motores | Manter | Testes de geração passam; compatibilidade com Office não testada |
| 4 Identidade | Atualizar | Símbolo S dos SVGs diverge do guia |
| 5 QA | Atualizar | Botão de abrir .xlsx sem teste pela tela |
| 6 Build | Não avaliado | Sem entrega |
| 8 Interface | Atualizar | Só a tela inicial segue o protótipo |
| Carrasco | Manter | Achou a falha do egui por comando |

**Fase 0 não fechada.**

## Próximo passo
Publicar os commits, conferir o CI com Rust 1.95 e migrar o app para o egui 0.37.
