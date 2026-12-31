"""Controlla la configurazione del modulo e, per una prova, ne cambia server e chiave.

    python3 zyco/configura.py                      controlla e basta
    python3 zyco/configura.py <server> <chiave>    cambia e controlla

Se qualcosa non va la costruzione si ferma: un modulo senza il nostro server e senza
la conferma di chi e' al computer non deve uscire.
"""
import base64
import json
import re
import sys
from pathlib import Path

FILE = Path(__file__).with_name("configurazione.json")
PRETESI = {"approve-mode": "click", "register-device": "N", "enable-file-transfer": "N", "enable-terminal": "N", "enable-tunnel": "N", "enable-privacy-mode": "N", "direct-server": "N"}

dati = json.loads(FILE.read_text(encoding="utf-8"))
fissi = dati["override-settings"]
if len(sys.argv) == 3 and sys.argv[1] and sys.argv[2]:
    fissi["custom-rendezvous-server"] = fissi["relay-server"] = sys.argv[1]
    fissi["key"] = sys.argv[2]

errori = [f"{k} dev'essere {v}" for k, v in PRETESI.items() if fissi.get(k) != v]
if dati.get("conn-type") != "incoming":
    errori.append("conn-type dev'essere incoming")
if not re.fullmatch(r"[A-Za-z0-9.-]{4,}", fissi["custom-rendezvous-server"]):
    errori.append("il server non e' valido")
try:
    if len(base64.b64decode(fissi["key"], validate=True)) != 32:
        raise ValueError
except ValueError:
    errori.append("la chiave del server manca o non e' valida")
if not all(isinstance(v, str) for v in fissi.values()):
    errori.append("i valori devono essere testi")
if errori:
    sys.exit("configurazione.json: " + "; ".join(errori))

FILE.write_text(json.dumps(dati, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
print("Server:", fissi["custom-rendezvous-server"], "- chiave:", fissi["key"])
