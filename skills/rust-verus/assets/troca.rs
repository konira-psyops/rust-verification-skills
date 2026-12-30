use vstd::prelude::*;
use vstd::seq_lib::to_multiset_update;

verus! {

proof fn permuta(s: Seq<u8>, i: int, j: int)
    requires 0 <= i < s.len(), 0 <= j < s.len(),
    ensures s.update(i, s[j]).update(j, s[i]).to_multiset() =~= s.to_multiset(),
{
    if i == j {
        assert(s.update(i, s[j]).update(j, s[i]) =~= s);
    } else {
        let t = s.update(i, s[j]);
        to_multiset_update(s, i, s[j]);
        to_multiset_update(t, j, s[i]);
        s.lemma_index_contains(i);
        vstd::seq_lib::to_multiset_contains(s, s[i]);
        assert(s.to_multiset().count(s[i]) > 0);
        assert(t.update(j, s[i]).to_multiset() =~= s.to_multiset()) by {
            assert forall |x: u8| #[trigger] t.update(j, s[i]).to_multiset().count(x)
                == s.to_multiset().count(x) by {
                if x == s[i] {} else if x == s[j] {}
            }
        }
    }
}

fn trocar(v: &mut Vec<u8>, i: usize, j: usize)
    requires i < old(v).len(), j < old(v).len(),
    ensures
        final(v).len() == old(v).len(),
        final(v)@[i as int] == old(v)@[j as int],
        final(v)@[j as int] == old(v)@[i as int],
        forall |k: int| 0 <= k < final(v).len() && k != i && k != j ==> final(v)@[k] == old(v)@[k],
        final(v)@.to_multiset() =~= old(v)@.to_multiset(),
{
    let ghost s = v@;
    let a = v[i];
    let b = v[j];
    v.set(i, b);
    v.set(j, a);
    proof { permuta(s, i as int, j as int); }
}

fn main() {}

}
