; Règles de pare-feu Windows, posées par l'installateur NSIS.
; installMode perMachine demande l'élévation, donc netsh a les droits.
; ${MAINBINARYNAME} est le nom du binaire (pont.exe).
;
; La règle « programme » couvre le HTTPS (53317 ou le port suivant),
; l'UDP de découverte et la page navigateur, dont le port HTTP est éphémère.
; Les règles de port gardent 53317 ouvert même si le chemin du binaire change.
; profile=any : un Wi-Fi domestique classé Public bloquerait sinon l'échange.

!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Pare-feu : autoriser Pont sur le réseau local"
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Pont programme"'
  Pop $0
  nsExec::ExecToLog 'netsh advfirewall firewall add rule name="Pont programme" dir=in action=allow program="$INSTDIR\${MAINBINARYNAME}.exe" enable=yes profile=any'
  Pop $0
  DetailPrint "Règle programme : $0"
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Pont UDP 53317"'
  Pop $0
  nsExec::ExecToLog 'netsh advfirewall firewall add rule name="Pont UDP 53317" dir=in action=allow protocol=UDP localport=53317 enable=yes profile=any'
  Pop $0
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Pont TCP 53317"'
  Pop $0
  nsExec::ExecToLog 'netsh advfirewall firewall add rule name="Pont TCP 53317" dir=in action=allow protocol=TCP localport=53317 enable=yes profile=any'
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Pont programme"'
  Pop $0
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Pont UDP 53317"'
  Pop $0
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Pont TCP 53317"'
  Pop $0
!macroend
