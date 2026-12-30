use vstd::prelude::*;

verus! {

fn ler(v: &Vec<u32>, i: usize) -> (r: u32)
    requires i < v.len(),
    ensures r == v@[i as int],
{
    v[i]
}

// O prefixo de tamanho i já foi examinado.
fn todos_zero(v: &Vec<u32>) -> (r: bool)
    ensures r == (forall |j: int| 0 <= j < v.len() ==> v@[j] == 0),
{
    let mut i: usize = 0;
    while i < v.len()
        invariant
            i <= v.len(),
            forall |j: int| 0 <= j < i ==> v@[j] == 0,
        decreases v.len() - i,
    {
        if ler(v, i) != 0 {
            assert(v@[i as int] != 0);
            return false;
        }
        assert(v@[i as int] == 0);
        i = i + 1;
    }
    true
}

fn main() {}

}
