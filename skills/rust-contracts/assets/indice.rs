//! Consulta repetida sobre dados imutáveis. Devolve a primeira posição
//! NO VETOR ORIGINAL, inclusive se a chave ocorrer várias vezes.
#![forbid(unsafe_code)]

pub struct Indice(Vec<(u32, usize)>);

impl Indice {
    pub fn construir(chaves: &[u32]) -> Self {
        let mut pares: Vec<_> = chaves.iter().copied().zip(0..).collect();
        // A segunda componente desempata pela posição original.
        pares.sort_unstable();
        Self(pares)
    }

    pub fn primeira(&self, k: u32) -> Option<usize> {
        let i = self.0.partition_point(|&(x, _)| x < k);
        let &(x, origem) = self.0.get(i)?;
        (x == k).then_some(origem)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn conferir(xs: &[u32]) {
        let indice = Indice::construir(xs);
        assert!(indice.0.windows(2).all(|p| p[0] < p[1]));
        // Certificado independente da ordenação. Cada origem aparece uma vez.
        let mut vistas = vec![false; xs.len()];
        for &(k, i) in &indice.0 {
            assert_eq!(xs.get(i), Some(&k));
            assert!(!vistas[i]);
            vistas[i] = true;
        }
        assert!(vistas.iter().all(|&x| x));
        for k in [0, 1, 2, 3, u32::MAX] {
            let linear = xs.iter().position(|&x| x == k);
            assert_eq!(indice.primeira(k), linear, "{xs:?}, chave {k}");
        }
    }

    #[test]
    fn desempate_e_lacuna() {
        let indice = Indice::construir(&[9, 1, 9, 3, 9]);
        assert_eq!(indice.primeira(9), Some(0));
        assert_eq!(indice.primeira(2), None);
        assert_eq!(indice.primeira(10), None);
    }

    #[test]
    fn todas_as_palavras_curtas() {
        fn visitar(xs: &mut Vec<u32>) {
            conferir(xs);
            if xs.len() < 6 {
                for k in [0, 2, u32::MAX] {
                    xs.push(k);
                    visitar(xs);
                    xs.pop();
                }
            }
        }
        visitar(&mut Vec::new());
    }
}
