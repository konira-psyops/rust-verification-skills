---
name: rust-kani
description: Crie e depure provas simbólicas em Rust com cargo kani e CBMC. Use para harnesses de estado, assume, cover, unwind, contratos mutáveis com old e modifies, proof_for_contract, stub_verified, playback e regressões.
license: MIT
---

# Verificar Rust com Kani

Associe cada propriedade à função que a aplicação chama. Um harness é uma função de entrada para o verificador. O que ele deixa de fora também fica fora da conclusão.

## Escolher o formato da prova

| Pergunta | Como montar a prova | Caso executável |
|---|---|---|
| A resposta é exata para todos os valores de máquina? | Compare a API com um cálculo independente. Teste também composição, sem usá-la como único oráculo | [Intervalo e concatenação](assets/intervalo.rs) |
| Uma estrutura preserva a ordem ao mudar de estado? | Verifique construtor, invariante privado, projeção lógica e um passo arbitrário por operação. Cubra fila vazia, cheia e retorno ao início | [Fila circular](assets/estado/fila.rs) e [prova por transição](references/estado.md) |
| Uma operação recusada deixa o estado intacto? | Capture uma cópia independente antes da chamada. Confira o retorno e o estado mesmo nos erros | [Débito](assets/estado/saldo.rs) |
| Posso substituir um auxiliar pelo seu contrato? | Compare o corpo real, a prova do auxiliar e a prova modular do chamador na mesma revisão | [Contratos mutáveis e playback](references/contratos.md) |
| Por que uma alteração incorreta ainda passa? | Confronte descoberta, cobertura e asserções. Reproduza a restrição que exclui a fila cheia | [Diagnóstico](references/diagnostico.md) e [controle de cobertura](references/estado.md) |
| Como detectar uma asserção removida mesmo com todas as coberturas satisfeitas? | Confira harnesses, asserções nomeadas e testemunhas contra um plano independente | [Conferência do relatório](references/diagnostico.md#conferir-o-relatório-em-ci) e [utilitário em Rust](scripts/conferir/main.rs) |

## Identificar a execução

Na raiz do projeto alvo, leia o manifesto, a toolchain, a configuração do Cargo e os comandos de CI. Liste pacotes e alvos com `cargo metadata --no-deps --format-version 1`. Confira `cargo kani --version` e `cargo kani --help`. Preserve as features e a seleção de pacotes da tarefa. Em workspaces, selecione a crate com `-p NOME`. Descubra os aliases locais antes de usá-los.

Sem Kani funcional, siga a [instalação oficial](https://model-checking.github.io/kani/install-guide.html) quando a preparação do ambiente fizer parte do trabalho. É possível escrever o harness e rodar os testes comuns antes disso. Registre a prova como pendente. Não adicione uma dependência de produção para resolver `kani`.

## Escrever uma obrigação

1. Declare a relação entrada → resultado e estado final. Liste erros permitidos e o que deve permanecer intacto. Para `Option`, teste também se toda entrada válida tem sucesso.
2. Use um módulo `#[cfg(kani)]` conectado à raiz da crate. Em `#[kani::proof]`, obtenha entradas simbólicas com os tipos reais e chame o símbolo de produção. Verifique o efeito com `assert!` ou `assert_eq!`. Calcule a referência por um caminho independente, com largura suficiente.
3. Justifique cada `kani::assume` por uma precondição do chamador. Verifique essa condição no chamador. Se a API aceita dados inválidos para devolver um erro, mantenha esses dados no domínio.
4. Use `kani::cover!` para procurar testemunhas de cada decisão relevante após as restrições. Confira os resultados individuais, inclusive nas fronteiras. Uma testemunha demonstra existência. A propriedade universal precisa de uma asserção.

Exemplo para uma função `fim(i, n, t)` que retorna o fim exclusivo de um intervalo de tamanho `n` dentro de um buffer de tamanho `t`. A maior soma de dois `u32` cabe em `u64`.

```rust
#[cfg(kani)]
#[kani::proof]
fn intervalo_exato() {
    let (i, n, t): (u32, u32, u32) = kani::any();
    let s = u64::from(i) + u64::from(n);
    let r = fim(i, n, t);
    assert_eq!(r.map(u64::from), (s <= u64::from(t)).then_some(s));
    kani::cover!(n > 0 && r == Some(t), "igualdade aceita");
    kani::cover!(s > u64::from(u32::MAX) && r.is_none(), "overflow recusado");
}
```

Para conferir um contrato anexado à API, use `#[cfg_attr(kani, kani::ensures(...))]` na função e um harness `#[kani::proof_for_contract(fim)]` que a chama com argumentos simbólicos. Confira o suporte experimental na versão instalada e execute `cargo kani -Z function-contracts`. Revise `requires` e os efeitos de escrita permitidos. Ao substituir um corpo por um contrato, identifique onde esse contrato foi provado sobre a implementação e em quais condições.

## Executar e interpretar

- Comece por `cargo test` e `cargo kani` na crate sem atributos experimentais. Para iterar, acrescente `--harness NOME`. Com `--exact` copie o caminho completo de `Checking harness`. Ao final repita a suíte solicitada sem filtro de harness.
- Para laços, justifique o maior número de iterações, inclua a avaliação de saída e confira as verificações de desenrolamento. Um array simbólico de quatro bytes cobre aquele comprimento. Para comprimentos menores, varie também o tamanho do prefixo.
- Leia [diagnóstico e reprodução](references/diagnostico.md) se faltarem harnesses, houver uma falha, um aviso de modelagem ou uma cobertura pendente. Não desative verificações para obter sucesso.
- Informe versão, comandos, alvos, nomes executados, coberturas, hipóteses, limites, falhas e lacunas. Separe a prova da função, a prova de composição e os testes. O resultado vale para o modelo analisado, sem estabelecer equivalência com o binário distribuído.

## Escolher entradas sem mascarar falhas

| Tipo | Construção | Risco a controlar |
|---|---|---|
| Fatia de até N bytes | Gere `let buf: [u8; 8] = kani::any();` e `let n: usize = kani::any();`. Para N = 8, assuma `n <= buf.len()` e passe `&buf[..n]` | O comprimento zero e o máximo precisam de testemunhas. Se a API recebe também um tamanho declarado externo, gere esse campo separadamente e permita que exceda a fatia |
| Enum ou estrutura pública | Use `#[cfg_attr(kani, derive(kani::Arbitrary))]` se os campos admitirem geração independente | Invariantes entre campos exigem um construtor verificado ou uma hipótese justificada |
| Inteiro convertido para índice | Gere o tipo da entrada, faça a conversão dentro do código sob teste e cubra sua falha quando possível | Gerar o tipo de destino já convertido pode excluir valores fora da faixa |
| Estado compartilhado | Faça uma projeção para valores próprios antes de chamar a operação | Clonar um `Arc` pode apontar para o mesmo objeto. Compará-lo depois com o original pode produzir uma igualdade trivial |

Quando uma cobertura falhar, coloque uma testemunha logo depois de cada hipótese para localizar a primeira restrição que esvazia o caminho. Quando uma asserção falhar, confirme se o cálculo de referência também pode entrar em pânico. Em `cond.then_some(a + b)`, a soma é avaliada mesmo com condição falsa.

## Executar o exemplo aritmético

Copie [Cargo.toml](assets/Cargo.toml) e [intervalo.rs](assets/intervalo.rs) para uma pasta temporária vazia. Execute ali, com Kani instalado. A feature `contratos` é definida nos manifestos destes exemplos. Confira as features reais da crate de destino.

```console
cargo test
cargo kani
cargo kani -Z function-contracts --features contratos --harness provas::pos_condicao --exact
cargo kani -Z function-contracts --features contratos
```

A primeira execução simbólica verifica `caminhos` por subtração e `concatenacao` por composição. A última inclui `pos_condicao`. Confira as seis coberturas de caminhos e uma de composição. Para testar a sensibilidade, troque apenas `limite <= total` por `limite < total` na cópia. A pós-condição deve falhar na igualdade. Restaure a cópia e repita a execução completa.

## Executar as provas de estado

Copie separadamente a pasta [estado](assets/estado/) inteira para um diretório temporário. Ela tem seu próprio manifesto. Dentro da cópia, execute com Kani 0.68.0 ou confira as opções equivalentes na versão disponível.

```console
cargo test
cargo kani list
cargo kani
cargo kani -Z function-contracts -Z stubbing --features contratos
```

Espere quatro harnesses e seis coberturas na execução direta e seis harnesses e oito coberturas na execução modular completa. A repetição das coberturas de saldo em dois modos é intencional. O comando `list` acima enumera a configuração padrão. Confira a seleção com features na própria saída de verificação. Em 0.68.0, `cargo kani list --features contratos` rejeita o argumento.
