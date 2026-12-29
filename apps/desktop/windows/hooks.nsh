; Lets students' phones reach AirQuiz. The rule covers this program only, on the
; local subnet only. Adding it needs an administrator: in a per-user install the
; command fails harmlessly and Windows asks on first use instead.

!macro AIRQUIZ_REMOVE_FIREWALL_RULE
  nsExec::Exec '"$SYSDIR\netsh.exe" advfirewall firewall delete rule name="AirQuiz" program="$INSTDIR\AirQuiz.exe"'
  Pop $0
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro AIRQUIZ_REMOVE_FIREWALL_RULE
  nsExec::Exec '"$SYSDIR\netsh.exe" advfirewall firewall add rule name="AirQuiz" dir=in action=allow program="$INSTDIR\AirQuiz.exe" profile=private,public remoteip=localsubnet enable=yes'
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro AIRQUIZ_REMOVE_FIREWALL_RULE
!macroend
