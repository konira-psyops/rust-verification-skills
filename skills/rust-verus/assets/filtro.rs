use vstd::prelude::*;

verus! {

// Igualdade de sequências fixa o conteúdo, a ordem e a multiplicidade.
fn nao_zero(v: &Vec<u8>) -> (r: Vec<u8>)
    ensures r@ == v@.filter(|x: u8| x != 0),
{
    let mut saida = Vec::<u8>::new();
    let mut i: usize = 0;
    assert(v@.take(0) =~= Seq::<u8>::empty());
    while i < v.len()
        invariant
            i <= v.len(),
            saida@ == v@.take(i as int).filter(|x: u8| x != 0),
        decreases v.len() - i,
    {
        let x = v[i];
        proof {
            v@.lemma_take_succ_push(i as int);
            v@.take(i as int).lemma_filter_push(x, |y: u8| y != 0);
        }
        if x != 0 {
            saida.push(x);
        }
        i += 1;
    }
    proof { v@.lemma_take_len(); }
    saida
}

fn main() {}

}
