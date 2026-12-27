# ADR-20: Front-end e back-end em Rust

Status: aceito (27/12/2026)

## Decisão
A linguagem do back-end é Rust, a mesma do front-end. Não há servidor: back-end são os crates de serviços (`si-db`, `si-i18n`, depois `si-cloud`, `si-ai`, `si-proof`, `si-index`), sem dependência de interface. Front-end são `si-theme` (tokens, sem dependências) e `si-ui` (egui).

## Regras de camada
- Crates de serviço não dependem de `egui` nem de `si-ui`.
- `si-theme` não depende de nada.
- `si-ui` depende de `si-theme` e `egui`, nunca de `si-db`.
- Os apps ligam as duas pontas.

## Consequências
O mesmo código serve ao desktop e ao WebAssembly. Se um dia houver sincronização própria ou servidor, ele nasce como crate novo, com outro ADR.
