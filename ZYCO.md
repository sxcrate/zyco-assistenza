# Zyco Assistenza

Questa è una versione modificata di [RustDesk](https://github.com/rustdesk/rustdesk)
1.5.5, fatta per l'assistenza da remoto dell'app Zyco per computer. Non è un prodotto
di RustDesk né è approvata da loro. Licenza: AGPL-3.0, la stessa di RustDesk (file
`LICENCE`).

Chi vuole un programma di controllo da remoto usi RustDesk: questa versione si collega
solo al server di Zyco e non serve ad altro.

## Che cosa cambia (dicembre 2026)

- `src/zyco.rs`, `zyco/configurazione.json`: la configurazione è dentro il programma.
  Solo il server di Zyco, solo collegamenti in entrata, sempre con il sì di chi è
  davanti al computer. Trasferimento di file, terminale, tunnel, telecamera, audio e
  oscuramento dello schermo sono spenti. `custom.txt` non si legge.
- Il numero del computer si scrive nel file indicato da `ZYCO_NUMERO`, appena il server
  lo ha registrato.
- Il programma si spegne da solo quando finisce il processo `ZYCO_PADRE` o quando
  sparisce il file `ZYCO_ACCESO`.
- Nome, icone, proprietà del file Windows e identificativo Mac.
- `.github/workflows/zyco.yml`: costruzione per Windows x64 e per Mac, Apple Silicon e
  Intel. Le altre costruzioni di RustDesk sono state tolte.

## Costruzione

Azioni di GitHub → **Zyco Assistenza** → *Run workflow*. Con *server* e *chiave* esce un
modulo di prova per un altro server; senza, quello vero.
