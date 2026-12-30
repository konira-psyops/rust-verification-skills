//! Modelo de duas chamadas, uma unidade disponível, sem reposição.
//! A conta de sucessos é observável. Conferir só o saldo perderia uma concessão dupla.
use loom::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use loom::sync::Arc;
use loom::thread;

fn reservar(saldo: &AtomicUsize) -> bool {
    let mut s = saldo.load(SeqCst);
    while s > 0 {
        match saldo.compare_exchange(s, s - 1, SeqCst, SeqCst) {
            Ok(_) => return true,
            Err(atual) => s = atual,
        }
    }
    false
}

#[test]
fn uma_unidade_dois_clientes() {
    loom::model(|| {
        let saldo = Arc::new(AtomicUsize::new(1));
        let copia = saldo.clone();
        let outro = thread::spawn(move || reservar(&copia));
        let a = reservar(&saldo);
        let b = outro.join().unwrap();
        assert_eq!(saldo.load(SeqCst), 0);
        assert_eq!(usize::from(a) + usize::from(b), 1, "concessoes");
    });
}
