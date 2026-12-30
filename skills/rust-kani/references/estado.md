# Provar uma estrutura com estado sem enumerar histórias

Use [fila.rs](../assets/estado/fila.rs) quando a propriedade tiver a forma “depois de qualquer operação válida o estado continua consistente”. Para um protocolo com limite real de mensagens, veja também a estratégia de traços ao final.

## Do invariante de representação ao harness

A fila tem três células, um índice de início e um comprimento. O estado lógico é a sequência de valores ativos na ordem de retirada. Duas representações com lixo diferente nas células livres podem observar a mesma fila.

| Obrigação | Como testar simbolicamente | O que uma versão fraca deixaria passar |
|---|---|---|
| Base | Construa `Fila::default()`, confira `inicio < 3` e `len == 0` | Uma prova dos passos que só funciona para estados que o construtor nunca cria |
| Entrada do passo | Gere todos os bytes, início e comprimento. Assuma apenas `inicio < 3 && len <= 3` | Assumir `len < 3` elimina a recusa obrigatória |
| Inserção com espaço | Retorno de sucesso, comprimento anterior mais um, prefixo antigo preservado e novo último valor | Testar só o novo valor permite corromper a cabeça |
| Retirada com dados | Devolver o primeiro valor, reduzir o comprimento em um e deslocar o restante | Consultar apenas o primeiro elemento não detecta perda do segundo |
| Falha | Exigir a variante correta, o argumento devolvido quando aplicável e estado intacto | Uma recusa correta acompanhada de escrita |
| Saída de todo passo | Verificar o invariante **antes** de interpretar o novo estado | `assume` depois da chamada apaga do domínio os estados corrompidos |

Em [fila.rs](../assets/estado/fila.rs), `linear` escreve as três rotações como padrões explícitos. Se a implementação errar a aritmética modular, o oráculo continua independente. Compare apenas o prefixo ativo nos sucessos. A igualdade física na falha é uma obrigação adicional deste exemplo. Se a API autoriza alterar um contador de falhas, separe esse campo.

### Por que esta decomposição funciona

Se o construtor estabelece o invariante e **cada** operação preserva o invariante e implementa a transição lógica para qualquer estado válido, uma indução externa compõe os passos para qualquer sequência finita dessas operações. Os harnesses verificam a base e os passos. Registre explicitamente o argumento de composição e o conjunto de operações. Um novo construtor, desserializador, iterador mutável, método de limpeza ou caminho de erro gera obrigações adicionais.

A capacidade continua fixa em três. A prova de uma instância const-generic também vale apenas para os parâmetros instanciados. Em uma fila genérica, reveja `N == 0`, overflow de `inicio + len` e regras para itens com destrutores. Esses casos não aparecem na representação com três bytes.

## Limites e laços ocultos

Copie a pasta [estado](../assets/estado/) inteira e rode os comandos nessa cópia.

```console
cargo kani --harness fila::provas::inserir --exact
cargo kani --harness fila::provas::inserir --exact --unwind 1
```

A segunda execução é um controle de insuficiência de limite. Com Kani 0.68.0, ela acusou `unwinding assertion loop 0` tanto no laço explícito quanto em `<builtin-library-memcmp>`. A comparação estrutural de arrays também gera trabalho. Aqui o prefixo comparado tem no máximo dois elementos e a comparação física pode percorrer três bytes. `#[kani::unwind(4)]` passou com as verificações de desenrolamento ativas.

Se o custo explodir, observe primeiro qual operação gerou o laço. Separe a propriedade de comprimento da propriedade por elemento. Para uma relação universal sobre posições, um único índice simbólico arbitrário dentro da faixa pode substituir o laço. Confira o estado vazio em separado para evitar que a restrição do índice o elimine.

```rust
// Após provar que a inserção teve sucesso e que o comprimento aumentou.
let i: usize = kani::any();
if i < antes.len {
    assert_eq!(linear(&f)[i], linear(&antes)[i]);
}
assert_eq!(linear(&f)[antes.len], x);
```

Não substitua por `i % antes.len`. A fila vazia tornaria o divisor zero.

## O controle que retorna sucesso e perde um caso

Na cópia temporária, altere só `kani::assume(valida(&f))` para `kani::assume(valida(&f) && f.len < 3)`. Repita a primeira chamada. Na execução observada, o processo retornou zero, com `VERIFICATION:- SUCCESSFUL`, `1 of 2 cover properties satisfied` e `UNSATISFIABLE` para `cheia`. A prova perdeu exatamente o caso de recusa. Trate a falta de uma testemunha exigida como lacuna mesmo quando a CLI retorna sucesso.

Restaure o domínio. Agora substitua o índice de escrita `(self.inicio + self.len) % 3` por `self.len`. As duas coberturas podem passar e as asserções falham. Para reproduzir com a API pública, encha com 7, 8, 9, retire 7, insira 10 e esvazie. A ordem correta é 8, 9, 10. O teste `volta_ao_inicio` executa essa sequência.

Ao executar a suíte inteira, lembre que o gerador é compartilhado. Excluir a fila cheia também elimina a testemunha `remove na borda` de `retirar`. O primeiro diagnóstico do conferidor depende da ordem dos harnesses. Confira todas as coberturas do relatório.

## Quando o histórico é parte da regra

Para uma regra como “nenhum evento depois de fechar”, modele também a fase do protocolo. Se a ordem de operações é relevante, gere um array de comandos simbólicos e um comprimento de 0 a N. Comece no construtor, compare resultado e estado com um modelo independente **após cada comando**, incluindo os rejeitados. Cubra histórico vazio, lotação, falha intermediária seguida de sucesso e volta ao estado inicial.

Guarde o primeiro prefixo divergente. Remova blocos de operações e repita desde a base, mantendo a mesma classe de falha. Um traço de até N chamadas responde a uma pergunta limitada. Para passar à prova por transição, incorpore ao estado lógico o menor histórico que determina as próximas respostas.
