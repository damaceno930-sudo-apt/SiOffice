# Plano por fases

Uma fase só começa quando a anterior recebe **Manter** do Juiz. Sem prazos até haver histórico real.

| Fase | Entrega | Portão (além de `scripts/auditar.sh`) | Agentes |
|---|---|---|---|
| 0 | Base no GitHub e CI verde | CI verde com Rust 1.95; um só egui | 1, 2, 6 |
| 1 | Abrir e salvar nos quatro sistemas | Ida e volta testada; arquivos abrem no Office e no LibreOffice | 3.1 a 3.4, 5 |
| 2 | Telas iguais aos protótipos | Comparação lado a lado, sem diferença não listada | 4, 8 |
| 3 | Edição essencial (formatação, fórmulas, slides, anotações) | Lista de recursos por sistema, cada um com teste | 3.1 a 3.4 |
| 4 | Instaladores e dicionário pt-BR | Instala em máquina limpa; NOTICE completo | 2, 6 |
| 5 | Paridade ampliada | Comparação com concorrentes, função por função | todos |

## Fechamento de fase
1. Carrasco roda o portão e emite laudo (até 2 refações).
2. Agente 8 e Agente 4 conferem a aparência; item faltando reprova.
3. Juiz julga **cada** agente da fase: Manter, Atualizar ou Trocar, com evidência. Agente sem veredito impede o fechamento.

## Cópia de código
Só de bases MIT ou Apache-2.0, registrando origem, commit e licença em `THIRD_PARTY.md`. Código GPL, AGPL ou de origem não verificada não entra.
