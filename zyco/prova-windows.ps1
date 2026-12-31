# Prova del modulo appena costruito, contro un server RustDesk vero che gira qui:
# deve registrarsi, scrivere il suo numero, e spegnersi quando l'app lo chiede.
param([Parameter(Mandatory)][string]$Cartella)
$ErrorActionPreference = 'Stop'
$server = (Get-Content zyco/configurazione.json -Raw | ConvertFrom-Json).'override-settings'.'custom-rendezvous-server'
$prova = Join-Path $env:RUNNER_TEMP 'prova-zyco'
New-Item -ItemType Directory -Force $prova | Out-Null

$zip = Join-Path $prova 'server.zip'
Invoke-WebRequest -Uri 'https://github.com/rustdesk/rustdesk-server/releases/download/1.1.16/rustdesk-server-windows-x86_64-unsigned.zip' -OutFile $zip
if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne 'b865a3a62fc8755b45480c508f1c4871c3338590408dda8c58c7e9c373b7adb0') { throw 'server: impronta diversa' }
Expand-Archive $zip -DestinationPath $prova
$hbbs = (Get-ChildItem $prova -Recurse -Filter hbbs.exe | Select-Object -First 1).FullName
$s = Start-Process $hbbs -WorkingDirectory $prova -PassThru -RedirectStandardOutput "$prova/hbbs.txt" -RedirectStandardError "$prova/hbbs-errori.txt"
# Qui, e solo qui, il nome del server vero porta a questa macchina.
if ($server -ne '127.0.0.1') { Add-Content "$env:SystemRoot\System32\drivers\etc\hosts" "`r`n127.0.0.1 $server" }
Start-Sleep 3

$exe = (Resolve-Path (Join-Path $Cartella 'ZycoAssistenza.exe')).Path
$firma = (Get-Item $exe).VersionInfo
if ($firma.ProductName -ne 'Zyco Assistenza') { throw "Nome del prodotto: $($firma.ProductName)" }

function Avvia([string]$padre) {
  $env:ZYCO_NUMERO = "$prova\numero"; $env:ZYCO_ACCESO = "$prova\acceso"; $env:ZYCO_PADRE = $padre
  Remove-Item $env:ZYCO_NUMERO -ErrorAction SilentlyContinue
  New-Item -ItemType File -Force $env:ZYCO_ACCESO | Out-Null
  $p = Start-Process $exe -PassThru
  for ($n = 0; $n -lt 60 -and -not (Test-Path $env:ZYCO_NUMERO); $n++) {
    if ($p.HasExited) { throw "Il modulo si e' chiuso da solo, codice $($p.ExitCode)" }
    Start-Sleep 1
  }
  if (-not (Test-Path $env:ZYCO_NUMERO)) {
    Get-ChildItem "$env:APPDATA\Zyco Assistenza" -Recurse -Filter *.log | ForEach-Object { Get-Content $_.FullName -Tail 60 }
    Get-Content "$prova\hbbs.txt" -Tail 30
    throw 'Il numero non e'' arrivato in 60 secondi'
  }
  $numero = Get-Content $env:ZYCO_NUMERO -Raw
  if ($numero -notmatch '^\d{6,16}$') { throw "Numero non valido: '$numero'" }
  Write-Host "Registrato in $n secondi, numero di $($numero.Length) cifre."
  $p
}

function AspettaSpento($p, [string]$perche) {
  if (-not $p.WaitForExit(10000)) { throw "$($perche): e' rimasto acceso" }
  Start-Sleep 2
  $resti = Get-Process ZycoAssistenza -ErrorAction SilentlyContinue
  if ($resti) { throw "$($perche): restano accesi $($resti.Count) processi" }
  Write-Host "$($perche): spento, non resta niente."
}

$p = Avvia "$PID"
Remove-Item "$prova\acceso"
AspettaSpento $p "L'app toglie il file"

$finto = Start-Process ping -ArgumentList '-n', '600', '127.0.0.1' -PassThru -WindowStyle Hidden
$p = Avvia "$($finto.Id)"
Stop-Process $finto -Force
AspettaSpento $p "L'app si chiude di colpo"
Stop-Process $s -Force
