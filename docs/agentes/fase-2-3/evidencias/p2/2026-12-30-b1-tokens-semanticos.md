# Evidência B1 — tokens semânticos do `si-theme`

**Data:** 2026-12-30  
**Branch:** `fase-1`  
**Escopo:** fundação comum da Fase 2, sem alteração em motores, formatos ou conteúdo de documentos.

## Implementação

`crates/ui/si-theme/src/lib.rs` passou a expor:

- `dimensoes`: escala de espaçamento (`ESPACO_1` a `ESPACO_5`), raios de controle e painel, alturas de barra de título e ribbon e largura de foco;
- `Tipografia`: papéis semânticos `pequeno`, `rotulo`, `corpo`, `titulo` e `titulo_grande`, com escala padrão compartilhada entre módulos e modos;
- `Tema::tipografia`: associação explícita da escala tipográfica ao tema claro/escuro;
- testes de estabilidade da escala e de presença da tipografia compartilhada em todos os módulos/modos.

A implementação permanece sem dependências externas. Os tokens são destinados ao chrome da aplicação; não substituem a geometria nem a tipografia intrínseca dos documentos editados.

## Comandos executados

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

Os testes reais do workspace totalizaram 8 testes em `si-db`, 5 em `si-i18n`, 10 em `si-theme`, 5 em `si-ui` e 17 na aplicação, todos aprovados. Os avisos do Cargo sobre patches não utilizados (`hayro-*`, `kurbo` e `linesweeper`) permanecem informativos e não foram introduzidos por B1.

## Limites e veredito da evidência

**Resultado técnico de B1: aprovado para integração posterior.** A aprovação significa somente que os novos contratos de tokens compilam, passam Clippy, testes e verificações de diff. Não constitui aprovação visual, não demonstra equivalência com protótipos e não promove nenhuma capacidade de edição.

O portão P0 da Fase 1 continua formalmente bloqueado por suas pendências documentadas. A Fase 2 e a Fase 3 continuam em execução e não estão concluídas nem fechadas; qualquer fechamento dependerá de testes reais, evidências correspondentes e laudo/veredito formal do Juiz. Nenhum instalador foi gerado ou workflow de instalador executado.
