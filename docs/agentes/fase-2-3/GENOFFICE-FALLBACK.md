# GenOffice como fallback de validação

## Decisão

O GenOffice pode ser usado como segunda referência externa de validação quando o ONLYOFFICE não estiver disponível. Seu uso é documentado e pode cumprir as linhas realmente executadas da Opção B, sem ser apresentado como ONLYOFFICE. Ele não entra no workspace Cargo, no build, no CI automático, nos instaladores ou nos artefatos de distribuição do SiOffice.

O GenOffice está documentado no projeto como referência de produto e de IA, com arquitetura Electron/TypeScript e licença Apache-2.0. Essa referência não autoriza copiar código, assets ou textos. Também não autoriza ler ou reutilizar código AGPL para implementar uma função equivalente. A validação deve ocorrer contra um executável ou instalação externa, sem importar a implementação para o repositório.

A indisponibilidade do ONLYOFFICE não cria uma dependência automática. Não adicionar submódulo, crate, pacote npm, download implícito ou etapa de CI que instale o GenOffice. O script `scripts/importar-bases.sh` não deve ser usado para essa finalidade: a documentação registra que ele adiciona um submódulo e faz `git commit`, comportamento inadequado para uma validação controlada.

## O que o GenOffice pode validar

O GenOffice pode fornecer evidência externa adicional sobre arquivos produzidos pelo SiOffice, desde que a execução real seja possível e o resultado seja arquivado. A capacidade concreta depende da versão instalada e do formato ou operação expostos por essa versão.

| Área | Evidência que pode ser obtida | Limite da evidência |
|---|---|---|
| Abertura | Se a versão instalada abre a fixture e em que estado a apresenta | Abrir sem erro não prova preservação, edição ou suporte geral ao formato |
| Edição mínima | Resultado de uma alteração manual ou equivalente que a ferramenta realmente ofereça | Uma operação isolada não cobre outras propriedades, estruturas ou recursos |
| Salvamento | Se a ferramenta salva o arquivo ou uma cópia no formato testado | Salvar não prova round-trip; é preciso reabrir e comparar |
| Exportação/conversão | Se a ferramenta produz a saída solicitada e se informa erro, aviso ou reparo | Conversão bem-sucedida não prova equivalência sem comparação do escopo coberto |
| Interoperabilidade | Diferenças observáveis entre a entrada, a saída e a reabertura no GenOffice | O resultado vale apenas para a versão, sistema, arquivo e operação registrados |
| Inspeção visual | Capturas ou observações de layout, texto e renderização no subconjunto analisado | Não substitui comparação visual completa nem prova propriedades não visíveis |
| Falhas | Mensagens de erro, arquivo rejeitado, aviso de reparo ou saída parcial | A ausência de uma mensagem não prova que não houve perda silenciosa |

A rodada deve usar fixtures sintéticas ou fixtures com origem e licença registradas. Para cada caso, comparar somente as propriedades previstas na matriz de capacidades. Texto, ordem, valores, fórmulas, páginas, objetos, estilos, metadados e demais estruturas só podem ser classificados quando fizerem parte do contrato e tiverem sido comparados.

## O que o GenOffice não fecha sozinho do P0

O plano e o ADR de contratos aceitam GenOffice como fallback documentado da segunda referência, mas mantêm a evidência exigida para o portão. O P0 continua bloqueado enquanto as pendências do laudo não forem resolvidas e o Juiz não emitir `Manter`.

GenOffice, sozinho, não fecha os seguintes itens:

1. **Evidência exigida pelo plano:** a Opção B exige abertura, salvamento e ida e volta no LibreOffice e no ONLYOFFICE ou, se este permanecer indisponível, no GenOffice como fallback. O GenOffice pode cumprir somente os casos realmente executados e comparados; não substitui o LibreOffice.
2. **Validação do ONLYOFFICE:** uma execução no GenOffice não pode ser registrada como execução no ONLYOFFICE. O relatório deve declarar o aplicativo efetivamente usado.
3. **Validação do Microsoft Office:** GenOffice não é Microsoft Office. A indisponibilidade do Microsoft Office permanece uma pendência separada quando o escopo do laudo exigir esse aplicativo.
4. **Fixtures persistidas e licenciadas:** uma fixture temporária gerada em `/tmp` não fecha a pendência de corpus persistido, origem, licença e hash. A rodada atual de LibreOffice foi sintética e temporária, e o laudo ainda pede fixtures licenciadas.
5. **Cobertura completa dos formatos e operações:** a evidência não cobre automaticamente DOCX, XLSX, PPTX, PDF, ODF, modelos, anotações, exportação, edição ou preservação fora das operações realmente executadas. A matriz continua sendo a autoridade para `suportado`, `parcial` e `não suportado`.
6. **Preservação não observada:** abertura, renderização ou conversão não comprovam preservação de estilos, múltiplas abas, objetos, layouts, metadados, fórmulas, anotações ou conteúdo desconhecido.
7. **Comparação visual completa:** uma captura no GenOffice não substitui a comparação lado a lado, a inspeção manual e a classificação das diferenças previstas no P0.
8. **Veredito formal:** logs do GenOffice não substituem o laudo do Carrasco nem a sentença formal do Juiz. Sem essa sentença, a Fase 1 não recebe `Manter` e a Fase 2 permanece bloqueada.

O GenOffice também não transforma uma capacidade interna `parcial` em `suportado`, não habilita controles da UI e não comprova distribuição, instalação offline, licenças, empacotamento ou ausência de reparos em outros aplicativos.

## Protocolo de execução externa

Cada execução deve ser isolada do build e seguir o mesmo corpus e a mesma operação planejada para a comparação. O responsável deve conservar a entrada e a saída ou registrar por que uma saída não foi produzida.

Registrar, no mínimo:

- aplicativo: `GenOffice`;
- versão exata e origem da instalação;
- sistema operacional, arquitetura e modo de execução;
- data e hora da execução;
- fixture de entrada, extensão e SHA-256;
- operação executada, incluindo abrir, editar, salvar, salvar como ou exportar;
- caminho e SHA-256 de cada artefato produzido;
- resultado da reabertura e propriedades comparadas;
- mensagens de erro, avisos, reparos e decisões do operador;
- log de comandos ou eventos disponível;
- capturas antes e depois quando a comparação visual fizer parte do caso;
- classificação final por operação: `suportado`, `parcial` ou `não suportado`.

Um registro mínimo pode seguir este formato:

```text
Aplicativo: GenOffice <versão>
Sistema: <SO>/<arquitetura>
Entrada: <arquivo> | SHA-256: <hash>
Operação: abrir -> editar <mudança> -> salvar como <formato> -> reabrir
Saída: <arquivo> | SHA-256: <hash>
Resultado: <suportado|parcial|não suportado>
Comparado: <propriedades cobertas pelo contrato>
Avisos/reparos: <nenhum ou descrição literal>
Evidências: <log/capturas/relatório>
Limitações: <escopo não testado>
```

Os artefatos devem ficar no diretório de evidências definido para a rodada, e não em `third_party/`, no workspace Cargo ou nos pacotes finais. Se a ferramenta não estiver instalada, registrar `não executado` com o motivo. Não preencher uma execução ausente com a versão pública, a documentação do produto ou um resultado presumido.

## Critério de conclusão

Uma execução do GenOffice pode fechar apenas a linha de evidência que foi realmente exercitada e comparada. O laudo deve manter separadas as colunas de SiOffice, LibreOffice, ONLYOFFICE e GenOffice, com versão e artefatos de cada aplicativo; a linha do ONLYOFFICE permanece `não executado` quando o fallback for utilizado.

O P0 só pode mudar de estado quando todas as pendências do laudo forem tratadas, a matriz de capacidades estiver completa para o escopo declarado e o Juiz emitir o veredito formal. O uso do GenOffice como fallback não altera essa condição.

### Referências do projeto

- `AGENTS.md` — GenOffice como referência, fora do build; política para código de terceiros e licenças.
- `docs/ADR/0022-contratos-fase-2-3.md` — aplicativos externos de referência e limites do fallback.
- `docs/PLANO_DE_FASES.md` — escopo da evidência operacional da Fase 1.
- `docs/agentes/fase-2-3/P0-fase-1-laudo.md` — veredito atual e pendências do P0.
- `docs/agentes/fase-2-3/P0-qa-libreoffice-2026-12-28.md` — evidência sintética já executada com LibreOffice e seus limites.
- `docs/agentes/fase-2-3/06-build.md` — política de build, distribuição e ausência do GenOffice nos artefatos finais.
