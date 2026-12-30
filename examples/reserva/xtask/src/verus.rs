use super::{Command, Path, Resultado, env};

pub fn executar(raiz: &Path) -> Resultado<()> {
    let bin = env::var_os("VERUS").unwrap_or_else(|| "verus".into());
    let versao = Command::new(&bin)
        .arg("--version")
        .status()
        .map_err(|e| format!("Verus indisponível. Confira o README e a variável VERUS. {e}"))?;
    if !versao.success() {
        return Err("Não foi possível confirmar a versão do Verus".into());
    }
    for (nome, negativo) in [
        ("contratos", false),
        ("limites", false),
        ("falha_esperada", true),
    ] {
        println!("\nVerus | {nome}");
        let out = Command::new(&bin)
            .current_dir(raiz)
            .arg("--no-cheating")
            .arg(format!("verus/{nome}.rs"))
            .output()?;
        let texto = format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        println!("{texto}");
        if negativo {
            if out.status.success() || !texto.to_lowercase().contains("postcondition not satisfied")
            {
                return Err("O controle precisa falhar especificamente na pós-condição".into());
            }
            println!("Controle negativo confirmado.");
        } else if !out.status.success()
            || !texto.contains("verified, 0 errors")
            || texto.contains("results:: 0 verified")
        {
            return Err("O verificador não confirmou o exemplo positivo".into());
        }
    }
    Ok(())
}
