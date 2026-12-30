//! Fim exclusivo de um intervalo. O início pode coincidir com o fim do buffer.
#![forbid(unsafe_code)]

pub fn fim(inicio: u32, tamanho: u32, total: u32) -> Option<u32> {
    let limite = inicio.checked_add(tamanho)?;
    (limite <= total).then_some(limite)
}

#[cfg(test)]
mod testes {
    use super::fim;

    // O oráculo decide por espaço livre e só então calcula o resultado.
    fn referencia(inicio: u32, tamanho: u32, total: u32) -> Option<u32> {
        let livre = total.checked_sub(inicio)?;
        let sobra = livre.checked_sub(tamanho)?;
        Some(total - sobra)
    }

    #[test]
    fn fronteiras() {
        assert_eq!(fim(7, 3, 10), Some(10));
        assert_eq!(fim(10, 0, 10), Some(10));
        assert_eq!(fim(11, 0, 10), None);
        assert_eq!(fim(7, 4, 10), None);
        assert_eq!(fim(u32::MAX, 1, u32::MAX), None);
    }

    #[test]
    fn compara_com_referencia() {
        let pontos = [0, 1, 2, 255, 256, 1 << 31, u32::MAX - 1, u32::MAX];
        for i in pontos {
            for n in pontos {
                for t in pontos {
                    assert_eq!(fim(i, n, t), referencia(i, n, t), "fim({i}, {n}, {t})");
                }
            }
        }
    }
}
