# Portão P2 — aceite dos contratos comuns

**Data:** 30/12/2026  
**Branch:** `fase-1`  
**Decisão:** ADR-0022 aceito para implementação.

## Escopo aceito

O `docs/ADR/0022-contratos-fase-2-3.md` passa de `proposto` para `aceito para implementação` e estabelece:

- IDs estáveis de comandos compartilhados por UI, menu, atalho e automação;
- matriz de capacidades por sistema, extensão e operação;
- estados `suportado`, `parcial` e `não suportado`;
- códigos semânticos de erro e mensagens localizadas pelo `si-i18n`;
- política conservadora de `create_new`, `salvar` e `salvar_como`;
- preservação explícita e round-trip como critério de promoção;
- fronteira entre UI, shell, serviços e adaptadores/motores;
- referência externa LibreOffice e fallback GenOffice quando ONLYOFFICE permanecer indisponível.

## Consequências imediatas

Implementações futuras devem usar o ADR como contrato e não podem habilitar controles sem capacidade comprovada. Nenhuma API upstream, crate novo, formato adicional ou recurso de edição foi aprovado por esta decisão.

## Limites do aceite

Este aceite não fecha o P0 da Fase 1, não emite `Manter` para qualquer agente e não declara a Fase 2 ou a Fase 3 concluída. Permanecem pendentes a sentença do Juiz, fixtures licenciadas, testes por capacidade, round-trips externos e comparação visual.
