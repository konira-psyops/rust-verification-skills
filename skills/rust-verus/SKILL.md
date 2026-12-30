---
name: rust-verus
description: Escreva e depure provas dedutivas em Rust com Verus e vstd. Use para verus!, contratos requires e ensures, laços, indução, decreases, triggers, Seq, Map, multiconjuntos, estado mutável e aritmética de máquina.
license: MIT
---

# Provar propriedades com Verus

Identifique a implementação que será verificada e a afirmação a provar. Registre se o código dentro de `verus!` é o caminho executável da aplicação ou uma implementação separada. Neste último caso a conclusão cobre apenas o modelo. Para relacionar os dois, verifique o mesmo corpo quando possível ou explicite a obrigação de equivalência que resta. Testes diferenciais ajudam a encontrar divergências.

## Partir da obrigação que está aberta

| Meta | Exemplo completo | O que transportar para o projeto |
|---|---|---|
| Verificar a função Rust que a aplicação já chama | [pagina.rs](assets/pagina.rs) e [roteiro de validação](references/mesmo-corpo.md) | Anexar a pós-condição ao mesmo corpo e desafiar a prova com uma aceitação e uma recusa indevidas |
| Estabelecer a precondição de um auxiliar | [intervalo.rs](assets/intervalo.rs) | Guarda executável, relação em `int` e pós-condição para ambas as variantes |
| Encontrar a primeira ocorrência ou provar ausência | [busca.rs](assets/busca.rs) | Invariante sobre o prefixo e tratamento do retorno antecipado |
| Refinar uma busca linear para binária | [particao.rs](assets/particao.rs) | Duas regiões quantificadas, ponto médio seguro e uso modular da fronteira |
| Contar valores estritamente maiores sem percorrer o vetor inteiro | [contagem.rs](assets/contagem.rs) | Lema indutivo que liga uma busca logarítmica à especificação por filtro |
| Filtrar sem reordenar nem perder duplicatas | [filtro.rs](assets/filtro.rs) | Igualdade do resultado com o filtro do prefixo já consumido |
| Relacionar recursão e laço com overflow | [inducao.rs](assets/inducao.rs) | Lema de concatenação por indução e uso da monotonicidade na saída antecipada |
| Verificar escrita em `&mut Vec` | [troca.rs](assets/troca.rs) | Estado inicial e final, preservação das outras posições e das multiplicidades |
| Juntar mapas, rotacionar sequências, dividir em blocos ou provar uma máscara | [algebra.rs](assets/algebra.rs) | Separação entre provas de coleção, inteiros e vetores de bits |

Para localizar uma lei e suas hipóteses, consulte o [catálogo do vstd](references/lemas.md). Para construir uma indução, escolher gatilhos ou estudar uma falha reproduzida, abra [estratégias de prova](references/estrategias.md). Para uma mensagem de erro isolada, use o [diagnóstico por obrigação](references/provas.md).

## Escolher a entrada

- **Fonte independente**. Confira `verus --version` e `verus --help`. A partir do diretório da fonte, execute `verus --no-cheating arquivo.rs`. Use o binário e as bibliotecas da mesma [distribuição](https://github.com/verus-lang/verus/blob/main/INSTALL.md).
- **Crate integrada**. Verifique a dependência `vstd`, a seção `[package.metadata.verus]` com `verify = true`, a toolchain e a configuração da CI. Confirme que `cargo verus --help` lista `verify`. Um executável que só mostra uma mensagem de placeholder não serve. Confira o `cargo-verus` incluído na distribuição. Da raiz do workspace, use `cargo verus verify -p NOME` para o pacote e `cargo verus verify` para o conjunto habilitado. Confira os alvos efetivamente verificados e os testes Cargo em separado. Consulte o [guia do Cargo](https://verus-lang.github.io/verus/guide/cargo_verus.html) antes de integrar uma crate nova.
- **Ferramenta ausente**. Escreva as obrigações que puder revisar e registre o comando pendente. Compilar o Rust com os termos de prova apagados deixa a verificação em aberto.

## Do contrato à prova

1. Use uma `spec fn` para definir a relação matemática. Separe os valores de máquina de `int` e `nat`. Para uma soma exata converta **cada operando** antes de somar. Especifique explicitamente a política de erro, saturação ou retorno modular quando aplicável.
2. Mantenha em `requires` apenas obrigações reais do chamador. Em `ensures`, cubra cada variante, o valor exato e os efeitos observáveis. Um corpo que sempre retorna `None` deve violar o contrato se houver entradas válidas.
3. No código executável, justifique cada acesso, operação e chamada. Um auxiliar pode exigir que a soma caiba em `u32` se o chamador provar essa condição. O chamador usa os fatos publicados pelo auxiliar. Reforce uma pós-condição insuficiente e prove-a na origem.
4. Em laços, descreva os limites e a parte já processada. Mostre inicialização, preservação, progresso com `decreases`, saída pela guarda falsa e cada retorno antecipado. Para mutação, guarde a relação com o estado inicial e as regiões que continuam intactas.
5. Para uma meta aberta, isole a primeira afirmação que falta com `assert(...);`. Prove fatos reutilizáveis em `proof fn`, chame-os em `proof { ... }` e confira novamente. Veja [diagnóstico, lemas e sequências](references/provas.md) para tratar erros específicos.

Por exemplo, ao buscar o **primeiro** byte diferente de zero, só provar que o byte encontrado é diferente de zero permitiria devolver o último. Este invariante exclui todos os candidatos anteriores.

```rust
while i < v.len()
    invariant
        i <= v.len(),
        forall |j: int| 0 <= j < i ==> v@[j] == 0,
    decreases v.len() - i,
{
    if v[i] != 0 {
        return Some(i);
    }
    assert(v@[i as int] == 0);
    i = i + 1;
}
```

## Rodar os exemplos

Cada fonte da tabela é um programa independente. Copie apenas a fonte de interesse para um diretório temporário e execute `verus --no-cheating nome.rs` ali. Para começar pelos dois casos básicos, use os comandos abaixo.

```console
verus --no-cheating intervalo.rs
verus --no-cheating busca.rs
```

O primeiro demonstra uma precondição de adição a partir do espaço livre. O segundo verifica a posição mínima e a ausência de resultado sem fixar um tamanho de teste. Em uma cópia do primeiro, troque apenas `if n <= t - i` por `if n < t - i`. Espere uma falha de pós-condição de `fim`. A entrada `(7, 3, 10)` explica a diferença. Um erro de sintaxe ou um timeout deixa o controle inconclusivo.

## Fechar o trabalho

Repita a verificação completa, sem filtros de desenvolvimento. Confira código de saída, resumo com obrigações verificadas, ausência de erros e inclusão das funções pretendidas. Revise itens externos, dependências confiadas, precondições possivelmente impossíveis, axiomas e exceções de confiança. `--no-cheating` ajuda nessa revisão. Não introduza `assume`, `admit`, `external_body` ou uma nova restrição da API para ocultar a meta.

Relate versões, comandos, arquivos ou crates, propriedade, hipóteses, terminação demonstrada e metas restantes. Distingua um limite de recursos de um caso concreto que contradiz o contrato. Explicite a [base de confiança](https://verus-lang.github.io/verus/guide/tcb.html), inclusive as etapas de compilação fora da prova.
