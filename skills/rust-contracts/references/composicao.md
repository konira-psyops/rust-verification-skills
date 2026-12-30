# Preservar a regra em mudanças maiores

## Contratos por etapa

Separe validação, transformação pura e efeitos externos. Para cada chamada, escreva qual pós-condição estabelece a precondição da próxima. Se esse elo falhar, procure uma validação ausente ou um contrato incompleto. Documente em qual fronteira o sistema passa a confiar em dados externos.

Uma propriedade adicional de `fim(i, n, t)` é que particionar um intervalo contíguo em dois preserva o fim calculado. Com argumentos `u32`, verifique esta relação em um teste parametrizado ou harness.

```rust
let partes = fim(i, a, t).and_then(|meio| fim(meio, b, t));
let junto = a.checked_add(b).and_then(|n| fim(i, n, t));
assert_eq!(partes, junto);
```

Exercite tanto duas partes válidas quanto uma primeira válida e uma segunda inválida. A equivalência também vale para uma implementação que sempre falha. Mantenha a propriedade de resultado exato em separado. Se a primeira chamada gravar estado, compare também a gravação observável quando a segunda falhar.

## A decisão está correta e o chamador passa os valores errados

Considere uma página mista. Se houver escritas, ela precisa conter pelo menos um documento e um blob. Uma falha anterior impede a publicação. O predicado recebe o total de escritas e a quantidade de blobs. Verificá-lo para todos os pares de contadores ainda deixa uma pergunta aberta. Quem garante que os contadores descrevem a página?

Teste o caminho público com operações concretas. Construa o oráculo sobre os itens efetivamente preparados, sem reutilizar os contadores do carregador.

| Sequência | Efeito que o chamador deve produzir |
|---|---|
| Página vazia | Concluir sem avançar a posição |
| Dois documentos | Recusar a página mista e preservar a posição |
| Um documento e um blob | Aceitar a página e propor a próxima posição |
| Um documento e uma tentativa de blob que falha, mesmo se o cliente ignorar o erro | Recusar a conclusão e impedir a publicação parcial |

Em uma cópia, passe `1` como quantidade de blobs sempre que houver duas escritas. Mantenha a função de decisão intacta. A prova local continua válida. O teste com dois documentos deve reprovar o chamador. Se passar, confira se o teste percorre o caminho de produção e observa o efeito protegido. Para um protocolo com confirmação posterior, diferencie propor a posição de gravá-la.

## Otimização sob contrato fixo

1. Preserve uma referência simples e independente. Fixe a semântica observável, inclusive ordem, duplicatas, erros e, para floats, tratamento de NaN e tolerância justificada.
2. Meça a implementação existente em release com entradas pequenas, grandes e adversas. Fixe alvo, features e perfil. Use o benchmark do projeto, por exemplo `cargo bench` quando configurado.
3. Altere um fator por vez. Para uma estrutura auxiliar, defina como reconstruir o valor lógico a partir da representação. Para uma heurística, valide seu resultado antes de usá-lo e especifique o caminho de recuperação.
4. Confira as duas versões com os mesmos oráculos e contratos. Inclua entradas fora das usadas para ajustar desempenho. Repita as provas sobre o caminho otimizado e registre a distribuição das medições.

## O que uma revisão precisa conseguir reproduzir

| Registrar | Pergunta respondida |
|---|---|
| Revisão ou diff, pacote, símbolo, alvo, features, perfil, lockfile e versões | Qual código foi examinado? |
| Regra, domínio, hipóteses e componentes confiados | O que pode ser concluído? |
| Comandos, status, testes, harnesses, coberturas e metas verificadas | A verificação pretendida realmente rodou? |
| Mutação isolada, obrigação que falhou, contraexemplo e regressão | A propriedade detecta o defeito escolhido? |
| Omissões, limites, timeouts e mudanças na especificação | O que ainda requer revisão? |

Em CI, sinalize verificações obrigatórias ausentes ou inconclusivas. Separe o resultado do original do controle negativo. Só aceite esse controle se a execução correta passou e a defeituosa falhou pela razão prevista. Reavalie a regra quando uma mudança reforçar precondições, introduzir suposições ou retirar casos do domínio.

Se houver código `unsafe`, FFI, concorrência ou persistência, liste separadamente as obrigações de validade, sincronização e atomicidade. Miri pode examinar as execuções de testes compatíveis. Loom pode explorar escalonamentos no modelo configurado. Nenhum desses resultados transfere automaticamente as garantias da função isolada ao sistema implantado ou ao binário final.
