# Contratos verificáveis no ecossistema Rust

[Catálogo de skills](../README.md) · [Artigo](artigo.md) · [Reproduzir o experimento](../examples/reserva/README.md)

**Proposta técnica • 21 de dezembro de 2026 • Edição Cargo**

## Decisão

Manter uma interface de desenvolvimento única para pessoas e agentes. A equipe escreve o código e as propriedades em Rust, declara a configuração em Cargo e recebe um resultado que pode bloquear a entrega. Um mecanismo externo pode executar a prova sem exigir que o desenvolvedor escreva noutra linguagem.

No piloto, Cargo aciona o Kani e o Kani usa CBMC. A biblioteca publicada não vincula nenhum desses componentes. O programa de automação é uma segunda crate Rust, separada da aplicação. O projeto dispensa Lean, Make e scripts de shell. A reprodução foi feita em Linux x86-64.

## O que aproveitar do Rattle

O [Rattle](https://github.com/anthropics/rattle) associa contratos a funções, transforma esses contratos em obrigações sobre sua representação intermediária e verifica a preservação de comportamentos até um modelo de execução em x86-64 Linux. O [teorema do backend](https://github.com/anthropics/rattle/blob/main/rattle/compiler/backend/refinement/README.md) e o [modelo de ameaças](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md) explicam as hipóteses, inclusive a confiança na tradução inicial e as restrições para código estrangeiro. O projeto se declara experimental e desaconselha o uso em produção.

Propomos transferir a disciplina de especificação e prova para o fluxo de produção Rust. A equivalência alcançada neste exemplo é funcional, restrita aos contratos do modelo do Kani. A [geração usual de código pelo rustc](https://rustc-dev-guide.rust-lang.org/backend/codegen.html), o LLVM, o vinculador e a plataforma permanecem na base de confiança.

## Regra formal

Para uso u, pedido p e limite l, todos u32, seja s a soma matemática de u e p. O contrato exige Some(s) exatamente quando s ≤ l, e None nos demais casos. Não há pré-condição sobre o uso inicial. Rejeitar tudo satisfaria uma regra que só limitasse valores aceitos. A equivalência exclui essa implementação.

A produção usa checked_add. A pós-condição usa u64, pois a maior soma de dois u32 é 2³³ − 2. A referência para testes calcula o espaço livre por subtração. Essa diferença evita copiar a mesma expressão em todos os mecanismos.

| Verificação | Obrigação e alcance |
|---|---|
| pos_condicao | Atributo kani::ensures no símbolo real, exercitado por proof_for_contract. Abrange as triplas u32. |
| contrato | Asserções explícitas de aceitação e valor exato, mais quatro coberturas de caminhos relevantes. |
| composicao | Dois pedidos sucessivos, sem publicar estados intermediários, devem ter o mesmo resultado que um pedido agregado. Abrange quatro u32 e mais duas coberturas. |

São três harnesses para duas propriedades, com redundância intencional. O domínio é simbólico, sem kani::assume. Os [contratos de função do Kani](https://model-checking.github.io/kani/reference/experimental/contracts.html) são experimentais. O atributo só entra na compilação de verificação. O comando cargo test isolado não executa essas provas. Os [resultados de cobertura](https://model-checking.github.io/kani/verification-results.html) são testemunhos de alcançabilidade, não uma porcentagem de correção.

## Resultado reproduzido

A versão original passou nos três harnesses e nos seis objetivos de cobertura. A grade determinística usa 0 a 31, 2³¹ − 1, 2³¹, 2³² − 2 e 2³² − 1 em cada posição. A execução release foi comparada com uma referência também em Rust. Essa amostra não prova a versão otimizada.

| Versão | Testes originais | Divergências em 46.656 | Pós-condição |
|---|---|---:|---|
| Original | Passaram | 0 | Satisfeita |
| Conversão restritiva para i32 | Passaram | 70 | Violada |
| Rejeição da igualdade | Falharam | 543 | Violada |
| Recusa de 65.535 | Passaram | 0 | Violada |

O terceiro defeito mostra por que uma propriedade bem escolhida complementa a amostragem. O número 65.535 ficou fora de todas as posições da grade. A regressão correspondente exige que reservar(0, 65535, 65535) devolva Some(65535). As mudanças são artificiais e não medem uma taxa geral de detecção.

No segundo defeito, a verificação de composição também rejeita a cópia porque verifica a pós-condição da função chamada. O motivo registrado é a violação da pós-condição. Isso não demonstra que a igualdade de composição isolada seja falsa.

## Fluxo de entrega

1. Definir o efeito protegido, o domínio e os dois sentidos da decisão. Revisar a especificação independentemente da implementação.
2. Manter a regra pura, validar a entrada externa e registrar hipóteses sobre dependências. Executar testes comuns na edição local.
3. Verificar o símbolo usado em produção, conferir a presença dos harnesses e a alcançabilidade dos casos relevantes. Preservar contraexemplos como regressões.
4. Rodar `cargo verificar` em `examples/reserva/` na revisão candidata. Bloquear falhas de ferramenta, verificações omitidas e resultados inconclusivos. A automação verifica os nomes e as contagens esperados para o piloto. A revisão humana continua necessária para evitar enfraquecimento da especificação.
5. No ambiente de entrega, guardar a revisão, Cargo.lock, versões, alvo, features, opções de compilação, relatório e identificação do artefato. Refazer as verificações ao alterar essas condições.

## Como expandir sem impor outra linguagem

Preferir uma crate ou subcomando Cargo mantido. Usar um processo separado quando houver ferramenta de linha de comando apropriada. Se o mecanismo só oferecer uma ABI C, encapsulá-lo em uma crate adaptadora, com interface segura e versões fixas. Isolar o código unsafe, explicitar posse, duração, alocação e erros. Uma chamada FFI bem-sucedida não transfere ao componente externo as garantias do Rust.

Para estruturas arbitrárias ou provas por indução, avaliar [Verus via Cargo](https://verus-lang.github.io/verus/guide/cargo_verus.html). A equipe pode escrever invariantes e contratos com macros no código Rust. É preciso revisar [componentes confiados](https://verus-lang.github.io/verus/guide/tcb.html) e [limitações](https://verus-lang.github.io/verus/guide/verus-guarantees.html). A AWS descreve [uma aplicação real na autorização do IAM](https://www.amazon.science/blog/formally-verifying-authorization-decisions-with-verus).

Na reprodução posterior do piloto, `cargo provas-verus` executou o binário Verus sobre [fontes independentes](../examples/reserva/verus/). O [registro da execução](../examples/reserva/evidencias/verus.txt) mostra as duas verificações bem-sucedidas e a violação esperada da pós-condição no controle negativo. A equivalência com a função da crate continua fora do escopo.

Conforme a necessidade, acrescentar [proptest](https://github.com/proptest-rs/proptest) para geradores, [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) para parsers, [Miri](https://github.com/rust-lang/miri) para comportamento indefinido nas execuções observadas e [Loom](https://github.com/tokio-rs/loom) para modelos de concorrência. Essas extensões não participaram dos resultados.

O modelo anterior em naturais foi substituído, para este piloto, por obrigações sobre o domínio efetivo u32. A prova não se estende a naturais arbitrários, transações de banco, chamadas externas nem ao binário final. Uma reserva correta por chamada ainda exige coordenação para impedir que duas gravações concorrentes consumam a mesma cota.

## Documentação de reprodução

[Cargo e aliases](https://doc.rust-lang.org/cargo/reference/config.html) · [Instalação do Kani](https://model-checking.github.io/kani/install-guide.html) · [Guia do Kani](https://model-checking.github.io/kani/tutorial-first-steps.html) · [Suporte a recursos de Rust](https://model-checking.github.io/kani/rust-feature-support.html) · [Rattle e exemplos originais](https://github.com/anthropics/rattle/blob/main/rattle/README.md).
