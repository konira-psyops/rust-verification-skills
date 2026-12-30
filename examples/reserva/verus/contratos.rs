use vstd::prelude::*;

verus! {

proof fn comutatividade(a: nat, b: nat)
    ensures a + b == b + a,
{
}

// A pré-condição é uma obrigação de quem chama.
fn adicionar(a: u32, b: u32) -> (r: u32)
    requires (a as int) + (b as int) <= u32::MAX as int,
    ensures r as int == (a as int) + (b as int),
{
    a + b
}

// Mesma política da reserva Rust, com uma implementação própria.
// A API aceita toda tripla de u32, inclusive entradas inválidas.
fn reservar(u: u32, p: u32, l: u32) -> (r: Option<u32>)
    ensures
        match r {
            Some(v) => v as int == (u as int) + (p as int) && v <= l,
            None => (u as int) + (p as int) > l as int,
        },
{
    if u > l || p > l - u {
        None
    } else {
        Some(adicionar(u, p))
    }
}

fn main() {}

}
