---
name: rust-contracts
description: Transforme requisitos de APIs Rust em contratos verificáveis, oráculos e testes diferenciais. Use para revisar rollback, otimizações, índices, memória unsafe com Miri, escalonamentos com Loom ou escolher entre testes, Kani e Verus.
license: MIT
---

# Projetar um contrato em Rust

Comece pela regra que deve sobreviver a uma mudança de implementação. Localize o símbolo público, os chamadores e o estado que eles observam. Leia os testes existentes e confronte o comportamento atual com o requisito. Se houver conflito, indique uma entrada que diferencia as interpretações antes de consolidar a regra.

## Escolher um exemplo próximo

| O que pode dar errado | Exemplo executável | Técnica |
|---|---|---|
| Rejeitar um valor válido ou aceitar overflow | [intervalo.rs](assets/intervalo.rs) | Calcular o oráculo por espaço livre |
| Devolver o erro certo depois de uma gravação parcial | [lotes.rs](assets/lotes.rs) | Comparar variante, índice e saldo para cada prefixo de operações |
| Uma otimização perder duplicatas ou devolver uma posição no índice auxiliar | [indice.rs](assets/indice.rs) | Testar os invariantes de construção e comparar a consulta com busca linear |
| Uma chamada com ponteiro devolver bytes corretos e ainda violar precondições | [memoria.rs](assets/limites/memoria.rs) | Justificar origem, destino, inicialização e sobreposição. Executar com Miri |
| Uma reserva ser concedida duas vezes com saldo final correto | [concorrencia.rs](assets/limites/concorrencia.rs) | Explorar escalonamentos com Loom, verificando as respostas e o saldo |

Para os três primeiros, copie o arquivo para um diretório temporário e use `rustc --edition=2021 --test nome.rs -o testes`. Execute o binário e repita a compilação e a execução com `-O` no compilador. Para os dois últimos, copie a pasta `assets/limites/` com o manifesto e siga o [roteiro de Miri e Loom](references/limites.md). Veja [operações em lote e índices](references/estado.md) para derivar oráculos, reduzir falhas e decidir se uma otimização compensa.

## Especificar antes de implementar

Para cada propriedade, escreva o domínio, as hipóteses justificadas pelo chamador, a relação entre entrada e saída, os efeitos permitidos e ao menos um comportamento errado que deve ser rejeitado.

| API | Obrigações fáceis de esquecer |
|---|---|
| `Option<T>` ou `Result<T, E>` | Todo sucesso é válido, toda entrada válida tem sucesso, o valor é exato e cada variante de erro ocorre nas condições previstas. |
| Estado mutável | Compare antes e depois. Delimite os campos que podem mudar, inclusive em caso de erro. Diferencie operação atômica de efeito parcial permitido. |
| Busca ou ordenação | Para a primeira ocorrência, exclua posições anteriores. Para ausência, exclua todas. Para ordenação, preserve duplicatas e a ordem relativa se houver promessa de estabilidade. |
| Inteiros, índices e conversões | Declare largura, sinal, tratamento de overflow, arredondamento e unidade. Em `usize`, registre o alvo. Em texto, diferencie bytes e fronteiras UTF-8. |

Exemplo para `fim(inicio: u32, tamanho: u32, total: u32) -> Option<u32>`. O intervalo é semiaberto. Seja `s` a soma matemática de início e tamanho. O resultado é `Some(s)` exatamente quando `s <= total`, e `None` nos demais casos. Intervalo vazio no fim é permitido. Não exija que a soma caiba em `u32` na entrada, pois a API também responde a estouros.

| Entrada | Esperado | Defeito que distingue |
|---|---|---|
| `(7, 3, 10)` | `Some(10)` | Recusar igualdade ou devolver só o tamanho |
| `(10, 0, 10)` | `Some(10)` | Rejeitar todo intervalo vazio |
| `(11, 0, 10)` | `None` | Aceitar qualquer intervalo vazio |
| `(u32::MAX, 1, u32::MAX)` | `None` | Aceitar uma soma que deu a volta |

A regra “se retornar um fim, ele cabe” aceitaria uma função que sempre devolve `None`. A regra “aceita se e somente se cabe” ainda permitiria devolver `Some(0)` em todo sucesso. Verifique as três obrigações de decisão, valor e efeitos conforme o tipo.

## Revisar o oráculo antes de confiar no resultado

- **Inteiros**. Amplie os operandos antes da operação. `u64::from(a + b)` ainda soma em `u32` se ambos são `u32`. Para divisão arredondada para cima, com divisor positivo, verifique que o resultado comporta todos os itens e que uma unidade a menos seria insuficiente. Para entradas e resultado `u16`, faça os produtos em `u32`. Trate zero antes de subtrair um.
- **Slices e texto**. Para um intervalo semiaberto prove `inicio <= fim <= len`. Se o resultado for `&str`, verifique também as duas fronteiras de caractere. O intervalo de bytes `0..1` cabe em `"é"` e corta o caractere. Defina o que acontece com dados incompletos, com um sufixo não consumido e com a posição do cursor na falha.
- **Floats**. Decida se o contrato compara bits, ordem total ou erro numérico. Em tolerância mista para valores finitos, explicite `|obtido - referência| <= atol + rtol * |referência|`. Justifique a escala perto de zero e trate NaN, infinitos e zeros com sinal antes de aplicar a expressão. Uma tolerância escolhida após ver uma falha muda o requisito.
- **Efeitos**. Leia o estado anterior por valor, sem compartilhar a mesma célula mutável com a referência. Se um método devolve `Err`, verifique separadamente o valor devolvido, gravações já feitas e se a próxima chamada ainda funciona. Se um callback pode falhar, exercite esse ponto depois de um primeiro efeito bem-sucedido.

Escolha um comportamento incorreto que ainda satisfaria cada cláusula isolada. Para ordenação, uma saída constante satisfaz ordem. A identidade preserva multiplicidades. Ordenar chaves e inverter empates pode satisfazer ambas e violar estabilidade. Use identificadores originais distintos para tornar esse defeito observável.

## Escolher a evidência

- **Testes Rust**. Use `#[test]` para exemplos e regressões. Compare o símbolo real com um oráculo independente em fronteiras e combinações representativas. Se a implementação usa `checked_add`, calcule o espaço livre por subtrações verificadas. Preserve os casos originais para saber o que cada teste detectou.
- **Kani**. Para valores de máquina, caminhos simbólicos e composições finitas, use um módulo `#[cfg(kani)]` com `#[kani::proof]`, entradas `kani::any()`, asserções sobre a API e `kani::cover!` para os ramos críticos. Execute `cargo kani` com os parâmetros do projeto. Exija justificativa para suposições e limites de laço. Confira quais harnesses rodaram.
- **Verus**. Para invariantes, lemas e sequências sem tamanho de teste fixo, formule `requires`, `ensures`, `invariant` e `decreases` sobre a implementação em `verus!`. Use `verus --no-cheating arquivo.rs` para fonte independente ou `cargo verus verify` em crates habilitadas. Uma segunda implementação provada deixa em aberto a equivalência com a primeira.

Combine métodos quando responderem a perguntas distintas. Em mudanças maiores, leia [composição, otimização e evidências](references/composicao.md). Mantenha a API e o contrato acordados. Se uma propriedade for falsa, apresente o caso e a decisão que precisa ser revista.

## Executar e desafiar a regra

1. Na raiz do projeto alvo, confira `Cargo.toml`, toolchain, lints, features, perfis e CI. Use `cargo metadata --no-deps --format-version 1` para selecionar pacote e alvos. Confirme aliases em `cargo --list`. Use `--locked` quando o projeto exigir o lockfile existente.
2. Rode os testes relevantes antes e depois. Para uma crate simples, use `cargo test` e `cargo test --release`. Confira formatação e lints com `cargo fmt --all -- --check` e `cargo clippy --all-targets` segundo o escopo do projeto. Execute separadamente os verificadores necessários.
3. Em uma cópia temporária isolada, altere uma única decisão no corpo, mantendo contrato e testes intactos. Preveja qual obrigação falhará. Confira o erro específico. Se a alteração sobreviver, procure lacunas na propriedade, no domínio ou na seleção do alvo. Uma falha de compilação invalida o controle.
4. Transforme o menor contraexemplo em teste de regressão. Confirme que ele falha com o defeito e passa na versão correta. Não descarte alterações do usuário ao limpar a cópia.
5. Informe o que foi testado, provado, refutado ou ficou inconclusivo, com comandos e escopo. Um teste que passou cobre os casos exercitados. Uma prova depende do modelo e das hipóteses declaradas.

Para uma demonstração sem dependências, copie [intervalo.rs](assets/intervalo.rs) para uma pasta temporária. Ali, execute `rustc --edition=2021 --test intervalo.rs -o testes` e rode o binário gerado. Os dois testes incluem uma grade de 512 triplas. Troque somente `limite <= total` por `limite < total`, recompile e confirme a rejeição da igualdade.
