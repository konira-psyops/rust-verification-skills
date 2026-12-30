# Skills para verificar código Rust

Três skills em português para agentes de programação. Elas orientam o agente a transformar requisitos em testes, procurar contraexemplos com Kani e provar propriedades com Verus **no seu projeto Rust**.

## Qual skill usar?

| Quero… | Skill | Ferramentas para executar |
|---|---|---|
| Especificar uma API e testar efeitos, rollback, otimizações, memória ou concorrência | [rust-contracts](skills/rust-contracts/SKILL.md) | Rust e Cargo. Miri ou Loom nos exemplos especializados |
| Verificar entradas simbólicas, transições de estado e contratos mutáveis e reproduzir contraexemplos | [rust-kani](skills/rust-kani/SKILL.md) | [Kani](https://model-checking.github.io/kani/install-guide.html) e Cargo |
| Provar laços e algoritmos por indução, preservar duplicatas ou justificar operações de máquina | [rust-verus](skills/rust-verus/SKILL.md) | [Verus](https://github.com/verus-lang/verus/blob/main/INSTALL.md) com vstd |

Se a regra ainda está em discussão, comece por **rust-contracts**. Cada skill funciona de forma independente.

## Instalação

**Pela CLI [skills](https://github.com/vercel-labs/skills)**, abra o projeto que vai receber as skills e escolha uma das opções abaixo.

```sh
# Listar as skills disponíveis
npx skills add konira-psyops/rust-verification-skills --list

# Instalar uma skill
npx skills add konira-psyops/rust-verification-skills --skill rust-contracts

# Instalar as três
npx skills add konira-psyops/rust-verification-skills --skill rust-contracts rust-kani rust-verus
```

**Para instalar manualmente**, copie a pasta inteira de [uma das skills](skills/) para o diretório de skills do agente. Preserve os subdiretórios `references/`, `assets/` e, quando presente, `scripts/`. Instale à parte as ferramentas que pretende executar.

## Primeiro pedido ao agente

> Use a skill rust-contracts para revisar a função que valida intervalos de um buffer. Um intervalo vazio no fim é válido. Escreva testes para esse caso, para um início além do fim e para uma soma que ultrapassa o máximo do tipo.

O agente pode trabalhar diretamente na sua crate. Para experimentar antes, use o [exemplo de intervalos](skills/rust-contracts/assets/intervalo.rs) incluído na skill.

## Exemplos para adaptar

- **Rust** — [lotes que falham sem gravar parcialmente](skills/rust-contracts/references/estado.md) e [uma condição de corrida que o saldo final esconde](skills/rust-contracts/references/limites.md).
- **Kani** — [fila circular com invariante de representação](skills/rust-kani/references/estado.md) e [prova modular de um débito com estado mutável](skills/rust-kani/references/contratos.md).
- **Verus** — [busca binária com duplicatas, filtros e indução](skills/rust-verus/references/estrategias.md) e [catálogo de lemas do vstd](skills/rust-verus/references/lemas.md).

Para auditar uma prova que continua passando após uma alteração suspeita, experimente [retirar as asserções do débito](skills/rust-kani/references/diagnostico.md#quando-a-cobertura-passa-e-a-regra-desaparece). Para verificar uma função existente, veja [como executar Rust, Verus e Kani sobre o mesmo corpo](skills/rust-verus/references/mesmo-corpo.md) e [como testar os valores fornecidos pelo chamador](skills/rust-contracts/references/composicao.md#a-decisão-está-correta-e-o-chamador-passa-os-valores-errados).

## Outros caminhos

- [Integrar as skills a outra ferramenta](docs/integracao.md) — descoberta, download e validação de cada pasta.
- [Executar o exemplo de reserva de cota](examples/reserva/README.md) — um erro que escapou a 46.656 combinações de teste.
- [Ler o artigo](docs/artigo.md) ou a [proposta técnica](docs/proposta.md) — origem do experimento e limites das garantias.

A coleção segue o formato [Agent Skills](https://agentskills.io/specification) e se inspira nas [skills do Rattle e do AnTT](https://github.com/anthropics/rattle/tree/main/skills).

## Licença

[MIT](LICENSE). Cada skill inclui uma cópia da licença para distribuição independente.
