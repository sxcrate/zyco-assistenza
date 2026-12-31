// Zyco Assistenza - modifica a RustDesk 1.5.5, dicembre 2026. AGPL-3.0, come il resto.
//
//! Il modulo di assistenza da remoto dell'app Zyco. Tre cose:
//! 1. la configurazione e' dentro il programma: solo il nostro server, solo collegamenti
//!    in entrata, sempre con il si' di chi e' davanti al computer. Nessun file accanto
//!    all'eseguibile la puo' cambiare;
//! 2. appena il server lo conosce, scrive il proprio numero nel file ZYCO_NUMERO;
//! 3. si spegne da solo se l'app che lo ha acceso non c'e' piu' (ZYCO_PADRE), o se
//!    l'app toglie il file ZYCO_ACCESO.
use hbb_common::{config, log};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, Once},
    time::Duration,
};

const CONFIGURAZIONE: &str = include_str!("../zyco/configurazione.json");

static SORVEGLIA: Once = Once::new();
static ULTIMO_NUMERO: Mutex<String> = Mutex::new(String::new());

/// Al posto di custom.txt. Se la configurazione non si legge il programma si ferma:
/// senza, sarebbe un RustDesk qualunque, collegato al server pubblico.
pub fn configura() {
    // Solo sul Mac: la cartella delle preferenze prende il nome da qui.
    #[cfg(target_os = "macos")]
    {
        *config::ORG.write().unwrap() = "it.zyco".to_owned();
    }
    match serde_json::from_str(CONFIGURAZIONE) {
        Ok(dati) => crate::common::apply_custom_client(dati),
        Err(e) => {
            log::error!("zyco: configurazione illeggibile: {e}");
            std::process::exit(1);
        }
    }
    SORVEGLIA.call_once(sorveglia);
}

/// Il server ha registrato questo computer: da adesso ci si puo' collegare.
pub fn numero_pronto() {
    let Some(file) = percorso("ZYCO_NUMERO") else {
        return;
    };
    let numero = config::Config::get_id();
    let mut ultimo = ULTIMO_NUMERO.lock().unwrap();
    if numero.is_empty() || *ultimo == numero {
        return;
    }
    match scrivi(&file, &numero) {
        Ok(()) => *ultimo = numero,
        Err(e) => log::error!("zyco: il numero non si scrive: {e}"),
    }
}

fn percorso(nome: &str) -> Option<PathBuf> {
    std::env::var_os(nome)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// Prima accanto e poi al suo posto: chi aspetta non legge mai un numero a meta'.
fn scrivi(file: &Path, numero: &str) -> std::io::Result<()> {
    let accanto = file.with_extension("parte");
    std::fs::write(&accanto, numero)?;
    std::fs::rename(&accanto, file)
}

fn sorveglia() {
    let acceso = percorso("ZYCO_ACCESO");
    let padre = std::env::var("ZYCO_PADRE")
        .ok()
        .and_then(|p| p.parse::<u32>().ok())
        .and_then(Padre::apri);
    if acceso.is_none() && padre.is_none() {
        return;
    }
    let ciclo = move || loop {
        std::thread::sleep(Duration::from_secs(1));
        let tolto = acceso.as_ref().map_or(false, |f| !f.exists());
        if tolto || padre.as_ref().map_or(false, |p| !p.vivo()) {
            log::info!("zyco: l'app ha chiuso l'assistenza");
            spegni();
        }
    };
    if let Err(e) = std::thread::Builder::new()
        .name("zyco-sorveglia".into())
        .spawn(ciclo)
    {
        // Senza sorveglianza il modulo potrebbe restare acceso da solo: meglio non partire.
        log::error!("zyco: la sorveglianza non parte: {e}");
        std::process::exit(1);
    }
}

/// Senza passare dalle chiusure ordinate delle librerie: una che si blocca terrebbe
/// condiviso lo schermo.
#[cfg(windows)]
fn spegni() -> ! {
    use winapi::um::processthreadsapi::{GetCurrentProcess, TerminateProcess};
    unsafe { TerminateProcess(GetCurrentProcess(), 0) };
    std::process::abort()
}

#[cfg(not(windows))]
fn spegni() -> ! {
    unsafe { hbb_common::libc::_exit(0) }
}

/// Il processo dell'app. Su Windows si tiene aperto il suo handle, cosi' il numero di
/// processo riusato da un altro programma non inganna.
#[cfg(windows)]
struct Padre(usize);

#[cfg(windows)]
impl Padre {
    fn apri(pid: u32) -> Option<Self> {
        use winapi::um::{processthreadsapi::OpenProcess, winnt::SYNCHRONIZE};
        let h = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
        (!h.is_null()).then(|| Self(h as usize))
    }

    fn vivo(&self) -> bool {
        use winapi::{shared::winerror::WAIT_TIMEOUT, um::synchapi::WaitForSingleObject};
        unsafe { WaitForSingleObject(self.0 as _, 0) == WAIT_TIMEOUT }
    }
}

#[cfg(not(windows))]
struct Padre(u32);

#[cfg(not(windows))]
impl Padre {
    fn apri(pid: u32) -> Option<Self> {
        (pid > 1).then(|| Self(pid))
    }

    fn vivo(&self) -> bool {
        // EPERM vuol dire che c'e' ma e' di un altro utente: solo ESRCH dice che non c'e' piu'.
        let r = unsafe { hbb_common::libc::kill(self.0 as _, 0) };
        r == 0 || std::io::Error::last_os_error().raw_os_error() != Some(hbb_common::libc::ESRCH)
    }
}
