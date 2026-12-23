; Instalador do Perin 2.0, antes GearFree e MouseFree.
; Instala em %LOCALAPPDATA%\Perin, sem pedir administrador,
; limpa o legado dos nomes antigos e registra a identidade
; própria do app para a notificação de bateria baixa sair como
; Perin, com ícone, nunca como Windows PowerShell.

Unicode True
Name "Perin"
OutFile "..\dist\Perin-2.4.2-instalador.exe"
InstallDir "$LOCALAPPDATA\Perin"
RequestExecutionLevel user
Icon "..\assets\icon.ico"
UninstallIcon "..\assets\icon.ico"
VIProductVersion "2.4.2.0"
VIAddVersionKey "ProductName" "Perin"
VIAddVersionKey "FileDescription" "Instalador do Perin, configurador de periféricos no PC"
VIAddVersionKey "CompanyName" "Harley Nascimento"
VIAddVersionKey "FileVersion" "2.4.2.0"
VIAddVersionKey "ProductVersion" "2.4.2.0"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 Harley Nascimento"
VIAddVersionKey "OriginalFilename" "Perin-2.4.2-instalador.exe"

; Identidade do app nas notificações e na barra de tarefas.
; O programa precisa enviar o toast com este mesmo AUMID.
!define AUMID "HarleyNascimento.Perin"

!include "MUI2.nsh"
!include "LogicLib.nsh"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"
Function .onInit
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd

; Limpeza do legado MouseFree e GearFree. O autostart antigo é
; removido e, se existia, migra para o Perin já apontando para o
; executável novo, para quem iniciava com o Windows não perder
; isso na renomeação. A configuração em %APPDATA% não é tocada:
; quem lê e migra o config antigo é o próprio programa.
Function LimparLegado
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "GearFree"
  ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MouseFree"
  ReadRegStr $2 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Perin"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "GearFree"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MouseFree"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "GearFree"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "MouseFree"
  ${If} $0 != ""
  ${OrIf} $1 != ""
  ${OrIf} $2 != ""
    ; Quem já iniciava com o Windows continua iniciando, agora
    ; apontando para a pasta escolhida nesta instalação, mesmo
    ; fora da pasta padrão. O programa confere de novo ao abrir.
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Perin" '"$INSTDIR\Perin.exe" --minimized'
    ; Estado aprovado ligado, igual ao Gerenciador de Tarefas:
    ; 02 no primeiro byte. Sem isto o Windows segura o início
    ; mesmo com a entrada na chave Run.
    WriteRegBin HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "Perin" 020000000000000000000000
  ${EndIf}
  Delete "$DESKTOP\GearFree.lnk"
  Delete "$DESKTOP\MouseFree.lnk"
  Delete "$SMPROGRAMS\GearFree\GearFree.lnk"
  RMDir "$SMPROGRAMS\GearFree"
  Delete "$SMPROGRAMS\MouseFree\MouseFree.lnk"
  RMDir "$SMPROGRAMS\MouseFree"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\GearFree"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MouseFree"
  ; Executável antigo na pasta padrão, só se não for a pasta nova.
  ${If} $INSTDIR != "$LOCALAPPDATA\GearFree"
    Delete "$LOCALAPPDATA\GearFree\GearFree.exe"
    Delete "$LOCALAPPDATA\GearFree\desinstalar.exe"
    RMDir "$LOCALAPPDATA\GearFree"
  ${EndIf}
  ${If} $INSTDIR != "$LOCALAPPDATA\MouseFree"
    Delete "$LOCALAPPDATA\MouseFree\MouseFree.exe"
    Delete "$LOCALAPPDATA\MouseFree\desinstalar.exe"
    RMDir "$LOCALAPPDATA\MouseFree"
  ${EndIf}
FunctionEnd

Section "Instalar"
  ; Fecha uma versão aberta, nova ou antiga, para trocar o arquivo.
  nsExec::Exec 'taskkill /IM Perin.exe /F'
  nsExec::Exec 'taskkill /IM GearFree.exe /F'
  nsExec::Exec 'taskkill /IM MouseFree.exe /F'
  Sleep 500
  Call LimparLegado
  SetOutPath "$INSTDIR"
  File "/oname=Perin.exe" "..\dist\Perin.exe"
  File "/oname=Perin.ico" "..\assets\icon.ico"
  ; Sem marca de download no executável instalado.
  Delete "$INSTDIR\Perin.exe:Zone.Identifier"
  CreateShortcut "$DESKTOP\Perin.lnk" "$INSTDIR\Perin.exe" "" "$INSTDIR\Perin.ico" 0 SW_SHOWNORMAL "" "Perin, configurador de periféricos: mouse Darmoshark M3, teclado Attack Shark K86, DPI e bateria"
  CreateDirectory "$SMPROGRAMS\Perin"
  CreateShortcut "$SMPROGRAMS\Perin\Perin.lnk" "$INSTDIR\Perin.exe" "" "$INSTDIR\Perin.ico" 0 SW_SHOWNORMAL "" "Perin, configurador de periféricos: mouse Darmoshark M3, teclado Attack Shark K86, DPI e bateria"
  ; Atalhos pesquisáveis por função, um por idioma, dentro da
  ; pasta do Perin no menu Iniciar. O nome inventado não diz o
  ; que o app faz; estes aparecem buscando periféricos, mouse,
  ; teclado, DPI ou bateria, sem duplicar o atalho principal.
  CreateShortcut "$SMPROGRAMS\Perin\Periféricos, mouse, teclado e bateria (Perin).lnk" "$INSTDIR\Perin.exe" "" "$INSTDIR\Perin.ico" 0 SW_SHOWNORMAL "" "Perin: periféricos no PC, mouse Darmoshark M3, teclado Attack Shark K86, DPI, taxa e bateria"
  CreateShortcut "$SMPROGRAMS\Perin\Peripherals, mouse, keyboard and battery (Perin).lnk" "$INSTDIR\Perin.exe" "" "$INSTDIR\Perin.ico" 0 SW_SHOWNORMAL "" "Perin: PC peripherals, Darmoshark M3 mouse, Attack Shark K86 keyboard, DPI, polling rate and battery"
  CreateShortcut "$SMPROGRAMS\Perin\Periféricos, ratón, teclado y batería (Perin).lnk" "$INSTDIR\Perin.exe" "" "$INSTDIR\Perin.ico" 0 SW_SHOWNORMAL "" "Perin: periféricos en la PC, ratón Darmoshark M3, teclado Attack Shark K86, DPI, tasa y batería"
  ; AUMID gravado nos atalhos, para a notificação e a barra de
  ; tarefas conhecerem o Perin. O script roda uma vez aqui e é
  ; apagado em seguida; se falhar, a instalação segue e o
  ; registro abaixo segura a identidade da notificação.
  SetOutPath "$TEMP"
  File "aumid.ps1"
  nsExec::Exec 'powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "$TEMP\aumid.ps1" -Aumid "${AUMID}" -Shortcuts "$SMPROGRAMS\Perin\Perin.lnk|$DESKTOP\Perin.lnk|$SMPROGRAMS\Perin\Periféricos, mouse, teclado e bateria (Perin).lnk|$SMPROGRAMS\Perin\Peripherals, mouse, keyboard and battery (Perin).lnk|$SMPROGRAMS\Perin\Periféricos, ratón, teclado y batería (Perin).lnk"'
  Pop $0
  Delete "$TEMP\aumid.ps1"
  SetOutPath "$INSTDIR"
  ; Segunda via da identidade: AUMID registrado com nome e ícone.
  WriteRegStr HKCU "Software\Classes\AppUserModelId\${AUMID}" "DisplayName" "Perin"
  WriteRegStr HKCU "Software\Classes\AppUserModelId\${AUMID}" "IconUri" "$INSTDIR\Perin.ico"
  WriteUninstaller "$INSTDIR\desinstalar.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Perin" "DisplayName" "Perin"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Perin" "DisplayVersion" "2.4.2"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Perin" "Publisher" "Harley Nascimento"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Perin" "DisplayIcon" "$INSTDIR\Perin.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Perin" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Perin" "UninstallString" '"$INSTDIR\desinstalar.exe"'
  Exec '"$INSTDIR\Perin.exe"'
SectionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /IM Perin.exe /F'
  Sleep 500
  Delete "$DESKTOP\Perin.lnk"
  Delete "$SMPROGRAMS\Perin\Perin.lnk"
  Delete "$SMPROGRAMS\Perin\Periféricos, mouse, teclado e bateria (Perin).lnk"
  Delete "$SMPROGRAMS\Perin\Peripherals, mouse, keyboard and battery (Perin).lnk"
  Delete "$SMPROGRAMS\Perin\Periféricos, ratón, teclado y batería (Perin).lnk"
  RMDir "$SMPROGRAMS\Perin"
  Delete "$INSTDIR\Perin.exe"
  Delete "$INSTDIR\Perin.ico"
  Delete "$INSTDIR\desinstalar.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Perin"
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\${AUMID}"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Perin"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "Perin"
SectionEnd
