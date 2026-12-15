# Autorise Pont dans le pare-feu Windows (à lancer une fois, en administrateur).
# Le port HTTPS par défaut est 53317. Passez -Port si PONT_HTTPS_PORT est différent.
param(
    [int]$Port = 53317
)

New-NetFirewallRule -DisplayName "Pont (HTTPS local)" -Direction Inbound -Protocol TCP -LocalPort $Port -Action Allow -ErrorAction SilentlyContinue
New-NetFirewallRule -DisplayName "Pont (découverte UDP)" -Direction Inbound -Protocol UDP -LocalPort 53317 -Action Allow -ErrorAction SilentlyContinue
Write-Host "Règles ajoutées pour TCP $Port et UDP 53317."
