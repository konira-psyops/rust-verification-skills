//! Uma única decisão para rustc, Verus e, opcionalmente, Kani.
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, vstd::prelude::verus_spec(aceita =>
    ensures aceita == (!falhou && blobs <= escritas
        && (!mista || escritas == 0 || (0 < blobs && blobs < escritas))),
))]
pub fn admitir(mista: bool, escritas: usize, blobs: usize, falhou: bool) -> bool {
    if falhou || blobs > escritas {
        return false;
    }
    !mista || escritas == 0 || (blobs != 0 && escritas - blobs != 0)
}

#[cfg(any(test, kani))]
fn referencia(mista: bool, escritas: usize, blobs: usize, falhou: bool) -> bool {
    match escritas.checked_sub(blobs) {
        None => false,
        Some(_) if falhou => false,
        Some(nativas) => !mista || escritas == 0 || (nativas > 0 && blobs > 0),
    }
}

#[test]
fn grade() {
    let limites = [0, 1, 2, 3, 64, 65, usize::MAX - 1, usize::MAX];
    for escritas in limites {
        for blobs in limites {
            for mista in [false, true] {
                for falhou in [false, true] {
                    assert_eq!(
                        admitir(mista, escritas, blobs, falhou),
                        referencia(mista, escritas, blobs, falhou),
                        "{mista} {escritas} {blobs} {falhou}"
                    );
                }
            }
        }
    }
}

#[test]
fn excesso_sem_mistura() {
    assert!(!admitir(false, 1, 2, false));
}

#[test]
fn pagina_valida_fora_da_grade() {
    assert!(admitir(true, 37, 1, false));
}

#[cfg(kani)]
#[kani::proof]
fn decisao_exata() {
    let mista: bool = kani::any();
    let escritas: usize = kani::any();
    let blobs: usize = kani::any();
    let falhou: bool = kani::any();
    let aceita = admitir(mista, escritas, blobs, falhou);
    kani::assert(
        aceita == referencia(mista, escritas, blobs, falhou),
        "admissao exata",
    );
    kani::cover!(!mista && !falhou && blobs > escritas && !aceita, "excesso");
    kani::cover!(mista && escritas == 37 && blobs == 1 && aceita, "sentinela");
    kani::cover!(mista && escritas == 0 && aceita, "vazia");
    kani::cover!(falhou && escritas == 2 && blobs == 1 && !aceita, "falha");
}

fn main() {}
