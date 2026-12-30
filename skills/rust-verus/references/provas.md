# Diagnosticar uma obrigação no Verus

Em um arquivo independente como `busca.rs`, para iterar em uma função do módulo raiz, use `verus --verify-root --verify-function primeiro_nao_zero busca.rs` se a versão oferecer esses filtros. Essa execução é parcial. Na versão 0.2026.12.21.5012ae9 os filtros são incompatíveis com `--no-cheating`. Para concluir, volte ao comando completo com `--no-cheating`.

## Qual fato está faltando?

| Diagnóstico ou local | Como investigar |
|---|---|
| `precondition not satisfied` | Leia o `requires` do chamado e instancie os argumentos no ponto de chamada. Prove a desigualdade ali. Se a entrada for legal, trate o caso antes da chamada. |
| `postcondition not satisfied` | Divida por retornos. Para `None`, mostre por que nenhum resultado válido existe. Para `Some(k)`, prove limite, valor e critério de escolha. Verifique a cláusula exata com `--expand-errors`, se suportado. |
| Overflow ou underflow | Separe a conta em `int` da instrução executável. Antes de `t - i` prove `i <= t`. Antes de `i + n` use `n <= t - i` e `t <= u32::MAX`. |
| Índice inválido | O invariante `i <= v.len()` permite o fim. Para ler `v[i]` é preciso a guarda estrita. Confira se o comprimento mudou. |
| Invariante na entrada | Substitua o índice pelo valor inicial. No início de uma busca, o prefixo vazio satisfaz a propriedade universal. |
| Invariante ao fim do corpo | Separe os índices anteriores do índice recém-processado. Mostre o fato novo antes do incremento. Em uma escrita, prove também o que permaneceu igual. |
| Medida de terminação | Verifique que a medida é limitada inferiormente e diminui em cada volta, incluindo `continue`. Na recursão escolha uma medida que diminua em todas as chamadas recursivas. |
| Limite do solucionador | Extraia um lema pequeno, separe aritmética de quantificadores e restrinja a expansão de definições. Registre a meta pendente se o orçamento acabar. |

## Traduzir a intenção para fatos locais

- **Visão lógica**. Para `v: &Vec<u8>`, `v@` representa o conteúdo e `v@[i as int]` o elemento lógico correspondente ao índice de máquina. Só use o elemento na região válida. Em uma pós-condição sobre referência mutável, use `old(v)@` na entrada e `final(v)@` na saída na versão dos exemplos.
- **Extensão de prefixo**. Para provar uma propriedade até `i + 1`, tome um índice arbitrário `j` nesse intervalo. Se `j < i`, instancie o invariante. No outro caso use `j == i` e o fato obtido na iteração. Para uma sequência modificada, ligue primeiro o conteúdo anterior e o atual.
- **Igualdade de sequências**. Mostre comprimentos iguais e igualdade em cada índice válido. Use igualdade extensional `=~=` quando o tipo a suportar. Para ordenar, verifique também preservação das multiplicidades. Uma sequência constante pode satisfazer apenas a ordenação.
- **Quantificadores**. Se o fato universal não for usado, introduza a instância concreta com um `assert` sobre a expressão indexada. Confira os termos usados como gatilhos antes de acrescentar `#[trigger]`.
- **Lemas**. Procure o contrato do método e lemas em `vstd` da revisão usada pelo projeto, em especial nos módulos de sequências e aritmética. Confirme assinaturas e precondições. Para indução, escreva um lema com caso base, chamada sobre estrutura menor, `decreases` e um passo que conecta o resultado menor à meta.

O [guia de laços](https://verus-lang.github.io/verus/guide/while.html) detalha quais fatos sobrevivem a cada iteração.
