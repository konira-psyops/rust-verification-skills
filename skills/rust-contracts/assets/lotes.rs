//! Cada lote é indivisível. O primeiro erro identifica a operação inválida.
//! O saldo nunca deve exceder o limite, nem em um prefixo do lote.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Credito(u8),
    Debito(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Erro {
    Inicial,
    Acima(usize),
    Insuficiente(usize),
}

pub fn aplicar(saldo: &mut u8, limite: u8, ops: &[Op]) -> Result<(), Erro> {
    if *saldo > limite {
        return Err(Erro::Inicial);
    }
    let mut novo = *saldo;
    for (i, &op) in ops.iter().enumerate() {
        novo = match op {
            Op::Credito(x) => novo
                .checked_add(x)
                .filter(|v| *v <= limite)
                .ok_or(Erro::Acima(i))?,
            Op::Debito(x) => novo.checked_sub(x).ok_or(Erro::Insuficiente(i))?,
        };
    }
    *saldo = novo;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::{aplicar, Erro, Op, Op::*};

    // Soma em i16. Antes de cada passo o saldo está entre 0 e 255.
    fn modelo(inicial: u8, limite: u8, ops: &[Op]) -> (Result<(), Erro>, u8) {
        if inicial > limite {
            return (Err(Erro::Inicial), inicial);
        }
        let mut s = i16::from(inicial);
        for (i, &op) in ops.iter().enumerate() {
            s += match op {
                Credito(x) => i16::from(x),
                Debito(x) => -i16::from(x),
            };
            if s < 0 {
                return (Err(Erro::Insuficiente(i)), inicial);
            }
            if s > i16::from(limite) {
                return (Err(Erro::Acima(i)), inicial);
            }
        }
        (Ok(()), u8::try_from(s).unwrap())
    }

    #[test]
    fn falha_tardia_sem_efeito() {
        let mut s = 1;
        let r = aplicar(&mut s, 2, &[Credito(1), Credito(1), Debito(1)]);
        assert_eq!(r, Err(Erro::Acima(1)));
        assert_eq!(s, 1);
    }

    #[test]
    fn todos_os_prefixos() {
        fn visitar(inicial: u8, limite: u8, ops: &mut Vec<Op>) {
            let mut s = inicial;
            let r = aplicar(&mut s, limite, ops);
            assert_eq!(
                (r, s),
                modelo(inicial, limite, ops),
                "{inicial}/{limite} {ops:?}"
            );
            if ops.len() < 4 {
                for op in [Credito(0), Credito(1), Credito(255), Debito(1), Debito(255)] {
                    ops.push(op);
                    visitar(inicial, limite, ops);
                    ops.pop();
                }
            }
        }
        for (inicial, limite) in [(0, 0), (2, 1), (1, 2), (254, 255), (255, 255)] {
            visitar(inicial, limite, &mut Vec::new());
        }
    }
}
