use reserva::reservar;

#[test]
fn fronteiras() {
    assert_eq!(reservar(0, 0, 0), Some(0));
    assert_eq!(reservar(7, 3, 10), Some(10));
    assert_eq!(reservar(8, 3, 10), None);
    assert_eq!(reservar(12, 0, 10), None);
    assert_eq!(reservar(u32::MAX, 0, u32::MAX), Some(u32::MAX));
    assert_eq!(reservar(u32::MAX, 1, u32::MAX), None);
    assert_eq!(reservar(1, u32::MAX, u32::MAX), None);
}

#[test]
fn oraculo_em_dominio_pequeno() {
    for u in 0..=31 {
        for p in 0..=31 {
            for l in 0..=31 {
                let soma = u64::from(u) + u64::from(p);
                assert_eq!(
                    reservar(u, p, l).map(u64::from),
                    (soma <= u64::from(l)).then_some(soma)
                );
            }
        }
    }
}
