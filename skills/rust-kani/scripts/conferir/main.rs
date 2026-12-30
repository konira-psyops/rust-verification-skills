//! Confere uma execução completa contra uma lista independente de obrigações.
//! Alvo: JSON 1.0 do Kani 0.68.0. Não executa o projeto nem o verificador.
#![forbid(unsafe_code)]
use serde::Deserialize;
use std::{collections::BTreeSet, env, fs, process::ExitCode};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Esperado {
    harness: String,
    coberturas: Vec<String>,
    #[serde(default)]
    assercoes: Vec<String>,
}

#[derive(Deserialize)]
struct Relatorio {
    metadata: Metadados,
    verification_results: Resultados,
}

#[derive(Deserialize)]
struct Metadados {
    version: String,
    kani_version: String,
}

#[derive(Deserialize)]
struct Resultados {
    summary: Resumo,
    results: Vec<Harness>,
}

#[derive(Deserialize)]
struct Resumo {
    total_harnesses: usize,
    executed: usize,
    successful: usize,
    failed: usize,
    status: String,
}

#[derive(Deserialize)]
struct Harness {
    harness_id: String,
    status: String,
    checks: Vec<Propriedade>,
}

#[derive(Deserialize)]
struct Propriedade {
    category: String,
    description: String,
    status: String,
}

fn conferir(plano: &[Esperado], rel: &Relatorio) -> Result<(), String> {
    if rel.metadata.version != "1.0" || rel.metadata.kani_version != "0.68.0" {
        return Err("Versão não validada. Confira o esquema e os estados antes de adaptar.".into());
    }
    let n = plano.len();
    let resultados = &rel.verification_results;
    let s = &resultados.summary;
    if n == 0
        || s.status != "completed"
        || s.failed != 0
        || [
            s.total_harnesses,
            s.executed,
            s.successful,
            resultados.results.len(),
        ] != [n; 4]
    {
        return Err(format!(
            "Suíte incompleta ou com falhas. Esperados {n}, executados {}, aprovados {}.",
            s.executed, s.successful
        ));
    }
    let mut nomes = BTreeSet::new();
    for h in &resultados.results {
        let id = h.harness_id.as_str();
        if id.trim().is_empty() || !nomes.insert(id) || h.status != "Success" || h.checks.is_empty()
        {
            return Err(format!(
                "Harness vazio, duplicado, sem propriedades ou reprovado: {id}"
            ));
        }
        let esperado = plano
            .iter()
            .find(|e| e.harness == id)
            .ok_or_else(|| format!("Harness fora do plano: {id}"))?;
        let mut faltam = BTreeSet::new();
        for c in &esperado.coberturas {
            if c.trim().is_empty() || !faltam.insert(c.as_str()) {
                return Err(format!("{id}: cobertura vazia ou repetida no plano: {c}"));
            }
        }
        // O Kani também classifica verificações automáticas como "assertion".
        // Apenas os nomes revisados identificam as obrigações funcionais do plano.
        let mut assercoes = BTreeSet::new();
        for nome in &esperado.assercoes {
            if nome.trim().is_empty() || !assercoes.insert(nome) {
                return Err(format!("{id}: asserção vazia ou repetida no plano: {nome}"));
            }
            let ocorrencias = h
                .checks
                .iter()
                .filter(|p| p.category == "assertion" && p.description == *nome)
                .count();
            if ocorrencias != 1 {
                return Err(format!(
                    "{id}: esperava uma asserção '{nome}', encontrei {ocorrencias}"
                ));
            }
        }
        let mut verificou = false;
        for p in &h.checks {
            let nome = &p.description;
            if p.category == "cover" {
                if p.status != "Satisfied" || !faltam.remove(nome.as_str()) {
                    return Err(format!(
                        "{id}: cobertura sem testemunha, repetida ou inesperada: {nome} ({})",
                        p.status
                    ));
                }
            } else if p.status != "Success" {
                return Err(format!("{id}: propriedade pendente: {nome} ({})", p.status));
            } else {
                verificou = true;
            }
        }
        if !verificou || !faltam.is_empty() {
            return Err(format!(
                "{id}: propriedades insuficientes. Coberturas ausentes: {faltam:?}"
            ));
        }
    }
    Ok(())
}

fn executar() -> Result<(), Box<dyn std::error::Error>> {
    let argumentos: Vec<_> = env::args_os().skip(1).collect();
    let [plano, relatorio] = argumentos.as_slice() else {
        return Err("Uso: conferir-kani plano.json relatorio.json".into());
    };
    let plano: Vec<Esperado> = serde_json::from_slice(&fs::read(plano)?)?;
    let rel: Relatorio = serde_json::from_slice(&fs::read(relatorio)?)?;
    conferir(&plano, &rel)?;
    println!(
        "{} harnesses, {} asserções nomeadas e todas as coberturas do plano confirmados.",
        plano.len(),
        plano.iter().map(|e| e.assercoes.len()).sum::<usize>()
    );
    Ok(())
}

fn main() -> ExitCode {
    match executar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    // Um sucesso global sem testemunha é um resultado possível do Kani.
    fn caso() -> (Vec<Esperado>, Relatorio) {
        let plano = vec![Esperado {
            harness: "passo".into(),
            coberturas: vec!["cheia".into()],
            assercoes: vec!["invariante".into()],
        }];
        let rel = serde_json::from_value(json!({
            "metadata": {"version": "1.0", "kani_version": "0.68.0"},
            "verification_results": {
                "summary": {"total_harnesses":1,"executed":1,"successful":1,"failed":0,"status":"completed"},
                "results": [{"harness_id":"passo","status":"Success","checks":[
                    {"category":"assertion","description":"invariante","status":"Success"},
                    {"category":"cover","description":"cheia","status":"Satisfied"}
                ]}]
            }
        })).unwrap();
        (plano, rel)
    }

    #[test]
    fn overflow_e_cobertura_nao_substituem_a_regra_de_negocio() {
        let (plano, mut rel) = caso();
        let checks = &mut rel.verification_results.results[0].checks;
        checks[0].description = "attempt to subtract with overflow".into();
        assert!(conferir(&plano, &rel).unwrap_err().contains("invariante"));
        let antigo: Vec<Esperado> =
            serde_json::from_str(r#"[{"harness":"passo","coberturas":["cheia"]}]"#).unwrap();
        conferir(&antigo, &rel).unwrap();
    }

    #[test]
    fn exige_uma_unica_assercao_com_nome_e_categoria_corretos() {
        let (mut plano, mut rel) = caso();
        plano[0].assercoes.push("invariante".into());
        assert!(conferir(&plano, &rel).is_err());
        plano[0].assercoes.pop();
        rel.verification_results.results[0].checks[0].category = "precondition".into();
        assert!(conferir(&plano, &rel).is_err());
        rel.verification_results.results[0].checks[0].category = "assertion".into();
        rel.verification_results.results[0]
            .checks
            .push(Propriedade {
                category: "assertion".into(),
                description: "invariante".into(),
                status: "Success".into(),
            });
        assert!(conferir(&plano, &rel).is_err());
    }

    #[test]
    fn compara_nomes_e_estados() {
        let (plano, mut rel) = caso();
        conferir(&plano, &rel).unwrap();
        rel.verification_results.results[0].checks[1].status = "Unsatisfiable".into();
        assert!(conferir(&plano, &rel).is_err());
        rel.verification_results.results[0].checks[1].status = "Satisfied".into();
        rel.verification_results.results[0].checks[1].description = "vazia".into();
        assert!(conferir(&plano, &rel).is_err());
        rel.verification_results.results[0].checks.pop();
        assert!(conferir(&plano, &rel).is_err());
    }

    #[test]
    fn rejeita_propriedade_inconclusiva_e_relatorio_parcial() {
        let (plano, mut rel) = caso();
        rel.verification_results.results[0].checks[0].status = "Undetermined".into();
        assert!(conferir(&plano, &rel).is_err());
        let (_, mut rel) = caso();
        rel.verification_results.summary.executed = 0;
        assert!(conferir(&plano, &rel).is_err());
    }
}
