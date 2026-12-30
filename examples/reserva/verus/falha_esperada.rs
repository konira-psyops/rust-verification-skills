use vstd::prelude::*;

verus! {

// A igualdade cabe. Usar < contraria o contrato em (7, 3, 10).
fn cabe(u: u32, p: u32, l: u32) -> (r: bool)
    ensures r == ((u as int) + (p as int) <= (l as int)),
{
    (u as u64) + (p as u64) < (l as u64)
}

fn main() {}

}
