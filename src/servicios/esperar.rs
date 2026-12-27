//! Espera la respuesta de una función de Windows, con un límite de tiempo.
use std::sync::mpsc::channel;
use std::time::Duration;
use windows::Win32::Foundation::E_ABORT;
use windows::core::{Error, Result, RuntimeType};
use windows_future::IAsyncOperation;

/// Solo se usa desde hilos multiproceso (COINIT_MULTITHREADED): ahí lo que entrega Windows
/// se puede usar desde cualquiera de ellos.
struct Pasa<T>(T);
unsafe impl<T> Send for Pasa<T> {}

pub fn esperar<T: RuntimeType + 'static>(op: IAsyncOperation<T>, ms: u64) -> Result<T> {
    let (envia, recibe) = channel();
    op.when(move |r| {
        let _ = envia.send(Pasa(r));
    })?;
    recibe.recv_timeout(Duration::from_millis(ms)).map(|p| p.0).unwrap_or_else(|_| Err(Error::new(E_ABORT, "Windows no respondió a tiempo")))
}
