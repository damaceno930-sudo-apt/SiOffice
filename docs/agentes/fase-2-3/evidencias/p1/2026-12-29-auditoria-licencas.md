# Portão P1 — auditoria A3 de licenças e ativos

**Data:** 29/12/2026  
**Branch:** `fase-1`  
**Estado:** inventário gerado; portão ainda aberto/bloqueado para distribuição.

## Método executado

1. `cargo metadata --format-version 1 --locked` foi executado no checkout.
2. Foram registrados nome, versão, origem, licença declarada e caminho do manifest dos pacotes relevantes.
3. Foram procurados `LICENSE*`, `NOTICE*` e `COPYING*` nos checkouts Git baixados pelo Cargo.
4. Foram enumerados os ativos em `assets/` e `apps/sioffice/assets/`, com SHA-256.
5. O resultado completo foi persistido em `2026-12-29-inventario-licencas.tsv`.

## Resultado

- **498** linhas de pacotes com licença permissiva declarada ou origem workspace/Git foram registradas no inventário.
- **34** arquivos de ativos foram registrados com hash.
- Os quatro motores continuam dependências Git nos commits reconciliados pelo A2.
- As fontes Inter e Plus Jakarta Sans têm arquivos de licença locais.
- Os demais PNGs/SVGs/ícones ainda não têm origem/licença centralizada por arquivo.
- Não foram encontrados arquivos `LICENSE`, `NOTICE` ou `COPYING` preservados nos checkouts Git locais dos motores para incorporar diretamente ao artefato.
- `NOTICE` raiz permanece explicitamente incompleto.

## Escolhas permissivas

As expressões alternativas devem usar a opção permissiva documentada:

- `self_cell`: Apache-2.0, não GPL-2.0-only;
- `r-efi`: MIT ou Apache-2.0, não LGPL-2.1-or-later;
- famílias Craft/Hayro/Vello: MIT ou Apache-2.0 conforme o manifest efetivo.

Essa declaração é uma política documental; ainda não constitui prova de composição final do artefato.

## Veredito da rodada

**A3: parcialmente executado, não aprovado para distribuição.** O inventário reproduzível foi criado, mas o portão permanece bloqueado porque faltam os textos de licença/NOTICE dos motores e transitivos, a auditoria do asset `hayro-interpret/assets/LICENSE_FOXIT` e a proveniência individual dos ativos visuais.

GenOffice continua fora do build e não foi copiado para o repositório.
