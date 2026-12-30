# Como fechar uma prova que parou

## Duas fronteiras na busca binária

Em [particao.rs](../assets/particao.rs), `inferior` devolve o menor índice em que se pode inserir a chave mantendo a ordem. É uma fronteira entre regiões. A resposta pode ser o comprimento. Publicar apenas “se achou, a chave está ali” perde a primeira ocorrência e a informação necessária quando a chave falta.

| Região | Conhecimento antes da iteração | Razão para preservar |
|---|---|---|
| `[0, lo)` | Valores menores que a chave | Se `v[m] < chave`, a ordenação estende essa região até `m` inclusive |
| `[lo, hi)` | Região ainda não classificada | `lo <= m < hi` justifica o acesso e garante progresso |
| `[hi, len)` | Valores maiores ou iguais à chave | Se `v[m] >= chave`, a ordenação estende essa região até `m` inclusive |

O contrato de ordenação é quantificado por **pares de índices**. Para estender a esquerda, introduza um índice arbitrário `j` e mostre o termo que instancia a ordenação.

```rust
assert forall |j: int| 0 <= j <= m implies v@[j] < chave by {
    assert(v@[j] <= v@[m as int]);
}
```

Se o projeto define ordenação por vizinhos, prove primeiro a passagem de vizinhos para pares por indução na distância. Trocar essa definição no contrato sem justificar a equivalência altera a obrigação de quem chama.

Na saída, `lo == hi`. O chamador `primeira` testa a fronteira antes de indexar. Se a posição existir e o valor ali for maior, o sufixo inteiro é maior pela ordenação. Se a posição for o fim, o sufixo é vazio. Assim se prova `None` sem ler `v[len]`. Mantenha a igualdade no ramo que move `hi` para encontrar a primeira duplicata.

## Quando a otimização muda a forma da resposta

Em [contagem.rs](../assets/contagem.rs), a especificação conta os elementos maiores que `x` por meio de `filter`. A implementação calcula `len - lo` em tempo logarítmico. O ramo de igualdade agora avança `lo`. Em `[1, 2, 2, 3]` e chave 2, a fronteira correta é 3 e o resultado é 1. Reutilizar a comparação da busca anterior contaria também os dois valores iguais.

O lema `contar_sufixo(s, x, k)` precisa apenas da partição, sem exigir ordenação dentro de cada região. Retire o último elemento de índice `i`. Se `i < k`, a fronteira estava no fim. Recorra com fronteira `i` e o filtro não ganha nenhum item. Se `i >= k`, mantenha `k` e some um à contagem filtrada. Aplique `lemma_filter_push` nos dois casos. Assim a indução fica na prova e o código executável conserva a busca binária.

## Recursão que acompanha a implementação

Em [inducao.rs](../assets/inducao.rs), o acumulador lê o vetor pela esquerda. Cada avanço acrescenta um byte **à direita** do prefixo. Definir `soma` em termos de `drop_last` e `last` deixa o passo na mesma orientação do programa.

1. Escreva a função lógica total em `nat` e dê a medida `s.len()`. Separe o vazio antes de consultar o último elemento.
2. Prove `soma_push(s, x)`. Mostre que retirar o último elemento de `s.push(x)` devolve `s` e que o último é `x`. Isso basta para relacionar uma iteração à definição.
3. Enuncie `soma_concat(a, b)`. Faça indução em `b`, cujo último elemento será removido. No caso vazio, use igualdade extensional para `a + b =~= a`. No passo, aplique a hipótese a `b.drop_last()` e use `soma_push` sobre o prefixo combinado. A medida diminui na chamada recursiva.
4. No laço, mantenha `acc as nat == soma(v@.take(i as int))`. A guarda `acc > u16::MAX - x` é segura porque `x` veio de um byte. O caso de igualdade ainda cabe.
5. Para retornar `None`, provar que o próximo prefixo estoura deixa uma lacuna. A pós-condição fala do vetor completo. Reconstitua `v@` com o prefixo de tamanho `i + 1` e o restante. Aplique `soma_concat`. A soma restante em `nat` preserva o limite inferior.

A última inferência deixa de valer com contribuições negativas. Um prefixo de soma 65.536 e sufixo de soma −1 produz total representável. Nesse domínio, escolha entre detectar o primeiro overflow intermediário e computar a soma matemática final antes de restringir a largura. O contrato deve decidir qual comportamento o chamador observa.

## Estado mutável, quantificadores e custo

- No Verus usado pelos exemplos, `old(v)@` projeta a entrada e `final(v)@` a saída de um parâmetro `&mut Vec<_>` em `ensures`. Use `let ghost s = v@;` para fixar um estado interno. Ao receber o erro de ambiguidade de referência mutável, determine qual instante o contrato precisa antes de editar a expressão.
- Para atualizar um vetor em laço, mantenha o comprimento, a relação do prefixo processado com o original e a igualdade do sufixo com o original. Depois de gravar em `i`, separe `k < i`, `k == i` e `k > i`. O fato que conecta os dois estados costuma ser `novo =~= anterior.update(i, x)`. Se o algoritmo escreve duas regiões, separe a região ainda intacta de ambas as pontas.
- Se um quantificador parece ignorado, copie a expressão que deveria instanciá-lo num `assert` local. Em [troca.rs](../assets/troca.rs), o termo `count(x)` da expressão final fornece um gatilho que contém a variável quantificada. Evite um padrão que, ao instanciar uma lei, crie imediatamente outra ocorrência maior do mesmo padrão.
- Se uma meta pequena falha, verifique se os fatos do chamador implicam mesmo a conclusão sem inspecionar o corpo privado da função chamada. Se uma meta grande excede recursos, separe o cálculo de índices, a transição do modelo e a extensionalidade em lemas independentes. Meça com `verus --time arquivo.rs`. Aumentar combustível para abrir recursão em profundidade fixa não fornece indução.

## Falhas reproduzíveis

Em cópias dos programas, faça uma mudança de cada vez e rode `verus --no-cheating arquivo.rs`. Os diagnósticos abaixo foram observados na versão 0.2026.12.21.5012ae9. Os exemplos de entrada são testemunhas construídas para explicar a falha.

| Mudança | Diagnóstico | Menor raciocínio útil |
|---|---|---|
| `particao.rs`, trocar `lo = m + 1` por `lo = m` | `decreases not satisfied at end of loop` | Em `[1]` buscando 2, o meio continua zero. O ramo precisa excluir a posição examinada |
| `filtro.rs`, inverter `if x != 0` | `invariant not satisfied at end of loop body` | No primeiro zero o algoritmo acrescenta algo que o modelo descartou |
| `inducao.rs`, usar `>=` na guarda de overflow | `postcondition not satisfied` na saída `None` | 257 bytes de valor 255 somam exatamente 65.535 |
| `troca.rs`, segunda escrita usa `b` outra vez | Falham a posição `j` e o multiconjunto | Em `[1, 2]` nas posições 0 e 1 ficam dois valores 2 |
| `algebra.rs`, trocar as duas máscaras `0xff` por `0xfe` | `bit_vector` rejeita a igualdade | A palavra 1 perde o bit menos significativo |

Se a mutação passar, confirme que o arquivo e a função entraram na verificação, que o domínio inclui o caso e que a especificação não mudou junto com o programa.
