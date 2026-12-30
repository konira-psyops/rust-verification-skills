use vstd::prelude::*;
use vstd::arithmetic::div_mod::lemma_div_is_strictly_smaller;

verus! {

spec fn ordenada(s: Seq<u32>) -> bool {
    forall |i: int, j: int| 0 <= i <= j < s.len() ==> s[i] <= s[j]
}

// O resultado é uma fronteira. Pode ser len(), inclusive para a entrada vazia.
fn inferior(v: &Vec<u32>, chave: u32) -> (r: usize)
    requires ordenada(v@),
    ensures
        r <= v.len(),
        forall |j: int| 0 <= j < r ==> v@[j] < chave,
        forall |j: int| r <= j < v.len() ==> v@[j] >= chave,
{
    let mut lo: usize = 0;
    let mut hi = v.len();
    while lo < hi
        invariant
            ordenada(v@),
            lo <= hi <= v.len(),
            forall |j: int| 0 <= j < lo ==> v@[j] < chave,
            forall |j: int| hi <= j < v.len() ==> v@[j] >= chave,
        decreases hi - lo,
    {
        proof { lemma_div_is_strictly_smaller(hi as int - lo as int, 2); }
        let m = lo + (hi - lo) / 2;
        assert(lo <= m < hi);
        if v[m] < chave {
            assert forall |j: int| 0 <= j <= m implies v@[j] < chave by {
                assert(v@[j] <= v@[m as int]);
            }
            lo = m + 1;
        } else {
            assert forall |j: int| m <= j < v.len() implies v@[j] >= chave by {
                assert(v@[m as int] <= v@[j]);
            }
            hi = m;
        }
    }
    lo
}

fn primeira(v: &Vec<u32>, chave: u32) -> (r: Option<usize>)
    requires ordenada(v@),
    ensures
        match r {
            Some(k) => k < v.len() && v@[k as int] == chave
                && forall |j: int| 0 <= j < k ==> v@[j] != chave,
            None => forall |j: int| 0 <= j < v.len() ==> v@[j] != chave,
        },
{
    let k = inferior(v, chave);
    if k < v.len() && v[k] == chave {
        Some(k)
    } else {
        assert forall |j: int| 0 <= j < v.len() implies v@[j] != chave by {
            if j >= k {
                assert(chave < v@[k as int] <= v@[j]);
            }
        }
        None
    }
}

fn main() {}

}
