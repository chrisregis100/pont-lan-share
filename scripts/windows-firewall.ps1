# Repli manuel si Pont n'a pas été installé par le setup NSIS
# (compilation locale, ou installeur .msi, qui n'ajoute pas ces règles).
# À lancer une fois, dans PowerShell administrateur.
# L'installateur NSIS (Pont_*_x64-setup.exe) fait la même chose tout seul.
param(
    [int]$Port = 53317,
    [string]$Exe = ""
)

function Remove-PontRule([string]$Name) {
    netsh advfirewall firewall delete rule name="$Name" | Out-Null
}

Remove-PontRule "Pont (HTTPS local)"
Remove-PontRule "Pont (découverte UDP)"
Remove-PontRule "Pont UDP 53317"
Remove-PontRule "Pont TCP $Port"

if ($Exe -ne "") {
    Remove-PontRule "Pont programme"
    netsh advfirewall firewall add rule name="Pont programme" dir=in action=allow program="$Exe" enable=yes profile=any
}

netsh advfirewall firewall add rule name="Pont TCP $Port" dir=in action=allow protocol=TCP localport=$Port enable=yes profile=any
netsh advfirewall firewall add rule name="Pont UDP 53317" dir=in action=allow protocol=UDP localport=53317 enable=yes profile=any

Write-Host "Règles ajoutées : TCP $Port, UDP 53317$(if ($Exe) { ", programme $Exe" })."
