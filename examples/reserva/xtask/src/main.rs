#![forbid(unsafe_code)]

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
type Resultado<T> = Result<T, Box<dyn std::error::Error>>;

fn cargo(dir: &Path, args: &[&str], ok: bool, esperados: &[&str]) -> Resultado<()> {
    let out = Command::new("cargo")
        .args(args)
        .current_dir(dir)
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TERM_COLOR", "never")
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .output()?;
    let log = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if out.status.success() != ok
        || esperados.iter().any(|p| !log.contains(p))
        || (args[0] == "kani" && log.contains("unsupported constructs"))
    {
        return Err(format!("Resultado inesperado de cargo {}\n{log}", args.join(" ")).into());
    }
    for line in log.lines().filter(|s| {
        s.starts_with("Grade Rust")
            || s.starts_with("Primeira diferença")
            || s.starts_with("Checking harness")
            || s.contains("cover properties satisfied")
            || s.starts_with("VERIFICATION:")
            || s.starts_with("Complete -")
            || s.starts_with("  left:")
            || s.starts_with(" right:")
            || s.starts_with("test result:") && !s.contains(" 0 passed; 0 failed")
    }) {
        println!("{line}");
    }
    Ok(())
}

fn provar(dir: &Path) -> Resultado<()> {
    cargo(
        dir,
        &["kani", "-Z", "function-contracts"],
        true,
        &[
            "Checking harness provas::contrato...",
            "Checking harness provas::composicao...",
            "Checking harness provas::pos_condicao...",
            "4 of 4 cover properties satisfied",
            "2 of 2 cover properties satisfied",
            "3 successfully verified harnesses, 0 failures, 3 total.",
        ],
    )
}

fn grade(dir: &Path, erros: usize) -> Resultado<()> {
    cargo(
        dir,
        &[
            "run",
            "--quiet",
            "--locked",
            "--release",
            "--example",
            "comparar",
        ],
        erros == 0,
        &[&format!(
            "Grade Rust | 46656 entradas | {erros} divergências"
        )],
    )
}

struct Copia(PathBuf);
impl Drop for Copia {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn controle(raiz: &Path, nome: &str, regra: &str, erros: usize) -> Resultado<()> {
    println!("\nControle negativo | {nome}\n+ {regra}");
    let pasta = env::temp_dir().join(format!("reserva-{}-{nome}", std::process::id()));
    fs::create_dir(&pasta)?;
    let copia = Copia(pasta);
    let d = &copia.0;
    for sub in ["src", "tests", "examples"] {
        fs::create_dir(d.join(sub))?;
    }
    for f in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "src/provas.rs",
        "tests/originais.rs",
        "tests/regressoes.rs",
        "examples/comparar.rs",
    ] {
        fs::copy(raiz.join(f), d.join(f))?;
    }
    let src = fs::read_to_string(raiz.join("src/lib.rs"))?;
    let ponto = "let novo = usado.checked_add(pedido)?;";
    if src.matches(ponto).count() != 1 {
        return Err("Ponto de alteração ausente ou duplicado".into());
    }
    fs::write(
        d.join("src/lib.rs"),
        src.replace(ponto, &format!("{regra}\n    {ponto}")),
    )?;
    let passa = nome != "igualdade";
    cargo(
        d,
        &["test", "--locked", "--test", "originais"],
        passa,
        &[if passa {
            "2 passed; 0 failed"
        } else {
            "0 passed; 2 failed"
        }],
    )?;
    grade(d, erros)?;
    cargo(
        d,
        &[
            "kani",
            "-Z",
            "function-contracts",
            "--harness",
            "pos_condicao",
        ],
        false,
        &[
            "VERIFICATION:- FAILED",
            "Failed Checks: |r|",
            "then_some(soma)",
            "Verification failed for - provas::pos_condicao",
        ],
    )?;
    if passa {
        cargo(
            d,
            &["test", "--locked", "--test", "regressoes"],
            false,
            &[
                "1 passed; 1 failed",
                if nome == "sentinela" {
                    "right: Some(65535)"
                } else {
                    "right: Some(2147483648)"
                },
            ],
        )?;
    } else {
        cargo(
            d,
            &[
                "kani",
                "-Z",
                "function-contracts",
                "--harness",
                "composicao",
            ],
            false,
            &[
                "VERIFICATION:- FAILED",
                "Failed Checks: |r|",
                "then_some(soma)",
                "Verification failed for - provas::composicao",
            ],
        )?;
    }
    println!("Defeito confirmado pela pós-condição. Falha esperada.");
    Ok(())
}

mod verus;
fn main() -> Resultado<()> {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let modo = env::args()
        .nth(1)
        .ok_or("Informe demo, verificar, provar ou sentinela")?;
    if modo == "verus" {
        return verus::executar(raiz);
    }
    if !matches!(modo.as_str(), "demo" | "verificar" | "provar" | "sentinela") {
        return Err("Modo inválido".into());
    }
    cargo(
        raiz,
        &["kani", "--version"],
        true,
        &["Kani Rust Verifier 0.68.0"],
    )?;
    if modo == "verificar" {
        for args in [
            vec!["fmt", "--all", "--", "--check"],
            vec![
                "clippy",
                "--locked",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
            vec![
                "fmt",
                "--manifest-path",
                "xtask/Cargo.toml",
                "--",
                "--check",
            ],
            vec![
                "clippy",
                "--locked",
                "--manifest-path",
                "xtask/Cargo.toml",
                "--",
                "-D",
                "warnings",
            ],
            vec!["test", "--locked"],
            vec!["test", "--locked", "--release"],
        ] {
            cargo(raiz, &args, true, &[])?;
        }
    }
    if modo != "sentinela" {
        println!("Versão original | Rust e Kani");
        if modo != "provar" {
            grade(raiz, 0)?;
        }
        provar(raiz)?;
    }
    if modo == "verificar" {
        controle(
            raiz,
            "estreitamento",
            "let pedido = i32::try_from(pedido).ok()? as u32;",
            70,
        )?;
        controle(
            raiz,
            "igualdade",
            "if usado.checked_add(pedido) == Some(limite) { return None; }",
            543,
        )?;
    }
    if modo != "provar" {
        controle(
            raiz,
            "sentinela",
            "if pedido == u32::from(u16::MAX) { return None; }",
            0,
        )?;
    }
    Ok(())
}
