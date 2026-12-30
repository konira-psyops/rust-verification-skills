//! Insere uma lacuna zerada sem alocar. A implementação segura de referência
//! usa copy_within. O laço de testes compara todo o buffer, incluindo a cauda.
#![deny(unsafe_op_in_unsafe_fn)]

/// Desloca buf[pos..usados] uma posição à direita e grava zero em pos.
/// Falha sem escrever se os limites forem inválidos ou faltar espaço.
pub fn abrir(buf: &mut [u8], usados: usize, pos: usize) -> bool {
    if pos > usados || usados >= buf.len() {
        return false;
    }
    // SAFETY: pos <= usados < len. Origem [pos, usados) e destino
    // [pos+1, usados+1) pertencem ao mesmo empréstimo exclusivo de bytes
    // inicializados. Podem se sobrepor. Com zero bytes, pos+1 pode ser len.
    // u8 tem alinhamento 1, é Copy e aceita todo padrão de bits.
    unsafe {
        let p = buf.as_mut_ptr().add(pos);
        std::ptr::copy(p, p.add(1), usados - pos);
    }
    buf[pos] = 0;
    true
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sobreposicao() {
        let mut v = [3, 4, 5, 88, 99];
        assert!(abrir(&mut v, 3, 0));
        assert_eq!(v, [0, 3, 4, 5, 99]);
    }

    #[test]
    fn compara_inclusive_erros() {
        let dominio = [0, 1, 2, 3, 4, 5, 6, usize::MAX];
        for len in 0..=5 {
            for usados in dominio {
                for pos in dominio {
                    let mut buf = [1, 2, 3, 4, 5];
                    let mut esperado = buf;
                    let cabe = pos <= usados && usados < len;
                    if cabe {
                        esperado.copy_within(pos..usados, pos + 1);
                        esperado[pos] = 0;
                    }
                    let r = abrir(&mut buf[..len], usados, pos);
                    assert_eq!((r, buf), (cabe, esperado), "{len}, {usados}, {pos}");
                }
            }
        }
    }
}
