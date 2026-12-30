# Do resultado do Kani a uma regressão

Leia o status do processo, o resumo por harness e as propriedades individuais. Guarde a saída integral antes de filtrar. A redação varia por versão.

| Sinal | Próxima verificação |
|---|---|
| Zero harnesses ou nome ausente | Confira pacote, features, caminho do módulo, `#[cfg(kani)]` e filtro. Use `cargo kani list --help` se disponível. Faça uma execução sem filtro e confronte a lista com as obrigações esperadas. |
| `unexpected cfg` | Registre `cfg(kani)` em `check-cfg` no nível que fornece os lints da crate. Preserve a lista anterior. Declarar um cfg como esperado é diferente de ativá-lo. |
| `UNREACHABLE`, cobertura insatisfeita ou asserção vazia | Confira o caminho até a propriedade. Coloque uma cobertura após as suposições e outra no ramo. Reveja retornos antecipados, geradores e restrições contraditórias. |
| `unwinding assertion` | Localize o laço, inclusive em iteradores ou bibliotecas. Num laço simples de até quatro passos, experimente `#[kani::unwind(5)]` e confira novamente. Reduzir o domínio altera a afirmação. |
| `Failed Checks` em uma chamada interna | Identifique a primeira obrigação violada e sua localização. Uma pós-condição da função chamada pode falhar antes da asserção de composição. |
| Timeout | Isole o harness. Se a versão oferecer `--solver`, compare outro solucionador instalado, por exemplo `--solver z3`, mantendo domínio e asserções. Registre o solucionador e a versão. Se reduzir o harness para obter um contraexemplo, repita a prova completa após corrigir. |
| Recurso sem suporte, verificação omitida ou falha de compilação | Registre o que faltou verificar. Reduza o caso mantendo o comportamento relevante. Um stub exige uma hipótese explícita sobre a dependência. |
| Aviso de valor não determinístico inserido pelo backend | Localize a operação e verifique se ela afeta a afirmação. Isole a API em um harness com asserção direta e sem contratos experimentais. Documente a incerteza restante. |

## Conferir o relatório em CI

O [utilitário opcional em Rust](../scripts/conferir/main.rs) lê o JSON 1.0 do **Kani 0.68.0** e uma lista independente de obrigações. O [plano fornecido](../scripts/conferir/estado.json) corresponde à [crate de estado](../assets/estado/) sem a feature de contratos. O utilitário tem manifesto e lockfile próprios e usa `serde` e `serde_json`. Mantenha essas dependências separadas da aplicação.

Copie a skill inteira para um diretório temporário novo. Dentro da cópia de `assets/estado/`, rode os dois comandos em sequência. Interrompa se o primeiro falhar. Em CI, use um arquivo novo por execução para nunca aceitar restos de outra revisão.

```sh
cargo kani -Z unstable-options --export-json resultado.json &&
  cargo run --locked --manifest-path ../../scripts/conferir/Cargo.toml -- ../../scripts/conferir/estado.json resultado.json
```

O primeiro comando exporta o relatório. No segundo, o caminho do plano e o do relatório são relativos ao diretório de execução. O utilitário exige o conjunto exato de nomes, uma execução concluída e as coberturas descritas para cada harness. Rejeita versões fora do esquema validado, coberturas ausentes ou repetidas, propriedades inconclusivas e também `Unreachable`. Essa última condição é conservadora. Inspecione o motivo de um caminho inalcançável antes de adotar a mesma exigência em outra suíte.

Faça dois controles na cópia. Primeiro exporte com `--harness fila::provas::inserir --exact`. O plano exige quatro harnesses e recebe um. Depois repita sem filtro, excluindo a fila cheia como no [ensaio de cobertura](estado.md). O Kani pode encerrar com zero enquanto o utilitário rejeita uma cobertura `Unsatisfiable`. O campo relevante é `verification_results.results[].checks[]` com categoria `cover`. O campo global `coverage.enabled` refere-se a outra modalidade de cobertura.

Para adaptar, escreva um plano por configuração de pacote e features com os nomes completos e os textos de `cover!` exigidos. Dê nomes distintos a cada objetivo no mesmo harness. Revise a lista junto com a especificação, independentemente do relatório atual. O utilitário não estabelece a procedência do JSON nem detecta sozinho se uma asserção foi enfraquecida. Guarde o comando, a revisão, os avisos e a saída integral.

### Quando a cobertura passa e a regra desaparece

No [débito](../assets/estado/saldo.rs), as coberturas demonstram que existem um débito que esgota o saldo e uma recusa. Ainda precisamos exigir a resposta correta e o saldo final para **todas** as entradas. O Kani também relata operações como subtração com risco de overflow na categoria `assertion`. Contar propriedades dessa categoria pode esconder a remoção da regra.

Use `kani::assert(condicao, "decisao do debito")` para identificar uma obrigação pelo efeito que protege. No plano, `assercoes` lista os nomes exigidos por harness. Cada um precisa aparecer uma vez com categoria `assertion` e estado `Success`. O relatório pode conter verificações adicionais, que também precisam passar. Planos anteriores sem esse campo continuam funcionando com **zero asserções nomeadas exigidas**.

Para testar o próprio conferidor, parta de uma cópia íntegra de `assets/estado/`. Retire de `saldo.rs` apenas as duas chamadas a `kani::assert`. Preserve as coberturas e o plano. Repita os comandos acima com um relatório novo. No Kani 0.68.0 passam os quatro harnesses e as seis coberturas. O conferidor deve acusar a ausência de `decisao do debito`. Se a condição virar uma tautologia e mantiver o mesmo nome, essa comparação sozinha não garante a regra. Mude também a implementação em outra cópia e confira se a asserção prevista falha.

### Quando o nome permanece e a regra muda

Parta de outra cópia íntegra. Em `tentar`, troque apenas o retorno final `true` por `n != 1`. Com saldo 1 e débito 1, a operação zera o saldo e informa recusa. Execute separadamente `cargo test debito_unitario` e a verificação simbólica. Devem falhar a regressão do par (retorno, saldo) e a asserção `decisao do debito`.

Para demonstrar o limite do plano, mantenha o defeito na cópia e substitua a condição dessa asserção por `n != 0 || aceito == esperado.is_some()`. A equivalência agora só é exigida para débitos de valor zero. No ensaio com Kani 0.68.0, tanto o Kani quanto o conferidor aprovaram a cópia. A regressão para débito 1 continua distinguindo as versões. Revise alterações no predicado, nos geradores e nas hipóteses mesmo quando o inventário permanecer idêntico.

## Reproduzir

1. Guarde revisão, toolchain, features, comando, nome do harness e diagnóstico. Para uma falha reproduzível, confira as opções de playback da versão. No exemplo desta skill com Kani 0.68.0, a chamada abaixo imprime o caso sem editar o arquivo.

   ```console
   cargo kani -Z function-contracts --features contratos --harness provas::pos_condicao --exact -Z concrete-playback --concrete-playback print
   ```

2. Relacione os valores às chamadas de `kani::any` na ordem executada. Se o caso incluir estado complexo, use o playback compatível antes de simplificar. Para a troca de `<=` por `<`, o caso `assert_eq!(fim(0, 0, 0), Some(0));` já distingue as versões.
3. Transforme a entrada em um `#[test]` comum com o resultado exigido pelo requisito. Confirme que a regressão falha na versão defeituosa. Após a correção, repita o teste, o harness isolado e a suíte. Preserve o contrato durante a correção.
4. Se o exemplo se revelar impossível na aplicação, mostre a validação que o exclui e verifique o chamador antes de restringir o harness.

Consulte os [resultados do Kani](https://model-checking.github.io/kani/verification-results.html) e os [contratos de função](https://model-checking.github.io/kani/reference/experimental/contracts.html) para interpretar a versão em uso.
