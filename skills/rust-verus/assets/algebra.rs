use vstd::prelude::*;
use vstd::arithmetic::div_mod::{lemma_fundamental_div_mod, lemma_mod_bound};
use vstd::map_lib::{lemma_disjoint_union_size, lemma_union_dom};
use vstd::seq_lib::{to_multiset_build, to_multiset_remove, lemma_seq_union_to_multiset_commutative};

verus! {

// Decompor o deslocamento em número de bloco e posição dentro do bloco.
proof fn endereco(x: int, bloco: int)
    requires 0 <= x, bloco > 0,
    ensures
        x == bloco * (x / bloco) + x % bloco,
        0 <= x % bloco < bloco,
{
    lemma_fundamental_div_mod(x, bloco);
    lemma_mod_bound(x, bloco);
}

proof fn campos(x: u32)
    ensures ((x >> 8u32) << 8u32) | (x & 0xffu32) == x,
{
    assert(((x >> 8u32) << 8u32) | (x & 0xffu32) == x) by (bit_vector);
}

proof fn juntar(a: Map<int, int>, b: Map<int, int>, k: int)
    requires a.dom().disjoint(b.dom()), a.dom().contains(k),
    ensures
        a.union_prefer_right(b).dom() == a.dom().union(b.dom()),
        a.union_prefer_right(b).dom().len() == a.dom().len() + b.dom().len(),
        a.union_prefer_right(b)[k] == a[k],
{
    lemma_union_dom(a, b);
    lemma_disjoint_union_size(a, b);
    assert(!b.dom().contains(k));
}

proof fn mover_para_fim(s: Seq<u8>, i: int)
    requires 0 <= i < s.len(),
    ensures s.remove(i).push(s[i]).to_multiset() =~= s.to_multiset(),
{
    to_multiset_remove(s, i);
    to_multiset_build(s.remove(i), s[i]);
    s.lemma_index_contains(i);
    vstd::seq_lib::to_multiset_contains(s, s[i]);
    assert(s.to_multiset().count(s[i]) > 0);
    assert(s.remove(i).push(s[i]).to_multiset() =~= s.to_multiset());
}

proof fn rotacionar(s: Seq<u8>, i: int)
    requires 0 <= i <= s.len(),
    ensures (s.skip(i) + s.take(i)).to_multiset() =~= s.to_multiset(),
{
    assert(s.take(i) + s.skip(i) =~= s);
    lemma_seq_union_to_multiset_commutative(s.skip(i), s.take(i));
}

fn main() {}

}
