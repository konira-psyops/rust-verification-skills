# Integrar as skills a outra ferramenta

[Voltar ao catálogo](../README.md)

A unidade de instalação é uma pasta de `skills/`. Uma ferramenta pode baixar só a skill escolhida. Os arquivos de `docs/` e `examples/` são opcionais.

## Descoberta e carregamento

1. Procure `skills/*/SKILL.md` na revisão escolhida do repositório. Leia o cabeçalho YAML de cada arquivo para montar o catálogo com `name` e `description`. O nome coincide com o diretório.
2. Ao selecionar uma skill, baixe a pasta inteira da mesma revisão. Preserve nomes, maiúsculas e caminhos relativos. Usar um único commit para todos os arquivos evita misturar versões.
3. Carregue o corpo de `SKILL.md` como instruções. Resolva os links de cada documento a partir da pasta desse documento. Leia as referências conforme a tarefa exigir.
4. Execute os comandos de projeto na crate ou no workspace do usuário. Para executar os exemplos de `assets/`, copie os arquivos indicados na skill para uma pasta temporária. Assim, o Cargo não grava artefatos na instalação.

Por exemplo, o download de [rust-kani](../skills/rust-kani/SKILL.md) preserva esta estrutura.

```text
rust-kani/
├── LICENSE
├── SKILL.md
├── assets/
│   ├── Cargo.toml
│   ├── estado/
│   │   ├── Cargo.toml
│   │   ├── fila.rs
│   │   ├── lib.rs
│   │   └── saldo.rs
│   └── intervalo.rs
├── references/
│   ├── contratos.md
│   ├── diagnostico.md
│   └── estado.md
└── scripts/
    └── conferir/
        ├── Cargo.lock
        ├── Cargo.toml
        ├── estado.json
        └── main.rs
```

## Conferir a distribuição

Na raiz do clone, `npx skills add . --list` deve listar exatamente `rust-contracts`, `rust-kani` e `rust-verus`. Para conferir uma instalação individual, abra um projeto descartável, instale uma delas e verifique se os links locais continuam funcionando sem acesso às outras duas.

| Exemplo da skill | Resultado esperado na versão correta | Controle em uma cópia |
|---|---|---|
| [rust-contracts · arquivos independentes](../skills/rust-contracts/SKILL.md) | Dois testes por arquivo em `intervalo.rs`, `lotes.rs` e `indice.rs` | Publicar um saldo parcial ou mover incorretamente a fronteira de busca quebra o teste diferencial |
| [rust-contracts · limites](../skills/rust-contracts/references/limites.md) | Dois testes de memória sob Miri e um modelo de concorrência sob Loom | O Miri detecta sobreposição indevida. O Loom encontra duas concessões |
| [rust-kani · intervalo](../skills/rust-kani/SKILL.md) | Dois harnesses e sete coberturas. A feature opcional `contratos` acrescenta um terceiro harness | Recusar a igualdade viola a pós-condição |
| [rust-kani · estado](../skills/rust-kani/references/estado.md) | Quatro harnesses, 16 asserções nomeadas e seis coberturas em modo direto. Seis harnesses e oito coberturas com contratos e stubbing | Excluir fila cheia reduz a cobertura. Remover as asserções do débito preserva a cobertura e reprova a conferência do plano |
| [rust-verus](../skills/rust-verus/references/estrategias.md) | Os nove arquivos independentes passam com `verus --no-cheating` | Deixar de avançar a busca binária viola a medida de terminação |
| [rust-verus · mesmo corpo](../skills/rust-verus/references/mesmo-corpo.md) | Em `pagina.rs`, três testes Rust e uma função verificada com Verus. Opcionalmente, um harness e quatro coberturas com Kani | Recusar 37 escritas passa pela grade e viola a pós-condição |

Os exemplos foram executados em Linux x86-64 com Rust 1.100.1, Kani 0.68.0, CBMC 6.11.0 e Verus 0.2026.12.21.5012ae9. As versões registram o ambiente de teste. O projeto de destino pode ter outra configuração.

Para validar os relatórios da CI, o [utilitário opcional da rust-kani](../skills/rust-kani/references/diagnostico.md#conferir-o-relatório-em-ci) compara os harnesses, as asserções nomeadas e as coberturas com uma lista revisada. Ele usa o formato JSON 1.0 exportado pelo Kani 0.68.0.

O exemplo opcional de memória e concorrência foi executado com Miri 0.1.0 (9c5648833e) e Loom 0.7.3. A crate `limites` requer as dependências de desenvolvimento do Cargo. Os arquivos Rust independentes dispensam essas dependências.

Na etapa experimental de contratos do Kani, o backend avisou que inseriu valores não determinísticos em rotinas internas. Os harnesses diretos das duas crates também passaram com essa etapa desativada. Veja o [guia de diagnóstico](../skills/rust-kani/references/diagnostico.md) para investigar avisos e falhas.
