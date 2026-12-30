use super::reservar;

/// COTA-01. Aceitação nos dois sentidos e valor exato.
#[kani::proof]
fn contrato() {
    let (u, p, l): (u32, u32, u32) = kani::any();
    let soma = u64::from(u) + u64::from(p);
    let r = reservar(u, p, l);
    assert!(r.is_some() == (soma <= u64::from(l)));
    if let Some(n) = r {
        assert!(u64::from(n) == soma);
    }
    kani::cover!(r.is_some() && soma == u64::from(l), "igualdade aceita");
    kani::cover!(
        r.is_none() && soma <= u64::from(u32::MAX) && u <= l,
        "cota excedida"
    );
    kani::cover!(
        r.is_none() && soma > u64::from(u32::MAX),
        "overflow recusado"
    );
    kani::cover!(u > l && p == 0 && r.is_none(), "estado inicial invalido");
}

/// COTA-02. Duas operações puras equivalem à operação agregada.
#[kani::proof]
fn composicao() {
    let (u, a, b, l): (u32, u32, u32, u32) = kani::any();
    let em_duas = reservar(u, a, l).and_then(|v| reservar(v, b, l));
    let em_uma = a.checked_add(b).and_then(|total| reservar(u, total, l));
    assert!(em_duas == em_uma);
    kani::cover!(em_duas.is_some() && a > 0 && b > 0, "duas aceitas");
    kani::cover!(
        reservar(u, a, l).is_some() && em_duas.is_none(),
        "segunda recusada"
    );
}

/// Exercita a pós-condição anexada à função pública.
#[kani::proof_for_contract(reservar)]
fn pos_condicao() {
    let _ = reservar(kani::any(), kani::any(), kani::any());
}
