# Memória e concorrência têm obrigações próprias

Copie a pasta [limites](../assets/limites/) inteira para uma área de teste. O [manifesto](../assets/limites/Cargo.toml) utiliza Loom como dependência de desenvolvimento. Para Miri, use uma nightly com os componentes `miri` e `rust-src`. A primeira execução pode exigir preparação do sysroot e download de dependências. Use os comandos a seguir na cópia.

```console
cargo test --lib
cargo +nightly miri test --lib
cargo test --test concorrencia
```

## Sobreposição, limites e inicialização

Em [memoria.rs](../assets/limites/memoria.rs), `abrir(buf, usados, pos)` insere uma lacuna zerada em um buffer inicializado e desloca a cauda em um byte. A versão com ponteiros existe para exercitar as obrigações de memória. Para uma implementação comum sobre bytes, prefira a operação segura `copy_within` usada na referência.

| Antes de uma operação com ponteiros | Justificativa neste exemplo |
|---|---|
| Quantos elementos são lidos e escritos? | `usados - pos`, somente depois de provar `pos <= usados` |
| Onde termina a escrita? | O destino é `[pos + 1, usados + 1)`. A guarda `usados < len` dá espaço para o último byte |
| De onde vem o ponteiro? | `as_mut_ptr` sobre o mesmo empréstimo exclusivo. Os deslocamentos permanecem na alocação ou no limite final para uma cópia vazia |
| Pode haver sobreposição? | Com dois ou mais bytes deslocados, sim. `ptr::copy` admite sobreposição |
| O que torna a cópia de bytes válida? | `u8` tem alinhamento 1, é `Copy` e os elementos da fatia já estão inicializados |
| O que fica intacto? | Prefixo anterior a `pos`, bytes a partir de `usados + 1` e todo o buffer na recusa |

A referência compara o array **inteiro** para comprimentos de fatia de 0 a 5 e oito escolhas para cada índice, incluindo `usize::MAX`. Testar 384 combinações de limites com esse conteúdo fixo não cobre todos os conteúdos possíveis. Miri examina as execuções feitas sob o interpretador.

### Controle isolado com Miri

Na cópia, troque apenas `std::ptr::copy` por `std::ptr::copy_nonoverlapping`. Execute **somente sob Miri** esse caso deliberadamente inválido.

```console
cargo +nightly miri test --lib sobreposicao
```

Para `pos=0` e `usados=3`, origem `[0,3)` e destino `[1,4)` se intersectam. O diagnóstico observado foi `Undefined Behavior: copy_nonoverlapping called on overlapping ranges`. Restaure o original antes de qualquer execução nativa. Um teste comum que por acaso produza os bytes certos não satisfaz a precondição da primitiva.

### O que muda com tipos genéricos e FFI

Para `T` com destrutor, uma cópia bruta pode duplicar a representação de um dono. Desenhe quais posições possuem valores inicializados antes e depois de cada passo. Inclua o caminho de pânico. Quem destrói cada elemento, quantas vezes e com que alocador? Para `MaybeUninit<T>`, separe capacidade do prefixo inicializado. Para tamanhos zero, reveja alinhamento e validade do ponteiro mesmo quando não há bytes a copiar.

Na fronteira FFI, documente unidade de comprimento, validade por toda a chamada, aliasing, nulidade no caso vazio, alinhamento, inicialização e quem retém o ponteiro após o retorno. Uma referência Rust materializada cedo demais já exige validade. Validar alguns inteiros depois não corrige isso. Teste separadamente o adaptador e a integração com a implementação estrangeira.

## Um saldo correto pode ocultar duas concessões

Em [concorrencia.rs](../assets/limites/concorrencia.rs), duas chamadas concorrem pela única unidade disponível, sem reposição. A propriedade precisa observar as duas respostas e o saldo depois dos dois retornos. Exija exatamente um sucesso e saldo zero.

A versão com `compare_exchange` pode ser entendida como uma transição indivisível no sucesso. Na falha da comparação, reavalie a decisão com o valor observado. O modelo usa os tipos de sincronização do Loom dentro de `loom::model`. Uma dependência que continue usando primitivas nativas pode esconder interações do explorador.

Em uma cópia restaurada, substitua o corpo de `reservar` pelo trecho abaixo e execute `cargo test --test concorrencia`.

```rust
let s = saldo.load(SeqCst);
if s == 0 {
    return false;
}
saldo.store(s - 1, SeqCst);
true
```

| Ordem | Cliente A | Cliente B | Saldo |
|---|---|---|---|
| 1 | Lê 1 | | 1 |
| 2 | | Lê 1 | 1 |
| 3 | Grava 0 e aceita | | 0 |
| 4 | | Grava 0 e aceita | 0 |

O controle falhou em `concessoes` com 2 em vez de 1. O saldo final passou. A ordenação `SeqCst` individual das operações não torna o trecho de leitura e escrita indivisível.

### Adaptar a uma API real

1. Defina um modelo sequencial pequeno e as respostas observáveis. Registre chamadas, retornos e estado final. Para buscar uma ordem sequencial válida, preserve a precedência das chamadas que já terminaram antes da próxima começar.
2. Reduza dados e número de threads sem remover a sincronização que decide o resultado. Inclua sucesso simultâneo, recusa, repetição e eventual cancelamento quando esses comportamentos existirem.
3. Prefira exercitar o mesmo código parametrizando a camada de sincronização. Se o exemplo representa outra implementação, relate a lacuna. Guarde limites de exploração, versão e configuração do modelo.
4. Este teste cobre dois participantes e uma unidade. Ele não demonstra justiça, ausência de starvation, correção de um banco de dados nem todas as execuções de outro modelo de memória.

Referências técnicas disponíveis em [Miri](https://github.com/rust-lang/miri), [contrato de copy_nonoverlapping](https://doc.rust-lang.org/std/ptr/fn.copy_nonoverlapping.html) e [Loom](https://docs.rs/loom/latest/loom/).
