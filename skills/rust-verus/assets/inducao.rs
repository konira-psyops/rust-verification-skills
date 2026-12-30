use vstd::prelude::*;

verus! {

// Definição pela direita, alinhada com o push do laço.
spec fn soma(s: Seq<u8>) -> nat
    decreases s.len(),
{
    if s.len() == 0 { 0 } else { soma(s.drop_last()) + s.last() as nat }
}

proof fn soma_push(s: Seq<u8>, x: u8)
    ensures soma(s.push(x)) == soma(s) + x as nat,
{
    assert(s.push(x).drop_last() =~= s);
    assert(s.push(x).last() == x);
}

// Esta lei também permite dividir o trabalho em blocos.
proof fn soma_concat(a: Seq<u8>, b: Seq<u8>)
    ensures soma(a + b) == soma(a) + soma(b),
    decreases b.len(),
{
    if b.len() == 0 {
        assert(a + b =~= a);
    } else {
        let t = b.drop_last();
        let x = b.last();
        soma_concat(a, t);
        soma_push(a + t, x);
        assert((a + t).push(x) =~= a + b);
    }
}

// Cada byte contribui no máximo 255. Acima do limite, o resultado é None.
fn soma_u16(v: &Vec<u8>) -> (r: Option<u16>)
    ensures
        match r {
            Some(n) => n as nat == soma(v@),
            None => soma(v@) > u16::MAX,
        },
{
    let mut i: usize = 0;
    let mut acc: u16 = 0;
    while i < v.len()
        invariant
            i <= v.len(),
            acc as nat == soma(v@.take(i as int)),
        decreases v.len() - i,
    {
        let x = v[i] as u16;
        proof {
            v@.lemma_take_succ_push(i as int);
            soma_push(v@.take(i as int), v@[i as int]);
        }
        if acc > u16::MAX - x {
            proof {
                let pref = v@.take(i as int + 1);
                let resto = v@.skip(i as int + 1);
                assert(pref + resto =~= v@);
                soma_concat(pref, resto);
            }
            return None;
        }
        acc += x;
        i += 1;
    }
    proof { v@.lemma_take_len(); }
    Some(acc)
}

fn main() {}

}
