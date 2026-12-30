#![forbid(unsafe_code)]

#[cfg_attr(all(kani, feature = "contratos"), kani::ensures(|r| {
    let soma = u64::from(inicio) + u64::from(tamanho);
    r.map(u64::from) == (soma <= u64::from(total)).then_some(soma)
}))]
pub fn fim(inicio: u32, tamanho: u32, total: u32) -> Option<u32> {
    let limite = inicio.checked_add(tamanho)?;
    (limite <= total).then_some(limite)
}

#[cfg(kani)]
mod provas {
    use super::fim;

    #[cfg(feature = "contratos")]
    #[kani::proof_for_contract(fim)]
    fn pos_condicao() {
        let _ = fim(kani::any(), kani::any(), kani::any());
    }

    #[kani::proof]
    fn caminhos() {
        let (i, n, t): (u32, u32, u32) = kani::any();
        let r = fim(i, n, t);
        let sobra = t.checked_sub(i).and_then(|livre| livre.checked_sub(n));
        assert_eq!(r, sobra.map(|s| t - s));
        kani::cover!(i == t && n == 0 && r == Some(t), "vazio no fim");
        kani::cover!(n > 0 && r == Some(t), "igualdade");
        kani::cover!(i < t && r.is_some_and(|f| f < t), "fim interior");
        kani::cover!(
            i <= t && i.checked_add(n).is_some() && r.is_none(),
            "excesso"
        );
        kani::cover!(i > t && n == 0 && r.is_none(), "inicio invalido");
        kani::cover!(i.checked_add(n).is_none() && r.is_none(), "overflow");
    }

    #[kani::proof]
    fn concatenacao() {
        let (i, a, b, t): (u32, u32, u32, u32) = kani::any();
        let partes = fim(i, a, t).and_then(|meio| fim(meio, b, t));
        let junto = a.checked_add(b).and_then(|n| fim(i, n, t));
        assert_eq!(partes, junto);
        kani::cover!(fim(i, a, t).is_some() && partes.is_none(), "segunda falha");
    }
}

#[test]
fn igualdade_e_overflow() {
    assert_eq!(fim(7, 3, 10), Some(10));
    assert_eq!(fim(u32::MAX, 1, u32::MAX), None);
}
