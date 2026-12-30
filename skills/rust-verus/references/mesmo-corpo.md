# Verificar uma função Rust sem duplicar a implementação

O [exemplo de admissão de páginas](../assets/pagina.rs) adapta uma decisão de um carregador de dados. A função `admitir` recebe dois booleanos e dois `usize`. Uma falha anterior ou mais blobs que escritas invalidam a página. Se a página for mista e tiver escritas, precisa conter pelo menos um blob e uma escrita de outro tipo. A página vazia é válida sem falha anterior.

## Onde fica a prova

O atributo `#[cfg_attr(verus_keep_ghost, vstd::prelude::verus_spec(...))]` anexa o contrato à função que o Rust compila. O Verus precisa justificar a subtração sem estouro e provar a equivalência entre a decisão e a regra. O código de referência usa `checked_sub` para contar as escritas de outro tipo. Ele só entra nos testes Rust e na prova opcional com Kani.

Copie apenas `pagina.rs` para uma pasta de trabalho e execute ali.

```console
rustc --edition=2021 --test -O pagina.rs -o testes
./testes
verus --no-cheating pagina.rs
```

Confira três testes e a saída `1 verified, 0 errors`. Exija a verificação de `admitir` mesmo se o processo sair com sucesso. Uma compilação em que o atributo desaparece pode deixar a função sem obrigação. Não injete `verus_keep_ghost` na compilação comum.

Se tiver Kani, rode também `kani pagina.rs`. Verifique o harness `decisao_exata`, a asserção `admissao exata` e quatro coberturas satisfeitas. O modo independente pode avisar sobre os nomes de configuração `test` e `verus_keep_ghost`. Em uma crate, declare os nomes no `check-cfg` do projeto. Confira alvo e largura de `usize` ao comparar resultados.

## Desafiar a prova nos dois sentidos

Em duas cópias independentes, substitua **somente** a condição da primeira guarda de `admitir`. Preserve a pós-condição, a referência e todos os testes. Recompile os testes em cada cópia e execute os verificadores mesmo quando a regressão falhar.

| Nova condição da guarda | Contraexemplo em ordem de chamada | Resultado nos testes |
|---|---|---|
| `falhou \|\| (mista && blobs > escritas)` | `false, 1, 2, false` aceita blobs em excesso | Falham a grade e `excesso_sem_mistura` |
| `falhou \|\| blobs > escritas \|\| escritas == 37` | `true, 37, 1, false` recusa uma página válida | A grade passa e `pagina_valida_fora_da_grade` falha |

Nas duas cópias, procure `postcondition not satisfied` na função alterada. No Kani, procure `Failed Checks: admissao exata`. Um erro de compilação, uma falha de instalação ou um limite de tempo deixa o controle inconclusivo. Repita a verificação na fonte íntegra ao final.

A grade percorre oito valores em cada contador e os quatro pares de booleanos. Nenhuma das 256 combinações usa 37. Uma prova que fixa o modo misto também perderia o primeiro defeito. São duas lacunas distintas.

## Aplicar ao projeto

Localize a chamada real e verifique se as configurações de compilação preservam o corpo, os tipos e as dependências relevantes. Confira se as entradas calculadas descrevem as escritas de fato preparadas. Por exemplo, passar um blob fictício para uma página de dois documentos pode satisfazer a decisão local. Detecte esse defeito no teste do chamador. Persistência, concorrência e correspondência com o binário distribuído permanecem fora desta prova.
