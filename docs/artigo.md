# Precisamos trocar de linguagem para confiar no código gerado por IA?

[Catálogo de skills](../README.md) · [Reproduzir o experimento](../examples/reserva/README.md) · [Proposta técnica](proposta.md)

Uma função de quatro linhas rejeitou uma reserva válida. Os testes passaram. Uma comparação com outra implementação, em 46.656 combinações, também passou. Ao verificar o contrato para entradas simbólicas, o Kani rejeitou a função.

O erro foi introduzido de propósito. O experimento responde a uma pergunta prática para quem revisa código sugerido por uma LLM. Como descobrir que o programa viola uma regra mesmo quando ninguém escreveu um teste para aquela entrada?

## A regra vem antes do código

Um projeto tem uma cota. Dados o uso atual, o pedido e o limite, a função deve aceitar exatamente as reservas que cabem. Quando aceita, precisa devolver o uso atualizado. Os três argumentos são inteiros sem sinal de 32 bits.

Se a especificação disser apenas que toda reserva aceita cabe na cota, uma implementação que recusa tudo estará correta segundo essa regra. É por isso que a primeira tarefa de revisão é conferir se a especificação também obriga o programa a aceitar pedidos válidos.

Sejam u o uso, p o pedido e l o limite. Calculamos a soma nos naturais.

$$
\operatorname{reservar}(u,p,l)=
\begin{cases}
\operatorname{Some}(u+p) & u+p\le l \\
\operatorname{None} & u+p>l
\end{cases}
$$

Na implementação Rust, checked_add sinaliza estouro. Na pós-condição, a soma é calculada em u64. A maior soma de dois u32 é 2³³ − 2, portanto cabe no tipo usado para conferir o resultado. A referência executável usa outra estratégia, subtraindo o pedido do espaço livre.

## O que escapou aos testes

Introduzimos três alterações em cópias temporárias da função, mantendo a regra fixa. A grade de comparação usa 36 valores em cada uma das três posições. Os testes originais incluem uma grade menor que se sobrepõe a essa amostra.

| Alteração | Testes originais | Diferenças na grade de 46.656 | Pós-condição no Kani |
|---|---|---:|---|
| Nenhuma | Passaram | 0 | Satisfeita |
| Recusar pedidos fora de i32 | Passaram | 70 | Violada |
| Impedir que o uso alcance exatamente a cota | Falharam | 543 | Violada |
| Tratar 65.535 como valor reservado | Passaram | 0 | Violada |

A última alteração acrescenta uma única decisão.

```rust
if pedido == u32::from(u16::MAX) { return None; }
```

O número 65.535 não aparece na grade. Com uso zero e limite 65.535, pedir 65.535 deveria produzir Some(65535). A função modificada devolve None. Esse exemplo ficou registrado como regressão.

O [Kani](https://github.com/model-checking/kani) verifica a implementação sob seu modelo com entradas simbólicas. A tripla de u32 representa 2⁹⁶ combinações. Isso descreve o domínio da propriedade, não uma contagem de testes executados. O núcleo não tem laços nem restrições adicionais de entrada. Os [contratos de função](https://model-checking.github.io/kani/reference/experimental/contracts.html) usados no exemplo são experimentais.

O ensaio demonstra a detecção desses três erros escolhidos. Ele não estima a qualidade de uma LLM nem a taxa de defeitos de software crítico.

## Onde entra a prova matemática

O [Verus](https://verus-lang.github.io/verus/guide/) permite escrever proposições, lemas e contratos em um subconjunto de Rust com extensões para especificações. Uma função pode exigir que a soma caiba em u32. Nesse caso, quem a chama em código verificado precisa demonstrar essa condição.

No exemplo da reserva, a ideia é verificar que o uso não ultrapassa o limite e que o pedido cabe no espaço restante. Se u ≤ l e p ≤ l − u, então u + p ≤ l ≤ 2³² − 1. Logo, a soma cabe em u32. Essa é a justificativa matemática da chamada.

Para um laço, a estratégia muda. Ao examinar um vetor, podemos manter a afirmação de que todos os elementos anteriores ao índice atual são zero. A cada passo, a prova precisa justificar o acesso e preservar essa afirmação. O [tutorial oficial de invariantes](https://verus-lang.github.io/verus/guide/while.html) apresenta a técnica.

Os [exemplos em Verus](../examples/reserva/verus/) usam uma implementação separada. Na [execução registrada](../examples/reserva/evidencias/verus.txt), o Verus confirmou as provas de contratos e limites e rejeitou a versão que recusava a igualdade. As medições da tabela são do Kani e dos testes Rust.

## A experiência de produção

A [AWS descreve o uso de Verus no IAM](https://www.amazon.science/blog/formally-verifying-authorization-decisions-with-verus). A equipe verificou regras de autorização e também confrontou o modelo com a implementação anterior por testes diferenciais e fuzzing. O caso ilustra por que vale investir tanto na prova quanto na validação da regra que se escolheu provar.

## O que muda para uma equipe que usa LLMs

Uma equipe pode revisar o contrato antes de pedir uma implementação, executar o verificador sobre o código proposto e transformar cada contraexemplo em regressão. A revisão humana continua indispensável quando a mudança altera a propriedade, introduz uma suposição ou reduz o domínio.

O [Rattle](https://github.com/anthropics/rattle) vai além ao [relacionar a representação intermediária ao executável modelado](https://github.com/anthropics/rattle/blob/main/rattle/compiler/backend/refinement/README.md). O fluxo convencional com Rust, Verus e Kani ainda confia na compilação. Também não se pode deduzir das provas de uma função isolada que duas reservas simultâneas serão gravadas corretamente.

Para equipes que precisam verificar regras funcionais do código gerado por IA, há razões concretas para começar em Rust. É possível sujeitar a contribuição da LLM a obrigações matemáticas sem migrar a aplicação para o Rattle. Se o requisito alcançar os bytes do executável, a decisão exige outra análise.
