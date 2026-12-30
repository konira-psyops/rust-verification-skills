//! Uma segunda forma de decidir, sem somar antes de testar o espaço restante.
fn referencia(uso: u32, pedido: u32, limite: u32) -> Option<u32> {
    let livre = limite.checked_sub(uso)?;
    let restante = livre.checked_sub(pedido)?;
    Some(limite - restante)
}

fn main() {
    let valores: Vec<_> = (0..32)
        .chain([i32::MAX as u32, 1 << 31, u32::MAX - 1, u32::MAX])
        .collect();
    let mut total = 0;
    let mut erros = 0;
    for &u in &valores {
        for &p in &valores {
            for &l in &valores {
                total += 1;
                if reserva::reservar(u, p, l) != referencia(u, p, l) {
                    if erros == 0 {
                        println!("Primeira diferença em ({u}, {p}, {l})");
                    }
                    erros += 1;
                }
            }
        }
    }
    println!("Grade Rust | {total} entradas | {erros} divergências");
    assert_eq!(total, 46_656);
    if erros != 0 {
        std::process::exit(1);
    }
}
