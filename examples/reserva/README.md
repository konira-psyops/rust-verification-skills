# Exemplo de verificação de uma reserva de cota

[Catálogo de skills](../../README.md) · [Artigo](../../docs/artigo.md) · [Proposta técnica](../../docs/proposta.md)

A função [reservar](src/lib.rs) deve aceitar um pedido exatamente quando a soma do uso atual e do pedido cabe na cota. O experimento introduz uma recusa indevida para o pedido 65.535 em uma cópia temporária. Os testes originais e a comparação de 46.656 entradas deixam o erro passar. O Kani detecta a violação da pós-condição.

Este projeto Cargo é uma demonstração opcional. Para reproduzi-la, entre nesta pasta a partir da raiz do repositório. Execute **todos os comandos seguintes** aqui.

```sh
cd examples/reserva
```

## 1. Rodar apenas com Rust

O arquivo [rust-toolchain.toml](rust-toolchain.toml) fixa a versão do Rust. Se precisar prepará-la, use `rustup toolchain install 1.100.1 --profile minimal --component clippy --component rustfmt`.

```sh
cargo test --locked
cargo run --locked --release --example comparar
```

Confira os [testes originais](tests/originais.rs), as [regressões](tests/regressoes.rs) e a [referência por subtração](examples/comparar.rs). A versão correta deve produzir zero divergências.

## 2. Reproduzir o defeito com Kani

A automação confere a saída do Kani 0.68.0 com CBMC 6.11.0. Se essa versão ainda não estiver disponível, execute `cargo install --locked kani-verifier --version 0.68.0` e depois `cargo kani setup`.

```sh
cargo demo
```

O comando verifica o original e a cópia defeituosa. Na cópia, a regressão mostra `None` em vez de `Some(65535)`. A automação descarta a cópia ao terminar. Veja a [saída de referência](evidencias/demo.txt).

| Comando | O que executa |
|---|---|
| `cargo test --locked --test originais` | Apenas os dois testes anteriores às regressões |
| `cargo provar` | Os [três harnesses](src/provas.rs) do original e as seis coberturas |
| `cargo sentinela` | Apenas o controle negativo de 65.535 |
| `cargo kani -Z function-contracts --harness pos_condicao` | A saída completa da pós-condição |
| `cargo verificar` | Formatação, Clippy, testes em debug e release, comparação, Kani e três controles negativos |

Na [verificação completa](evidencias/verificacao.txt), `FAILED` é esperado nos controles negativos. Confira o código de saída do comando. A automação falha se a versão original for rejeitada ou se uma mutação escapar à verificação prevista.

## 3. Executar as provas separadas com Verus

Siga o [guia de instalação do Verus](https://github.com/verus-lang/verus/blob/main/INSTALL.md). Preserve os binários e bibliotecas da distribuição juntos. Disponibilize `verus` no PATH ou defina `VERUS` com o caminho absoluto do executável.

```sh
cargo provas-verus
```

O comando roda `verus --no-cheating` em cada arquivo. [Contratos](verus/contratos.rs) e [limites](verus/limites.rs) devem passar. O [controle negativo](verus/falha_esperada.rs) deve falhar especificamente na pós-condição. Confira a [saída do Verus](evidencias/verus.txt).

A implementação em Verus é separada da função Rust verificada pelo Kani. As provas cobrem os respectivos programas. A equivalência entre eles permanece fora do experimento.

## Como funcionam os comandos

Os [atalhos do Cargo](.cargo/config.toml) chamam a automação em [xtask](xtask/src/main.rs). Preserve a pasta oculta `.cargo/` ao copiar o exemplo. O [comando do Verus](xtask/src/verus.rs) é independente de `cargo verificar`. A automação confere nomes, contagens e mensagens em inglês. Revise essas expectativas ao trocar versões ou alterar as propriedades.
