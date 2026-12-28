# Plano por fases

Uma fase só começa quando a anterior recebe **Manter** do Juiz. Sem prazos até haver histórico real.

| Fase | Entrega | Portão (além de `scripts/auditar.sh`) | Agentes | Estado |
|---|---|---|---|---|
| 0 | Base no GitHub e CI verde | CI verde com Rust 1.95; um só egui | 1, 2, 6 | **Concluída** |
| 1 | Abrir e salvar nos quatro sistemas | Ida e volta testada; arquivos abrem no Office e no LibreOffice | 3.1 a 3.4, 5 |
| 2 | Telas iguais aos protótipos | Comparação lado a lado, sem diferença não listada | 4, 8 |
| 3 | Edição essencial (formatação, fórmulas, slides, anotações) | Lista de recursos por sistema, cada um com teste | 3.1 a 3.4 |
| 4 | Instaladores e dicionário pt-BR | Instala em máquina limpa; NOTICE completo | 2, 6 |
| 5 | Paridade ampliada | Comparação com concorrentes, função por função | todos |

## Registro do fechamento da fase 0

Em 28/12/2026, o portão da fase 0 foi aprovado localmente e no GitHub Actions pela revisão `f14faae` (`fix: fechar portão da fase 0 com egui 0.37`). A revisão alinhou `eframe`, `egui_extras` e `si-ui` em `egui 0.37.0`, corrigiu a API do `eframe`, formatou o workspace e configurou o CI para Rust 1.95.

Evidências executadas no CI remoto:

- `cargo fmt --all --check`: aprovado;
- `cargo clippy --workspace --all-targets -- -D warnings`: aprovado;
- `cargo test --workspace`: aprovado;
- verificação de uma única versão do `egui`: aprovada.

O workflow `ci` foi executado com sucesso no GitHub Actions em [52279035216](https://github.com/damaceno930-sudo-apt/SiOffice/actions/runs/52279035216). A próxima frente é a fase 1: abrir e salvar nos quatro sistemas, com ida e volta validada no Microsoft Office e no LibreOffice.

## Fechamento de fase
1. Carrasco roda o portão e emite laudo (até 2 refações).
2. Agente 8 e Agente 4 conferem a aparência; item faltando reprova.
3. Juiz julga **cada** agente da fase: Manter, Atualizar ou Trocar, com evidência. Agente sem veredito impede o fechamento.

## Cópia de código
Só de bases MIT ou Apache-2.0, registrando origem, commit e licença em `THIRD_PARTY.md`. Código GPL, AGPL ou de origem não verificada não entra.
