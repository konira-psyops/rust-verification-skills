use vstd::prelude::*;
use vstd::arithmetic::div_mod::lemma_div_is_strictly_smaller;

verus! {

spec fn ordenada(s: Seq<u32>) -> bool {
    forall |i: int, j: int| 0 <= i <= j < s.len() ==> s[i] <= s[j]
}

// Se k divide os valores <= x e > x, o filtro conta todo o sufixo.
proof fn contar_sufixo(s: Seq<u32>, x: u32, k: int)
    requires
        0 <= k <= s.len(),
        forall |j: int| 0 <= j < k ==> s[j] <= x,
        forall |j: int| k <= j < s.len() ==> s[j] > x,
    ensures s.filter(|y: u32| y > x).len() == s.len() - k,
    decreases s.len(),
{
    if s.len() == 0 {
        assert(s =~= Seq::<u32>::empty());
    } else {
        let i = s.len() - 1;
        let p = s.take(i);
        s.lemma_take_succ_push(i);
        s.lemma_take_len();
        assert(p.push(s[i]) == s);
        p.lemma_filter_push(s[i], |y: u32| y > x);
        if i < k {
            assert(s[i] <= x);
            contar_sufixo(p, x, i);
        } else {
            assert(s[i] > x);
            contar_sufixo(p, x, k);
        }
    }
}

// Dado um vetor com valores já em ordem, devolve o número de elementos
// estritamente maiores que o valor indicado.
fn maiores(v: &Vec<u32>, x: u32) -> (r: usize)
    requires ordenada(v@),
    ensures r == v@.filter(|y: u32| y > x).len(),
{
    let mut lo: usize = 0;
    let mut hi = v.len();
    while lo < hi
        invariant
            ordenada(v@),
            lo <= hi <= v.len(),
            forall |j: int| 0 <= j < lo ==> v@[j] <= x,
            forall |j: int| hi <= j < v.len() ==> v@[j] > x,
        decreases hi - lo,
    {
        proof { lemma_div_is_strictly_smaller(hi as int - lo as int, 2); }
        let m = lo + (hi - lo) / 2;
        assert(lo <= m < hi);
        if v[m] <= x {
            assert forall |j: int| 0 <= j <= m implies v@[j] <= x by {
                assert(v@[j] <= v@[m as int]);
            }
            lo = m + 1;
        } else {
            assert forall |j: int| m <= j < v.len() implies v@[j] > x by {
                assert(v@[m as int] <= v@[j]);
            }
            hi = m;
        }
    }
    proof { contar_sufixo(v@, x, lo as int); }
    v.len() - lo
}

fn main() {}

}
