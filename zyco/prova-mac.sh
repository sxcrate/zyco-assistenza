#!/bin/bash
# Prova del modulo appena costruito: resta acceso finche' c'e' il file ZYCO_ACCESO,
# poi si spegne da solo. La registrazione sul server si prova su Windows.
set -euo pipefail
APP="$1"
D="$(mktemp -d)"
touch "$D/acceso"
ZYCO_ACCESO="$D/acceso" ZYCO_NUMERO="$D/numero" ZYCO_PADRE=$$ "$APP/Contents/MacOS/Zyco Assistenza" >"$D/uscita.txt" 2>&1 &
P=$!
for _ in $(seq 15); do
  sleep 1
  kill -0 "$P" 2>/dev/null || { echo "Il modulo si e' chiuso da solo:"; cat "$D/uscita.txt"; exit 1; }
done
echo "Acceso da 15 secondi."
rm "$D/acceso"
for _ in $(seq 10); do
  sleep 1
  kill -0 "$P" 2>/dev/null || { echo "Tolto il file, si e' spento."; exit 0; }
done
echo "Tolto il file, e' rimasto acceso."
kill "$P"
exit 1
