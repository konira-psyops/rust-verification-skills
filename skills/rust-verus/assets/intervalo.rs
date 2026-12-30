use vstd::prelude::*;

verus! {

spec fn cabe(i: u32, n: u32, t: u32) -> bool {
    (i as int) + (n as int) <= t as int
}

proof fn cabe_por_subtracao(i: u32, n: u32, t: u32)
    requires i <= t,
    ensures cabe(i, n, t) == ((n as int) <= (t as int) - (i as int)),
{
}

fn somar(i: u32, n: u32) -> (r: u32)
    requires (i as int) + (n as int) <= u32::MAX as int,
    ensures r as int == (i as int) + (n as int),
{
    i + n
}

fn fim(i: u32, n: u32, t: u32) -> (r: Option<u32>)
    ensures
        match r {
            Some(f) => cabe(i, n, t) && f as int == (i as int) + (n as int),
            None => !cabe(i, n, t),
        },
{
    if i > t {
        return None;
    }
    proof { cabe_por_subtracao(i, n, t); }
    if n <= t - i {
        Some(somar(i, n))
    } else {
        None
    }
}

fn main() {}

}
