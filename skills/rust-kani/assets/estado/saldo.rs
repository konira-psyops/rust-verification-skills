//! A API pública é total. Somente o auxiliar privado tem precondição.
#[cfg_attr(all(kani, feature = "contratos"), kani::requires(n <= *saldo))]
#[cfg_attr(all(kani, feature = "contratos"), kani::modifies(saldo))]
#[cfg_attr(all(kani, feature = "contratos"), kani::ensures(|_| u32::from(*saldo) + u32::from(n) == u32::from(old(*saldo))))]
fn debitar(saldo: &mut u16, n: u16) {
    *saldo -= n;
}

pub fn tentar(saldo: &mut u16, n: u16) -> bool {
    if n > *saldo {
        return false;
    }
    debitar(saldo, n);
    true
}

#[cfg(kani)]
mod provas {
    use super::*;

    fn conferir() {
        let antes: u16 = kani::any();
        let n: u16 = kani::any();
        let mut saldo = antes;
        let aceito = tentar(&mut saldo, n);
        let esperado = antes.checked_sub(n);
        kani::assert(aceito == esperado.is_some(), "decisao do debito");
        kani::assert(saldo == esperado.unwrap_or(antes), "saldo apos debito");
        kani::cover!(antes == n && n > 0 && aceito, "esgota saldo");
        kani::cover!(n > antes && !aceito, "recusa sem escrita");
    }

    #[kani::proof]
    fn direto() {
        conferir();
    }

    #[cfg(feature = "contratos")]
    #[kani::proof_for_contract(debitar)]
    fn auxiliar() {
        let mut saldo: u16 = kani::any();
        debitar(&mut saldo, kani::any());
    }

    #[cfg(feature = "contratos")]
    #[kani::proof]
    #[kani::stub_verified(debitar)]
    fn modular() {
        conferir();
    }
}

#[test]
fn debito_unitario_informa_sucesso_e_atualiza_saldo() {
    let mut saldo = 1;
    let aceito = tentar(&mut saldo, 1);
    assert_eq!((aceito, saldo), (true, 0));
}

#[test]
fn igualdade_e_recusa() {
    let mut saldo = 9;
    assert!(!tentar(&mut saldo, 10));
    assert_eq!(saldo, 9);
    assert!(tentar(&mut saldo, 9));
    assert_eq!(saldo, 0);
}
