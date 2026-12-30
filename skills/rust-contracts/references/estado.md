# De uma regra ambígua a um teste que separa implementações

## Operações em lote com rollback

Use [lotes.rs](../assets/lotes.rs) para uma API que recebe `&mut u8`, limite e operações de crédito e débito. A saída inclui o primeiro erro e a posição da operação. Fixe o que cada participante pode observar antes de decidir a implementação.

| Situação | Resultado | Saldo publicado |
|---|---|---|
| Inicial maior que o limite, mesmo sem operações | `Err(Inicial)` | O inicial |
| Primeiro prefixo inválido excede a cota | `Err(Acima(i))`, índice a partir de zero | O inicial |
| Primeiro prefixo inválido fica negativo | `Err(Insuficiente(i))` | O inicial |
| Todo prefixo é válido, inclusive o lote vazio | `Ok(())` | A soma final |

**Escolha que muda o algoritmo.** Com saldo 1, limite 2 e operações `[+1,+1,-1]`, o saldo final matemático seria 2. A segunda operação excede a cota. Validar só o total aprovaria um pedido ilegal. Publicar cada crédito imediatamente e interromper no erro devolveria a variante certa com saldo errado. O teste `falha_tardia_sem_efeito` separa essas três implementações.

A implementação acumula em um valor local e publica uma vez. O oráculo representa débitos por valores negativos em `i16`. Antes de cada passo válido o saldo está em 0..=255. Após aplicar uma operação, a faixa é −255..=510. Essa justificativa vale porque o modelo para no primeiro erro. Somar um lote arbitrariamente longo antes de testar cada prefixo invalidaria o argumento de largura.

### Escolher e reduzir sequências

1. Use um alfabeto que distingue fronteiras. Aqui ele contém crédito de zero, crédito ou débito de um e crédito ou débito de 255. Combine saldos inválidos, vazios, interiores e máximos.
2. Execute cada prefixo de comprimento 0 a 4 desde o mesmo estado inicial. São `5 × (1 + 5 + 25 + 125 + 625) = 3.905` casos determinados. Isso testa histórias curtas sobre o alfabeto escolhido.
3. Compare `(retorno, estado)` a cada caso. Para uma divergência, descarte o sufixo após o primeiro erro e tente remover blocos anteriores. Recalcule o índice esperado com o modelo. Conserve o mesmo **tipo de divergência**, como erro com saldo alterado.
4. Em uma cópia, acrescente `*saldo = novo;` dentro do laço logo depois do `match`. O retorno continua correto, mas o saldo publicado passa a 2 em vez de 1 na regressão. O caso mínimo para esse defeito pode dispensar a operação final.
5. Ao migrar para um gerador como proptest, gere uma lista de comandos e o estado inicial, reproduza a lista reduzida e mantenha uma regressão determinística. Evite filtrar as sequências que dão erro quando a própria recuperação é parte do contrato.

**Composição**. Se dois lotes passam, o resultado de executá-los juntos coincide com o das duas execuções em sequência. Se o segundo falha, duas chamadas podem ter publicado a primeira. Um lote único deve desfazer ambas. Uma equivalência irrestrita seria falsa. O mesmo cuidado vale para callbacks, logs, contadores externos e publicações em canais.

## Quando o estado não cabe em uma cópia

Para um buffer, observe o intervalo modificado, os bytes preservados e os metadados. Para um mapa, compare o domínio, as chaves atualizadas e as demais associações. Para um recurso externo, modele também a sequência de chamadas e os efeitos já publicados. Um clone superficial pode compartilhar armazenamento.

Em uma operação com várias gravações, injete uma falha de cada vez na primeira, intermediária e última etapa que podem recusar. Distinga a tentativa do efeito durável. Se o erro ocorre **depois** da publicação, um retry cego pode duplicar o efeito. Quando houver uma chave de idempotência, teste a repetição com o mesmo conteúdo e o conflito com outro conteúdo. A política de cada resposta vem do protocolo.

## Índice ordenado para muitas consultas

Em [indice.rs](../assets/indice.rs), a versão simples usa `position` no vetor original. O índice auxiliar ordena pares `(chave, posição original)`. O requisito é devolver a primeira posição **na entrada**. O retorno de uma busca binária qualquer entre duplicatas pode violá-lo.

Divida a verificação em três leis.

1. **Construção**. Cada par aponta para uma posição válida e sua chave original. Cada posição aparece exatamente uma vez. Uma tabela de posições vistas detecta perdas ou duplicações mesmo quando todas as chaves são iguais.
2. **Ordenação**. Pares adjacentes estão em ordem lexicográfica estrita. Posições originais únicas desempatam as chaves repetidas, inclusive usando `sort_unstable`. Ordenar apenas pela chave com uma ordenação instável perde essa garantia.
3. **Busca**. `partition_point(|&(x, _)| x < k)` delimita chaves estritamente menores. `get` trata a fronteira no fim. Compare a chave encontrada com `k` para distinguir um acerto de uma lacuna. Devolva o segundo campo.

Use `[9,1,9,3,9]` com chaves 9, 2 e 10 para distinguir empate, lacuna e fim. A enumeração adicional cobre todas as palavras de 0 a 6 elementos sobre três valores, totalizando 1.093 entradas e 5.465 consultas. Em uma cópia, trocar `< k` por `<= k` já falha para `[0]` e consulta 0.

### Quando o índice compensa

Meça construção B, consulta linear L e consulta indexada I separadamente no mesmo perfil. Se `L > I` e não há atualizações, o limiar estimado é `q > B / (L - I)` consultas. Se `L <= I`, essas medições não sustentam ganho. Inclua custo de reconstrução, memória extra e distribuição das buscas. Compare acertos iniciais, finais, ausências e duplicatas. Não declare aceleração sem medições.

Um índice válido para uma fotografia dos dados envelhece se a coleção mudar. Para dados mutáveis, inclua inserções, remoções e consultas intercaladas no teste diferencial. Defina quando invalidar, reconstruir ou atualizar os pares. Para uma entrada já ordenada, avalie se um índice auxiliar ainda se justifica.
