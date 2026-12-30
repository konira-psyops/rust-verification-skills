use vstd::prelude::*;

verus! {

fn primeiro_nao_zero(v: &Vec<u8>) -> (r: Option<usize>)
    ensures
        match r {
            Some(k) => k < v.len() && v@[k as int] != 0
                && forall |j: int| 0 <= j < k ==> v@[j] == 0,
            None => forall |j: int| 0 <= j < v.len() ==> v@[j] == 0,
        },
{
    let mut i: usize = 0;
    while i < v.len()
        invariant
            i <= v.len(),
            forall |j: int| 0 <= j < i ==> v@[j] == 0,
        decreases v.len() - i,
    {
        if v[i] != 0 {
            return Some(i);
        }
        assert(v@[i as int] == 0);
        i = i + 1;
    }
    None
}

fn main() {}

}
