Unicode True
Name "GearFree"
OutFile "..\dist\GearFree-1.2.2-instalador.exe"
InstallDir "$LOCALAPPDATA\GearFree"
RequestExecutionLevel user
Icon "..\assets\icon.ico"
UninstallIcon "..\assets\icon.ico"
!include "MUI2.nsh"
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
; Paginas classicas abaixo ficam fora, o MUI acima manda.
!if 0
Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
!endif
Section "Instalar"
  ; Fecha uma versão aberta para o arquivo poder ser trocado.
  nsExec::Exec 'taskkill /IM GearFree.exe /F'
  Sleep 500
  SetOutPath "$INSTDIR"
  File "/oname=GearFree.exe" "..\dist\GearFree.exe"
  ; Sem marca de download no executável instalado.
  Delete "$INSTDIR\GearFree.exe:Zone.Identifier"
  CreateShortcut "$DESKTOP\GearFree.lnk" "$INSTDIR\GearFree.exe"
  CreateDirectory "$SMPROGRAMS\GearFree"
  CreateShortcut "$SMPROGRAMS\GearFree\GearFree.lnk" "$INSTDIR\GearFree.exe"
  WriteUninstaller "$INSTDIR\desinstalar.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\GearFree" "DisplayName" "GearFree"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\GearFree" "DisplayVersion" "1.2.2"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\GearFree" "UninstallString" "$INSTDIR\desinstalar.exe"
  Exec '"$INSTDIR\GearFree.exe"'
SectionEnd
Section "Uninstall"
  nsExec::Exec 'taskkill /IM GearFree.exe /F'
  Sleep 500
  Delete "$DESKTOP\GearFree.lnk"
  Delete "$SMPROGRAMS\GearFree\GearFree.lnk"
  RMDir "$SMPROGRAMS\GearFree"
  Delete "$INSTDIR\GearFree.exe"
  Delete "$INSTDIR\desinstalar.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\GearFree"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "GearFree"
SectionEnd
