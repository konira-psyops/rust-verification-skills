#![no_std]
#![forbid(unsafe_code)]

//! Reserva pura. O contrato cobre todos os valores de entrada.

/// Aceita exatamente as somas que cabem na cota.
#[cfg_attr(kani, kani::ensures(|r| {
    let soma = u64::from(usado) + u64::from(pedido);
    r.map(u64::from) == (soma <= u64::from(limite)).then_some(soma)
}))]
pub fn reservar(usado: u32, pedido: u32, limite: u32) -> Option<u32> {
    let novo = usado.checked_add(pedido)?;
    if novo <= limite { Some(novo) } else { None }
}

#[cfg(kani)]
mod provas;
