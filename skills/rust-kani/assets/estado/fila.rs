//! Fila circular de capacidade três. Células livres podem conter dados antigos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fila {
    dados: [u8; 3],
    inicio: usize,
    len: usize,
}

impl Fila {
    pub fn inserir(&mut self, x: u8) -> Result<(), u8> {
        if self.len == 3 {
            return Err(x);
        }
        self.dados[(self.inicio + self.len) % 3] = x;
        self.len += 1;
        Ok(())
    }

    pub fn retirar(&mut self) -> Option<u8> {
        if self.len == 0 {
            return None;
        }
        let x = self.dados[self.inicio];
        self.inicio = (self.inicio + 1) % 3;
        self.len -= 1;
        Some(x)
    }
}

#[cfg(kani)]
mod provas {
    use super::Fila;

    fn valida(f: &Fila) -> bool {
        f.inicio < 3 && f.len <= 3
    }

    fn arbitraria() -> Fila {
        let f = Fila {
            dados: kani::any(),
            inicio: kani::any(),
            len: kani::any(),
        };
        // Invariante de representação privado. A base e os passos abaixo o preservam.
        kani::assume(valida(&f));
        f
    }

    // A referência usa rotações explícitas, sem copiar o cálculo modular da fila.
    fn linear(f: &Fila) -> [u8; 3] {
        let [a, b, c] = f.dados;
        match f.inicio {
            0 => [a, b, c],
            1 => [b, c, a],
            2 => [c, a, b],
            _ => unreachable!(),
        }
    }

    #[kani::proof]
    fn base() {
        let f = Fila::default();
        kani::assert(valida(&f) && f.len == 0, "fila inicial valida e vazia");
    }

    #[kani::proof]
    #[kani::unwind(4)]
    fn inserir() {
        let mut f = arbitraria();
        let antes = f;
        let x: u8 = kani::any();
        let r = f.inserir(x);
        kani::assert(valida(&f), "representacao apos insercao");
        if antes.len == 3 {
            kani::assert(r == Err(x), "devolve item recusado");
            kani::assert(f == antes, "recusa preserva fila");
        } else {
            kani::assert(r == Ok(()), "aceita com espaco");
            kani::assert(f.len == antes.len + 1, "insercao aumenta tamanho");
            let atual = linear(&f);
            let anterior = linear(&antes);
            let mut i = 0;
            while i < antes.len {
                kani::assert(atual[i] == anterior[i], "preserva prefixo");
                i += 1;
            }
            kani::assert(atual[antes.len] == x, "insere no fim");
        }
        kani::cover!(antes.len == 3 && r.is_err(), "cheia");
        kani::cover!(
            antes.inicio == 2 && antes.len == 1 && r.is_ok(),
            "volta ao zero"
        );
    }

    #[kani::proof]
    #[kani::unwind(4)]
    fn retirar() {
        let mut f = arbitraria();
        let antes = f;
        let r = f.retirar();
        kani::assert(valida(&f), "representacao apos retirada");
        if antes.len == 0 {
            kani::assert(r.is_none(), "retirada vazia sem item");
            kani::assert(f == antes, "retirada vazia preserva fila");
        } else {
            let anterior = linear(&antes);
            let atual = linear(&f);
            kani::assert(r == Some(anterior[0]), "retira primeiro");
            kani::assert(f.len + 1 == antes.len, "retirada reduz tamanho");
            let mut i = 0;
            while i < f.len {
                kani::assert(atual[i] == anterior[i + 1], "preserva sufixo");
                i += 1;
            }
        }
        kani::cover!(antes.len == 0 && r.is_none(), "vazia");
        kani::cover!(
            antes.inicio == 2 && antes.len == 3 && r.is_some(),
            "remove na borda"
        );
    }
}

#[test]
fn volta_ao_inicio() {
    let mut f = Fila::default();
    for x in [7, 8, 9] {
        assert_eq!(f.inserir(x), Ok(()));
    }
    assert_eq!(f.inserir(10), Err(10));
    assert_eq!(f.retirar(), Some(7));
    assert_eq!(f.inserir(10), Ok(()));
    for x in [8, 9, 10] {
        assert_eq!(f.retirar(), Some(x));
    }
    assert_eq!(f.retirar(), None);
}
