//! Esses casos foram acrescentados após os controles negativos.
use reserva::reservar;

#[test]
fn aceita_pedido_maior_que_i32() {
    let n = 1_u32 << 31;
    assert_eq!(reservar(0, n, n), Some(n));
}

#[test]
fn maximo_de_u16_e_um_pedido_valido() {
    let n = u32::from(u16::MAX);
    assert_eq!(reservar(0, n, n), Some(n));
}
