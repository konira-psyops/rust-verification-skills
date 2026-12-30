# Contratos mutáveis e verificação modular

Use [saldo.rs](../assets/estado/saldo.rs) como exemplo de uma fronteira pública total em torno de um auxiliar parcial. A API `tentar` aceita todo par de `u16`, devolve sucesso exatamente quando há saldo e o preserva integralmente em caso de recusa. Somente o auxiliar `debitar` pode pressupor saldo suficiente.

## Quatro cláusulas com papéis diferentes

| Forma | Quem deve justificá-la |
|---|---|
| `kani::requires(n <= *saldo)` | Cada chamador que entra no auxiliar. O harness de contrato trabalha sob a hipótese |
| `kani::modifies(saldo)` | O corpo só pode escrever nas posições permitidas. A cláusula autoriza escrita e deixa o valor final por especificar |
| `kani::ensures(\|_\| u32::from(*saldo) + u32::from(n) == u32::from(old(*saldo)))` | O corpo deve relacionar o valor final à entrada. As conversões impedem que a soma do oráculo estoure |
| `#[kani::stub_verified(debitar)]` | Ao verificar o chamador, substituir o corpo pelos efeitos permitidos e pelas garantias. Verificar o corpo separadamente continua essencial |

Mantenha `old` sobre uma captura simples e sem efeitos. Por exemplo, capture `old(*saldo)` e faça as contas alargadas depois. Para dois campos independentes, preserve explicitamente tudo que a especificação exige e restrinja o conjunto de escrita ao necessário. Uma pós-condição que limita só o retorno deixa o estado mutável indeterminado para o chamador.

## Três execuções que respondem a perguntas diferentes

Copie [estado](../assets/estado/) e trabalhe em sua raiz. A feature Cargo `contratos` só controla este exemplo. As opções `-Z` controlam o verificador.

```console
cargo kani --harness saldo::provas::direto --exact
cargo kani -Z function-contracts -Z stubbing --features contratos --harness saldo::provas::auxiliar --exact
cargo kani -Z function-contracts -Z stubbing --features contratos --harness saldo::provas::modular --exact
cargo kani -Z function-contracts -Z stubbing --features contratos
```

1. **Direto sem a feature**. `conferir` chama a implementação e usa `checked_sub` como referência. Verifica também o caminho que rejeita o pedido. Serve de controle sem transformação experimental dos contratos.
2. **Auxiliar**. `proof_for_contract` estabelece a relação do corpo com o contrato para entradas admissíveis. Um `requires` contraditório pode torná-lo inútil. O chamador deve alcançar casos admitidos e rejeitados.
3. **Modular**. O mesmo `conferir` opera com o resumo do auxiliar. Uma chamada indevida viola `requires`. Se as garantias forem fracas, o resumo pode permitir uma saída que o corpo real nunca produz.

No exemplo completo, as verificações diretas do módulo da fila também entram no resultado. Exija quatro harnesses sem a feature e seis com ela. Observe quais nomes rodaram. Selecionar apenas `modular` durante o desenvolvimento não confirma que o corpo do auxiliar foi aprovado nessa revisão.

## Diagnóstico pela divergência entre os resultados

| Resultado | Hipótese a testar | Próximo passo |
|---|---|---|
| Direto passa, auxiliar falha | O contrato privado diz mais que o corpo cumpre ou omite uma escrita | Leia a cláusula e a localização. Remover `modifies` no exemplo produz `Check that ... is assignable` |
| Auxiliar passa, modular falha em `requires` | O chamador alcança o auxiliar com uma entrada inválida | Eliminar a guarda de recusa em `tentar` produz `Failed Checks: n <= *saldo`. Reponha a guarda ou prove a condição na fronteira correta |
| Direto e auxiliar passam, modular falha na saída | O resumo do auxiliar é fraco demais | Compare as saídas que satisfazem o contrato com as usadas pelo chamador. Fortaleça a relação verdadeira e repita a prova do corpo |
| Modular passa, direto falha | A substituição eliminou comportamento relevante ou os domínios diferem | Confira a revisão do corpo, os geradores, as precondições, as features e os efeitos externos. Preserve o contraexemplo direto |
| A compilação pede `stubbing` | O atributo modular foi compilado mesmo com filtro para outro harness | Nesta versão use ambos os `-Z` ou compile sem a feature experimental |

Na versão 0.68.0 com CBMC 6.11.0 houve avisos de valor não determinístico inserido em `enter_contract_clause` e `exit_contract_clause`. Registre-os com o resultado experimental e mantenha a verificação direta em separado. Se o impacto de um aviso no modelo for incerto, qualifique a conclusão.

## Playback que contém mais de um tipo de caso

Na cópia, altere `if n > *saldo` para `if n >= *saldo`. Execute sem a feature de contratos.

```console
cargo kani --harness saldo::provas::direto --exact -Z concrete-playback --concrete-playback print
```

Procure `Check for assertion` e o texto da propriedade. Também pode haver blocos gerados para `cover`. No ensaio, o par `(0, 0)` violou a decisão de sucesso. O par `(0, 1)` era apenas uma testemunha de recusa. A ordem dos valores segue as chamadas de `kani::any`. A seleção de testemunhas pode variar.

```rust
#[test]
fn pedido_nulo_em_saldo_zero() {
    let mut saldo = 0;
    assert!(tentar(&mut saldo, 0));
    assert_eq!(saldo, 0);
}
```

Confirme a falha desse teste na mutação e o sucesso no original. Se o caso envolver bytes de tipos estruturados, preserve primeiro o playback gerado antes de tentar decodificá-los. Veja os [contratos experimentais do Kani](https://model-checking.github.io/kani/reference/experimental/contracts.html).
