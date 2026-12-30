# Lemas do vstd por obrigação

As chamadas abaixo foram verificadas com Verus 0.2026.12.21.5012ae9. Os tipos abreviados no texto são `s: Seq<A>`, `i: int` e `x: A`. Use `use vstd::prelude::*;`, importe as funções livres indicadas e faça as chamadas dentro de `proof { ... }` em código executável. Dentro de `proof fn`, chame diretamente.

## Do índice ao prefixo

| Quando a meta contém | Chamada | Hipótese e fato obtido |
|---|---|---|
| O prefixo depois de consumir um elemento | `s.lemma_take_succ_push(i)` | `0 <= i < s.len()` dá `s.take(i+1) =~= s.take(i).push(s[i])` |
| O prefixo na saída do laço | `s.lemma_take_len()` | `s.take(s.len() as int) == s` |
| Uma operação condicional sobre o último valor | `s.lemma_filter_push(x, p)` | Filtrar após o `push` acrescenta `x` ao resultado filtrado se `p(x)`, senão preserva o resultado |
| Um índice que deve fornecer uma testemunha | `s.lemma_index_contains(i)` | Com índice válido, `s.contains(s[i])` |
| Dois segmentos que cobrem a entrada | `assert(s.take(i) + s.skip(i) =~= s);` | Mostre `0 <= i <= s.len()`. O ponto de corte pode ser o fim |

**Aplicação em [filtro.rs](../assets/filtro.rs)**. O invariante é `saida@ == filter(take(v@, i))` em notação matemática. Na iteração, capture `x = v[i]`. Expanda apenas o prefixo seguinte com o primeiro lema. Agora o segundo problema tem a forma exata que `lemma_filter_push` reconhece. Os dois ramos executáveis correspondem à condição do lema. Na saída, derive `i == v.len()` e use `lemma_take_len`. Isso evita precisar de uma teoria separada de estabilidade e de contagem.

Se a função usa um predicado com captura, use a mesma função lógica nos dois locais. Comparar duas closures diferentes pode exigir uma prova de igualdade ponto a ponto. Quando o solucionador se perde, introduza um `let ghost prefixo = v@.take(i as int);` e uma asserção com o lado esquerdo exato do lema aplicado.

## Permutações e multiplicidade

Funções livres de `vstd::seq_lib`. Na tabela, `M(s)` abrevia `s.to_multiset()`. Os índices devem ser válidos para `remove` e `update`.

| Chamada | Relação que permite usar |
|---|---|
| `to_multiset_contains(s, x)` | `s.contains(x) <==> M(s).count(x) > 0` |
| `to_multiset_build(s, x)` | `M(s.push(x)) =~= M(s).insert(x)` |
| `to_multiset_remove(s, i)` | `M(s.remove(i)) == M(s).remove(s[i])` |
| `to_multiset_update(s, i, x)` | `M(s.update(i,x)) == M(s).insert(x).remove(s[i])` |
| `lemma_seq_union_to_multiset_commutative(a, b)` | `M(a+b) =~= M(b+a)` |

**Aplicação em [troca.rs](../assets/troca.rs)**. Guarde o estado inicial `s` antes da primeira escrita. Para `i == j`, prove que a sequência inteira permanece igual. Se forem distintos, introduza `t = s.update(i, s[j])`. O segundo `update` parte de `t`. Usar `s` nas duas etapas perderia a primeira alteração. Para cancelar uma remoção e uma inserção, mostre que havia ao menos uma ocorrência.

```rust
s.lemma_index_contains(i);
vstd::seq_lib::to_multiset_contains(s, s[i]);
assert(s.to_multiset().count(s[i]) > 0);
```

Para mostrar igualdade de multiconjuntos, tome um `x` arbitrário e compare as contagens. Separe `x == s[i]`, `x == s[j]` e os demais. Índices distintos ainda podem guardar valores iguais. No contrato de ordenação, combine a permutação com a ordem. Para estabilidade, carregue a posição original junto da chave e ordene empates por ela.

**Rotação**. Em [algebra.rs](../assets/algebra.rs), decomponha a entrada em `take(i) + skip(i)` e comute os segmentos sob `to_multiset`. A sequência mudou de ordem. A conclusão sobre contagens continua válida mesmo com elementos repetidos ou um segmento vazio.

## Mapas e conjuntos de chaves

Use `vstd::map_lib`. Para `u = a.union_prefer_right(b)`, `lemma_union_dom(a, b)` identifica `u.dom()` com a união dos domínios. `lemma_disjoint_union_size(a, b)` exige `a.dom().disjoint(b.dom())` para somar as cardinalidades. A disjunção pertence à lei da soma. Impô-la a uma API de atualização que permite sobrescrever chaves excluiria precisamente os conflitos.

Para ler `u[k]`, prove primeiro que a chave está presente. Se `b.dom().contains(k)`, prevalece `b[k]`. Se a chave pertence só a `a`, estabeleça explicitamente `!b.dom().contains(k)` antes de usar `a[k]`. Para uma operação que altera uma chave, publique também a igualdade de valores nas demais chaves antigas e a relação entre domínios. Compare o caso `a = {1 ↦ 7}` e `b = {1 ↦ 8}` com o contrato de [juntar](../assets/algebra.rs).

## Aritmética inteira e palavras de máquina

Funções de `vstd::arithmetic::div_mod` com argumentos `int`.

| Meta | Chamada | Antes de chamar |
|---|---|---|
| Limite estrito de um ponto médio | `lemma_div_is_strictly_smaller(x, d)` conclui `x / d < x` | `x > 0` e `d > 1` |
| Reconstruir um deslocamento | `lemma_fundamental_div_mod(x, d)` conclui `x == d * (x / d) + x % d` | `d != 0` |
| Índice dentro de um bloco | `lemma_mod_bound(x, d)` conclui `0 <= x % d < d` | `d > 0` |

Em [particao.rs](../assets/particao.rs), instancie o primeiro lema com `hi - lo` e `2` sob a guarda estrita. Derive `lo <= m < hi` antes de ler o elemento ou somar um. A fórmula `(lo + hi) / 2` introduziria uma obrigação de overflow evitável.

Em [algebra.rs](../assets/algebra.rs), a prova de `endereco` trata deslocamentos não negativos. Para operandos com sinal, confira a semântica de divisão do código antes de transpor a relação para `int`. Em Rust, por exemplo, `-5_i32 / 2` trunca para `-2`. Para máscaras e deslocamentos, isole a igualdade em tipos de largura fixa e use `assert(...) by (bit_vector);`. Conversões, limites de deslocamento variável e a relação com valores matemáticos merecem afirmações separadas.

## Procurar um fato ausente

Na revisão usada pela ferramenta, consulte [seq_lib.rs](https://github.com/verus-lang/verus/blob/5012ae9517d58b96d9501f62a9716379e73c9e8f/source/vstd/seq_lib.rs), [map_lib.rs](https://github.com/verus-lang/verus/blob/5012ae9517d58b96d9501f62a9716379e73c9e8f/source/vstd/map_lib.rs) e [div_mod.rs](https://github.com/verus-lang/verus/blob/5012ae9517d58b96d9501f62a9716379e73c9e8f/source/vstd/arithmetic/div_mod.rs). A distribuição binária pode trazer só a biblioteca compilada. Em um checkout da fonte, filtre a busca pela operação.

```sh
rg -n -A8 'pub (broadcast )?proof fn .*filter.*push' source/vstd
rg -n -A8 'pub (broadcast )?proof fn .*multiset.*' source/vstd/seq_lib.rs
```

Confira o bloco `impl`, tipo do receptor, ordem dos argumentos, `requires` e direção de `ensures`. Experimente a chamada explícita antes de habilitar um grupo de lemas global. Se faltar a lei, prove-a sobre parâmetros lógicos fora do corpo executável e aplique-a no ponto exato da transição.
