; Instalador do Perin 2.5, antes GearFree e MouseFree.
;
; Pergunta o escopo nos três idiomas: só para o usuário atual
; ou para todos os usuários do computador. A escolha vale de
; verdade para pasta, atalhos, autostart, desinstalador e
; atualização:
; - usuário atual: %LOCALAPPDATA%\Perin, atalhos do usuário,
;   desinstalador e identidade no HKCU, sem administrador;
; - todos os usuários: Program Files, atalhos públicos,
;   desinstalador e identidade no HKLM, pedindo administrador
;   só quando esse escopo é escolhido.
; Atualização dentro do app abre este instalador com
; /CurrentUser ou /AllUsers, o escopo já instalado, e a
; pergunta some: atualizar nunca troca de escopo em silêncio
; nem duplica a instalação. Trocar de escopo na mão remove a
; instalação do outro escopo. Instalação da Microsoft Store é
; outro caminho, com identidade de pacote, e o app não baixa
; este instalador por cima dela.
;
; Limpa o legado dos nomes antigos e registra a identidade
; própria do app para a notificação de bateria baixa sair como
; Perin, com ícone, nunca como Windows PowerShell.

Unicode True
Name "Perin"
OutFile "..\dist\Perin-2.7.0-instalador.exe"
InstallDir "$LOCALAPPDATA\Perin"
; Começa sem administrador: só eleva se o escopo escolhido
; for todos os usuários. Elevar sempre gravaria o escopo do
; usuário atual no perfil do administrador errado.
RequestExecutionLevel user
Icon "..\assets\icon.ico"
UninstallIcon "..\assets\icon.ico"
VIProductVersion "2.7.0.0"
VIAddVersionKey "ProductName" "Perin"
VIAddVersionKey "FileDescription" "Instalador do Perin, configurador de periféricos no PC"
VIAddVersionKey "CompanyName" "Harley Nascimento"
VIAddVersionKey "FileVersion" "2.7.0.0"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 Harley Nascimento"
VIAddVersionKey "OriginalFilename" "Perin-2.7.0-instalador.exe"

; Identidade do app nas notificações e na barra de tarefas.
; O programa precisa enviar o toast com este mesmo AUMID.
!define AUMID "HarleyNascimento.Perin"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Perin"
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define APPROVED_KEY "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"

Var Escopo
Var EscopoForcado
Var DirForcado
Var DirEscolhido
Var AdminAtual
Var DirUsuario
Var DirTodos
Var ExisteUsuario
Var ExisteTodos
Var RunUsuarioExistia
Var RunTodosExistia
Var AprovadoUsuarioExistia
Var AprovadoTodosExistia
Var Minimizado
Var DesktopUsuario
Var StartMenuUsuario
Var RadioUsuario
Var RadioTodos
Var DialogoEscopo

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "nsDialogs.nsh"

Page custom EscopoPageCreate EscopoPageLeave
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE DiretorioLeave
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"

; Textos da pergunta de escopo nos três idiomas.
LangString EscopoTitulo ${LANG_PORTUGUESEBR} "Para quem instalar?"
LangString EscopoTitulo ${LANG_ENGLISH} "Who is this install for?"
LangString EscopoTitulo ${LANG_SPANISH} "¿Para quién instalar?"
LangString EscopoSubtitulo ${LANG_PORTUGUESEBR} "Escolha se o Perin fica só para você ou para todos os usuários deste computador."
LangString EscopoSubtitulo ${LANG_ENGLISH} "Choose whether Perin is only for you or for all users of this computer."
LangString EscopoSubtitulo ${LANG_SPANISH} "Elige si Perin queda solo para ti o para todos los usuarios de este ordenador."
LangString EscopoTexto ${LANG_PORTUGUESEBR} "A escolha vale para a pasta, os atalhos, o início com o Windows, o desinstalador e as atualizações. Atualizar depois mantém o mesmo escopo, sem duplicar a instalação."
LangString EscopoTexto ${LANG_ENGLISH} "The choice applies to the folder, shortcuts, starting with Windows, the uninstaller and updates. Updating later keeps the same scope, without duplicating the installation."
LangString EscopoTexto ${LANG_SPANISH} "La elección vale para la carpeta, los accesos directos, el inicio con Windows, el desinstalador y las actualizaciones. Actualizar después mantiene el mismo ámbito, sin duplicar la instalación."
LangString EscopoUsuario ${LANG_PORTUGUESEBR} "Só para o usuário atual (sem administrador)"
LangString EscopoUsuario ${LANG_ENGLISH} "Only for the current user (no administrator)"
LangString EscopoUsuario ${LANG_SPANISH} "Solo para el usuario actual (sin administrador)"
LangString EscopoTodos ${LANG_PORTUGUESEBR} "Para todos os usuários (pode pedir administrador)"
LangString EscopoTodos ${LANG_ENGLISH} "For all users (may ask for administrator)"
LangString EscopoTodos ${LANG_SPANISH} "Para todos los usuarios (puede pedir administrador)"
LangString EscopoAmbos ${LANG_PORTUGUESEBR} "Achei o Perin nos dois escopos. O escolhido fica e o outro é removido, para não duplicar."
LangString EscopoAmbos ${LANG_ENGLISH} "I found Perin in both scopes. The chosen one stays and the other is removed, so it is not duplicated."
LangString EscopoAmbos ${LANG_SPANISH} "Encontré Perin en los dos ámbitos. El elegido queda y el otro se elimina, para no duplicar."
LangString EscopoElevacaoErro ${LANG_PORTUGUESEBR} "Não consegui abrir o instalador como administrador. Nada foi instalado; tente de novo ou escolha só para o usuário atual."
LangString EscopoElevacaoErro ${LANG_ENGLISH} "I could not open the installer as administrator. Nothing was installed; try again or choose only for the current user."
LangString EscopoElevacaoErro ${LANG_SPANISH} "No pude abrir el instalador como administrador. No se instaló nada; inténtalo de nuevo o elige solo para el usuario actual."
LangString EscopoPastaErro ${LANG_PORTUGUESEBR} "Essa pasta não combina com o escopo escolhido. Só para o usuário atual não vai em Program Files, e para todos os usuários não vai na pasta do seu usuário. Escolha outra pasta."
LangString EscopoPastaErro ${LANG_ENGLISH} "That folder does not match the chosen scope. Only for the current user does not go in Program Files, and for all users does not go in your user folder. Choose another folder."
LangString EscopoPastaErro ${LANG_SPANISH} "Esa carpeta no combina con el ámbito elegido. Solo para el usuario actual no va en Program Files, y para todos los usuarios no va en la carpeta de tu usuario. Elige otra carpeta."
LangString EscopoRemoverErro ${LANG_PORTUGUESEBR} "Não consegui remover a instalação de todos os usuários para trocar de escopo. Nada foi duplicado; tente de novo ou desinstale aquela primeiro."
LangString EscopoRemoverErro ${LANG_ENGLISH} "I could not remove the all-users installation to switch scope. Nothing was duplicated; try again or uninstall that one first."
LangString EscopoRemoverErro ${LANG_SPANISH} "No pude eliminar la instalación de todos los usuarios para cambiar de ámbito. No se duplicó nada; inténtalo de nuevo o desinstala aquella primero."

; Administrador de verdade no token atual, não só membro do
; grupo: usuário administrador sem elevar não escreve em
; Program Files nem no HKLM.
Function AtualizarAdmin
  System::Call "shell32::IsUserAnAdmin() i .r9"
  StrCpy $AdminAtual $r9
FunctionEnd

; Texto começa com o prefixo, sem diferenciar maiúsculas.
; Devolve 1 ou 0 em $0.
Function ComecaCom
  ; $1 texto, $2 prefixo, vindos de quem chama
  StrLen $3 $2
  StrCpy $4 $1 $3
  StrCmp $4 $2 0 +3
    StrCpy $0 1
    Return
  StrCpy $0 0
FunctionEnd

; Instalações existentes nos dois escopos e autostart que já
; existia, para preselecionar o escopo, reaproveitar a pasta e
; não perder o início com o Windows na troca de escopo.
Function DetectarExistentes
  ReadRegStr $DirUsuario HKCU "${UNINSTALL_KEY}" "InstallLocation"
  ${If} $DirUsuario == ""
    ; Instalador antigo de 32 bits gravava na vista WOW6432Node.
    SetRegView 32
    ReadRegStr $DirUsuario HKCU "${UNINSTALL_KEY}" "InstallLocation"
    SetRegView 64
  ${EndIf}
  ReadRegStr $DirTodos HKLM "${UNINSTALL_KEY}" "InstallLocation"
  StrCpy $ExisteUsuario 0
  StrCpy $ExisteTodos 0
  ${If} $DirUsuario != ""
    StrCpy $ExisteUsuario 1
  ${EndIf}
  ${If} $DirTodos != ""
    StrCpy $ExisteTodos 1
  ${EndIf}
  StrCpy $RunUsuarioExistia 0
  ReadRegStr $0 HKCU "${RUN_KEY}" "Perin"
  ReadRegStr $1 HKCU "${RUN_KEY}" "GearFree"
  ReadRegStr $2 HKCU "${RUN_KEY}" "MouseFree"
  ${If} $0 != ""
  ${OrIf} $1 != ""
  ${OrIf} $2 != ""
    StrCpy $RunUsuarioExistia 1
  ${EndIf}
  ; Aprovado existente é preservado: desativado pelo usuário
  ; no Gerenciador de Tarefas não volta a ligado na instalação.
  StrCpy $AprovadoUsuarioExistia 0
  ReadRegStr $0 HKCU "${APPROVED_KEY}" "Perin"
  ${If} $0 != ""
    StrCpy $AprovadoUsuarioExistia 1
  ${EndIf}
  StrCpy $AprovadoTodosExistia 0
  ReadRegStr $0 HKLM "${APPROVED_KEY}" "Perin"
  ${If} $0 != ""
    StrCpy $AprovadoTodosExistia 1
  ${EndIf}
  StrCpy $RunTodosExistia 0
  ReadRegStr $0 HKLM "${RUN_KEY}" "Perin"
  ReadRegStr $1 HKLM "${RUN_KEY}" "GearFree"
  ReadRegStr $2 HKLM "${RUN_KEY}" "MouseFree"
  ${If} $0 != ""
  ${OrIf} $1 != ""
  ${OrIf} $2 != ""
    StrCpy $RunTodosExistia 1
  ${EndIf}
FunctionEnd

; Aplica o escopo: contexto de atalhos e registro, e pasta
; padrão do escopo ou a pasta já instalada nele.
Function AplicarEscopo
  ${If} $Escopo == "AllUsers"
    SetShellVarContext all
    ${If} $DirForcado == 0
    ${AndIf} $DirEscolhido == 0
      ${If} $DirTodos != ""
        StrCpy $INSTDIR $DirTodos
      ${Else}
        StrCpy $INSTDIR "$PROGRAMFILES64\Perin"
      ${EndIf}
    ${EndIf}
  ${Else}
    StrCpy $Escopo "CurrentUser"
    SetShellVarContext current
    ${If} $DirForcado == 0
    ${AndIf} $DirEscolhido == 0
      ${If} $DirUsuario != ""
        StrCpy $INSTDIR $DirUsuario
      ${Else}
        StrCpy $INSTDIR "$LOCALAPPDATA\Perin"
      ${EndIf}
    ${EndIf}
  ${EndIf}
FunctionEnd

; Reabre este instalador elevado já no escopo de todos,
; levando a pasta e os atalhos do usuário atual para a limpeza
; do outro escopo não depender do perfil do administrador.
; Se elevar, este processo encerra; se o usuário cancelar o
; pedido de administrador, devolve erro em $0 e nada instala.
Function RelancarElevadoTodos
  StrCpy $5 "/AllUsers /LANG=$LANGUAGE"
  ${If} $DirUsuario != ""
    StrCpy $5 '$5 /PERINUSERDIR="$DirUsuario"'
  ${EndIf}
  ${If} $DesktopUsuario != ""
    StrCpy $5 '$5 /PERINDESKTOP="$DesktopUsuario"'
  ${EndIf}
  ${If} $StartMenuUsuario != ""
    StrCpy $5 '$5 /PERINSTARTMENU="$StartMenuUsuario"'
  ${EndIf}
  ${If} $RunUsuarioExistia == 1
    StrCpy $5 "$5 /PERINRUNUSER=1"
  ${EndIf}
  ${If} $AprovadoUsuarioExistia == 1
    StrCpy $5 "$5 /PERINAPROVADOUSER=1"
  ${EndIf}
  ${If} $Minimizado == 1
    StrCpy $5 "$5 /PERINMINIMIZED=1"
  ${EndIf}
  IfSilent 0 +2
    StrCpy $5 "$5 /S"
  ClearErrors
  ExecShell "runas" "$EXEPATH" "$5"
  IfErrors 0 +3
    StrCpy $0 1
    Return
  Quit
FunctionEnd

Function .onInit
  ; Vista de 64 bits sempre: o app é 64 bits e lê o registro
  ; nativo; sem isto o desinstalador caía na WOW6432Node.
  SetRegView 64
  Call AtualizarAdmin
  ${GetParameters} $R0
  ; Modo ajudante elevado: só remove a instalação de todos os
  ; usuários, para a troca para o escopo do usuário atual não
  ; duplicar. Sem interface, com código de saída.
  ${GetOptions} $R0 "/RemoveAllUsers" $R1
  IfErrors 0 ajudante_todos
  Goto sem_ajudante
  ajudante_todos:
    ${If} $AdminAtual != 1
      SetErrorLevel 1
      Quit
    ${EndIf}
    Call DetectarExistentes
    Call RemoverInstalacaoTodos
    SetErrorLevel 0
    Quit
  sem_ajudante:
  ClearErrors
  !insertmacro MUI_LANGDLL_DISPLAY
  ; Atalhos do usuário atual antes de qualquer contexto, para
  ; a limpeza do outro escopo achar os lugares certos.
  SetShellVarContext current
  StrCpy $DesktopUsuario $DESKTOP
  StrCpy $StartMenuUsuario $SMPROGRAMS
  Call DetectarExistentes
  StrCpy $EscopoForcado 0
  StrCpy $DirForcado 0
  StrCpy $DirEscolhido 0
  ${GetOptions} $R0 "/D=" $R1
  IfErrors +2 0
    StrCpy $DirForcado 1
  ClearErrors
  ${GetOptions} $R0 "/PERINUSERDIR=" $R1
  IfErrors +3 0
    StrCpy $DirUsuario $R1
    StrCpy $ExisteUsuario 1
  ClearErrors
  ${GetOptions} $R0 "/PERINDESKTOP=" $R1
  IfErrors +2 0
    StrCpy $DesktopUsuario $R1
  ClearErrors
  ${GetOptions} $R0 "/PERINSTARTMENU=" $R1
  IfErrors +2 0
    StrCpy $StartMenuUsuario $R1
  ClearErrors
  ${GetOptions} $R0 "/PERINRUNUSER=" $R1
  IfErrors +2 0
    StrCpy $RunUsuarioExistia 1
  ClearErrors
  ${GetOptions} $R0 "/PERINAPROVADOUSER=" $R1
  IfErrors +2 0
    StrCpy $AprovadoUsuarioExistia 1
  ClearErrors
  ; Atualização vinda da bandeja: relançar minimizado no fim,
  ; nos dois escopos. Instalação manual sem a flag abre a
  ; janela no fim, como sempre.
  StrCpy $Minimizado 0
  ${GetOptions} $R0 "/PERINMINIMIZED=" $R1
  IfErrors +2 0
    StrCpy $Minimizado 1
  ClearErrors
  ; Escopo padrão: o já instalado, para atualizar não trocar
  ; de escopo; sem instalação, só usuário atual.
  StrCpy $Escopo "CurrentUser"
  ${If} $ExisteTodos == 1
  ${AndIf} $ExisteUsuario == 0
    StrCpy $Escopo "AllUsers"
  ${EndIf}
  ${If} $ExisteTodos == 1
  ${AndIf} $ExisteUsuario == 1
    StrCpy $Escopo "AllUsers"
  ${EndIf}
  ; Argumento do app na atualização fixa o escopo e pula a
  ; pergunta, respeitando o instalado.
  ${GetOptions} $R0 "/CurrentUser" $R1
  IfErrors +3 0
    StrCpy $Escopo "CurrentUser"
    StrCpy $EscopoForcado 1
  ClearErrors
  ${GetOptions} $R0 "/AllUsers" $R1
  IfErrors +3 0
    StrCpy $Escopo "AllUsers"
    StrCpy $EscopoForcado 1
  ClearErrors
  Call AplicarEscopo
  ; Todos os usuários sem administrador eleva já, inclusive
  ; na atualização vinda do app e no modo silencioso.
  ${If} $Escopo == "AllUsers"
  ${AndIf} $AdminAtual != 1
    Call RelancarElevadoTodos
    MessageBox MB_OK|MB_ICONSTOP "$(EscopoElevacaoErro)" /SD IDOK
    Quit
  ${EndIf}
FunctionEnd

; Pergunta de escopo, pulada quando o escopo veio fixo da
; atualização ou do relançamento elevado.
Function EscopoPageCreate
  ${If} $EscopoForcado == 1
    Abort
  ${EndIf}
  !insertmacro MUI_HEADER_TEXT "$(EscopoTitulo)" "$(EscopoSubtitulo)"
  nsDialogs::Create 1018
  Pop $DialogoEscopo
  ${NSD_CreateLabel} 0 0 100% 42u "$(EscopoTexto)"
  Pop $0
  ${NSD_CreateRadioButton} 10u 50u -10u 14u "$(EscopoUsuario)"
  Pop $RadioUsuario
  ${NSD_CreateRadioButton} 10u 70u -10u 14u "$(EscopoTodos)"
  Pop $RadioTodos
  ${If} $Escopo == "AllUsers"
    ${NSD_SetState} $RadioTodos ${BST_CHECKED}
  ${Else}
    ${NSD_SetState} $RadioUsuario ${BST_CHECKED}
  ${EndIf}
  ${If} $ExisteUsuario == 1
  ${AndIf} $ExisteTodos == 1
    ${NSD_CreateLabel} 0 94u 100% 24u "$(EscopoAmbos)"
    Pop $0
  ${EndIf}
  nsDialogs::Show
FunctionEnd

Function EscopoPageLeave
  ${NSD_GetState} $RadioTodos $0
  ${If} $0 == ${BST_CHECKED}
    StrCpy $Escopo "AllUsers"
    ${If} $AdminAtual != 1
      Call RelancarElevadoTodos
      MessageBox MB_OK|MB_ICONSTOP "$(EscopoElevacaoErro)"
      Abort
    ${EndIf}
  ${Else}
    StrCpy $Escopo "CurrentUser"
  ${EndIf}
  Call AplicarEscopo
FunctionEnd

; Pasta precisa combinar com o escopo escolhido na mão. Na
; atualização de escopo fixo a pasta já instalada manda.
Function DiretorioLeave
  StrCpy $DirEscolhido 1
  ${If} $EscopoForcado == 1
    Return
  ${EndIf}
  ${If} $Escopo == "CurrentUser"
    StrCpy $1 $INSTDIR
    StrCpy $2 $PROGRAMFILES64
    Call ComecaCom
    ${If} $0 == 1
      MessageBox MB_OK|MB_ICONSTOP "$(EscopoPastaErro)"
      Abort
    ${EndIf}
    StrCpy $1 $INSTDIR
    StrCpy $2 $PROGRAMFILES
    Call ComecaCom
    ${If} $0 == 1
      MessageBox MB_OK|MB_ICONSTOP "$(EscopoPastaErro)"
      Abort
    ${EndIf}
  ${Else}
    StrCpy $1 $INSTDIR
    StrCpy $2 $LOCALAPPDATA
    Call ComecaCom
    ${If} $0 == 1
      MessageBox MB_OK|MB_ICONSTOP "$(EscopoPastaErro)"
      Abort
    ${EndIf}
  ${EndIf}
FunctionEnd

; Atalhos do Perin num contexto, para criar e para limpar o
; outro escopo sem deixar atalho órfão.
!macro ApagarAtalhosPerin DESKTOP_DIR STARTMENU_DIR
  Delete "${DESKTOP_DIR}\Perin.lnk"
  Delete "${STARTMENU_DIR}\Perin\Perin.lnk"
  Delete "${STARTMENU_DIR}\Perin\Periféricos, mouse, teclado e bateria (Perin).lnk"
  Delete "${STARTMENU_DIR}\Perin\Peripherals, mouse, keyboard and battery (Perin).lnk"
  Delete "${STARTMENU_DIR}\Perin\Periféricos, ratón, teclado y batería (Perin).lnk"
  RMDir "${STARTMENU_DIR}\Perin"
!macroend

; Remove a instalação só do usuário atual ao trocar para
; todos: atalhos, desinstalador, identidade e arquivos dela.
; A pasta nova, se for a mesma, fica para ser sobrescrita.
Function RemoverInstalacaoUsuario
  ${If} $ExisteUsuario != 1
    Return
  ${EndIf}
  !insertmacro ApagarAtalhosPerin "$DesktopUsuario" "$StartMenuUsuario"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  SetRegView 32
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  SetRegView 64
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\${AUMID}"
  ${If} $DirUsuario != ""
  ${AndIf} $DirUsuario != $INSTDIR
    Delete "$DirUsuario\Perin.exe"
    Delete "$DirUsuario\Perin.ico"
    Delete "$DirUsuario\desinstalar.exe"
    RMDir "$DirUsuario"
  ${EndIf}
  StrCpy $ExisteUsuario 0
FunctionEnd

; Remove a instalação de todos os usuários ao trocar para só
; o usuário atual. Roda elevado, direto ou pelo ajudante.
Function RemoverInstalacaoTodos
  ${If} $ExisteTodos != 1
    Return
  ${EndIf}
  nsExec::Exec 'taskkill /IM Perin.exe /F'
  Pop $9
  Sleep 500
  SetShellVarContext all
  !insertmacro ApagarAtalhosPerin "$DESKTOP" "$SMPROGRAMS"
  DeleteRegKey HKLM "${UNINSTALL_KEY}"
  SetRegView 32
  DeleteRegKey HKLM "${UNINSTALL_KEY}"
  SetRegView 64
  DeleteRegKey HKLM "Software\Classes\AppUserModelId\${AUMID}"
  DeleteRegValue HKLM "${RUN_KEY}" "Perin"
  DeleteRegValue HKLM "${RUN_KEY}" "GearFree"
  DeleteRegValue HKLM "${RUN_KEY}" "MouseFree"
  ${If} $DirTodos != ""
  ${AndIf} $DirTodos != $INSTDIR
    Delete "$DirTodos\Perin.exe"
    Delete "$DirTodos\Perin.ico"
    Delete "$DirTodos\desinstalar.exe"
    RMDir "$DirTodos"
  ${EndIf}
  StrCpy $ExisteTodos 0
FunctionEnd

; Limpeza do legado MouseFree e GearFree e preservação do
; autostart no escopo escolhido. O autostart é preferência de
; cada usuário: quem já iniciava com o Windows continua
; iniciando, apontando para a pasta nova, na chave Run do
; usuário que instala. Entrada de todos os usuários que já
; existia no HKLM é atualizada no escopo de todos, e migra
; para o usuário ao trocar para só ele. A configuração em
; %APPDATA% não é tocada: quem migra o config antigo é o app.
Function LimparLegado
  DeleteRegValue HKCU "${RUN_KEY}" "GearFree"
  DeleteRegValue HKCU "${RUN_KEY}" "MouseFree"
  DeleteRegValue HKCU "${APPROVED_KEY}" "GearFree"
  DeleteRegValue HKCU "${APPROVED_KEY}" "MouseFree"
  ${If} $AdminAtual == 1
    DeleteRegValue HKLM "${RUN_KEY}" "GearFree"
    DeleteRegValue HKLM "${RUN_KEY}" "MouseFree"
  ${EndIf}
  ${If} $RunUsuarioExistia == 1
  ${OrIf} $RunTodosExistia == 1
    ; Fonte única por escopo, auditoria A: usuário atual só
    ; HKCU, todos só HKLM, nunca HKCU gravado em elevação com
    ; outro administrador. Aprovado existente é preservado,
    ; inclusive desativado pelo usuário; sem aprovado, grava
    ; ligado igual ao Gerenciador de Tarefas.
    ${If} $Escopo == "AllUsers"
      WriteRegStr HKLM "${RUN_KEY}" "Perin" '"$INSTDIR\Perin.exe" --minimized'
      ${If} $AprovadoTodosExistia == 0
        WriteRegBin HKLM "${APPROVED_KEY}" "Perin" 020000000000000000000000
      ${EndIf}
      ; A entrada HKCU do usuário original não é alcançável
      ; elevado com outro administrador; a autocura do app
      ; limpa a duplicidade na abertura seguinte, fonte única.
    ${Else}
      WriteRegStr HKCU "${RUN_KEY}" "Perin" '"$INSTDIR\Perin.exe" --minimized'
      ${If} $AprovadoUsuarioExistia == 0
        WriteRegBin HKCU "${APPROVED_KEY}" "Perin" 020000000000000000000000
      ${EndIf}
      ${If} $AdminAtual == 1
        DeleteRegValue HKLM "${RUN_KEY}" "Perin"
        DeleteRegValue HKLM "${APPROVED_KEY}" "Perin"
      ${EndIf}
    ${EndIf}
  ${EndIf}
  ; Atalhos e desinstaladores dos nomes antigos nos dois
  ; contextos que der para alcançar.
  SetShellVarContext current
  Delete "$DESKTOP\GearFree.lnk"
  Delete "$DESKTOP\MouseFree.lnk"
  Delete "$SMPROGRAMS\GearFree\GearFree.lnk"
  RMDir "$SMPROGRAMS\GearFree"
  Delete "$SMPROGRAMS\MouseFree\MouseFree.lnk"
  RMDir "$SMPROGRAMS\MouseFree"
  ${If} $AdminAtual == 1
    SetShellVarContext all
    Delete "$DESKTOP\GearFree.lnk"
    Delete "$DESKTOP\MouseFree.lnk"
    Delete "$SMPROGRAMS\GearFree\GearFree.lnk"
    RMDir "$SMPROGRAMS\GearFree"
    Delete "$SMPROGRAMS\MouseFree\MouseFree.lnk"
    RMDir "$SMPROGRAMS\MouseFree"
  ${EndIf}
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\GearFree"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MouseFree"
  SetRegView 32
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\GearFree"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MouseFree"
  SetRegView 64
  ${If} $AdminAtual == 1
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\GearFree"
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\MouseFree"
    SetRegView 32
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\GearFree"
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\MouseFree"
    SetRegView 64
  ${EndIf}
  ; Executável antigo na pasta padrão, só se não for a nova.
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
  Call AplicarEscopo
FunctionEnd

Section "Instalar"
  ; Fecha uma versão aberta, nova ou antiga, para trocar o arquivo.
  nsExec::Exec 'taskkill /IM Perin.exe /F'
  Pop $9
  nsExec::Exec 'taskkill /IM GearFree.exe /F'
  Pop $9
  nsExec::Exec 'taskkill /IM MouseFree.exe /F'
  Pop $9
  Sleep 500
  ; Sem duplicar: o outro escopo sai antes de instalar neste.
  ${If} $Escopo == "AllUsers"
    Call RemoverInstalacaoUsuario
  ${ElseIf} $ExisteTodos == 1
    ${If} $AdminAtual == 1
      Call RemoverInstalacaoTodos
    ${Else}
      ; Remover todos os usuários pede administrador uma vez,
      ; pelo ajudante deste mesmo instalador, esperando ele
      ; terminar. Cancelar não duplica nem instala por cima.
      nsExec::ExecToStack `powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -Command "exit (Start-Process -FilePath '$EXEPATH' -ArgumentList '/RemoveAllUsers' -Verb RunAs -Wait -PassThru).ExitCode"`
      Pop $0
      Pop $1
      ${If} $0 != 0
        MessageBox MB_OK|MB_ICONSTOP "$(EscopoRemoverErro)" /SD IDOK
        Abort
      ${EndIf}
      StrCpy $ExisteTodos 0
    ${EndIf}
  ${EndIf}
  Call LimparLegado
  Call AplicarEscopo
  SetOutPath "$INSTDIR"
  File "/oname=Perin.exe" "..\dist\Perin.exe"
  File "/oname=Perin.ico" "..\assets\icon.ico"
  ; Sem marca de download no executável instalado.
  Delete "$INSTDIR\Perin.exe:Zone.Identifier"
  ; Atalhos no contexto do escopo: usuário atual ou públicos.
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
  ; Segunda via da identidade no registro do escopo: HKCU só
  ; usuário atual, HKLM todos os usuários.
  WriteRegStr SHCTX "Software\Classes\AppUserModelId\${AUMID}" "DisplayName" "Perin"
  WriteRegStr SHCTX "Software\Classes\AppUserModelId\${AUMID}" "IconUri" "$INSTDIR\Perin.ico"
  WriteUninstaller "$INSTDIR\desinstalar.exe"
  WriteRegStr SHCTX "${UNINSTALL_KEY}" "DisplayName" "Perin"
  WriteRegStr SHCTX "${UNINSTALL_KEY}" "DisplayVersion" "2.7.0"
  WriteRegStr SHCTX "${UNINSTALL_KEY}" "Publisher" "Harley Nascimento"
  WriteRegStr SHCTX "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\Perin.ico"
  WriteRegStr SHCTX "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr SHCTX "${UNINSTALL_KEY}" "InstallScope" "$Escopo"
  WriteRegStr SHCTX "${UNINSTALL_KEY}" "InstallLanguage" "$LANGUAGE"
  WriteRegStr SHCTX "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\desinstalar.exe" /$Escopo'
  WriteRegStr SHCTX "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\desinstalar.exe" /S /$Escopo'
  WriteRegDWORD SHCTX "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD SHCTX "${UNINSTALL_KEY}" "NoRepair" 1
  ; Abrir no fim sem elevar junto: no escopo de todos o
  ; instalador está elevado e o app precisa nascer como o
  ; usuário da área de trabalho, pelo Explorer.
  ; Fim da instalação: atualização da bandeja e modo
  ; silencioso relançam minimizado nos dois escopos, para a
  ; bandeja continuar bandeja; instalação manual sem a flag
  ; abre a janela. No escopo de todos, pelo Explorer, para o
  ; app nascer como o usuário da área de trabalho e não
  ; elevado junto do instalador.
  ${If} $Minimizado == 1
    ${If} $Escopo == "AllUsers"
      Exec 'explorer.exe "$INSTDIR\Perin.exe" --minimized'
    ${Else}
      Exec '"$INSTDIR\Perin.exe" --minimized'
    ${EndIf}
  ${Else}
    IfSilent relancar_minimizado 0
      ${If} $Escopo == "AllUsers"
        Exec 'explorer.exe "$INSTDIR\Perin.exe"'
      ${Else}
        Exec '"$INSTDIR\Perin.exe"'
      ${EndIf}
      Goto fim_instalar
    relancar_minimizado:
      ${If} $Escopo == "AllUsers"
        Exec 'explorer.exe "$INSTDIR\Perin.exe" --minimized'
      ${Else}
        Exec '"$INSTDIR\Perin.exe" --minimized'
      ${EndIf}
  ${EndIf}
  fim_instalar:
SectionEnd

Function un.AtualizarAdmin
  System::Call "shell32::IsUserAnAdmin() i .r9"
  StrCpy $AdminAtual $r9
FunctionEnd

Function un.onInit
  SetRegView 64
  Call un.AtualizarAdmin
  ; Idioma da instalação, sem perguntar de novo ao desinstalar.
  ReadRegStr $LANGUAGE HKCU "${UNINSTALL_KEY}" "InstallLanguage"
  ${If} $LANGUAGE == ""
    ReadRegStr $LANGUAGE HKLM "${UNINSTALL_KEY}" "InstallLanguage"
  ${EndIf}
  ${GetParameters} $R0
  StrCpy $Escopo ""
  ${GetOptions} $R0 "/CurrentUser" $R1
  IfErrors +2 0
    StrCpy $Escopo "CurrentUser"
  ClearErrors
  ${GetOptions} $R0 "/AllUsers" $R1
  IfErrors +2 0
    StrCpy $Escopo "AllUsers"
  ClearErrors
  ${If} $Escopo == ""
    ; Sem argumento, o escopo é o da pasta deste desinstalador
    ; registrado no HKLM ou no HKCU, e por fim Program Files.
    ReadRegStr $0 HKLM "${UNINSTALL_KEY}" "InstallLocation"
    ReadRegStr $1 HKCU "${UNINSTALL_KEY}" "InstallLocation"
    ${If} $0 == $INSTDIR
      StrCpy $Escopo "AllUsers"
    ${ElseIf} $1 == $INSTDIR
      StrCpy $Escopo "CurrentUser"
    ${Else}
      StrCpy $Escopo "CurrentUser"
      StrCpy $1 $INSTDIR
      StrCpy $2 $PROGRAMFILES64
      ; ComecaCom é função do instalador; aqui o prefixo é
      ; conferido direto para o desinstalador se bastar.
      StrLen $3 $2
      StrCpy $4 $1 $3
      StrCmp $4 $2 0 +2
        StrCpy $Escopo "AllUsers"
    ${EndIf}
  ${EndIf}
  ${If} $Escopo == "AllUsers"
    SetShellVarContext all
    ${If} $AdminAtual != 1
      ; Desinstalar de todos os usuários eleva uma vez,
      ; mantendo a pasta instalada com _?=.
      StrCpy $5 "/AllUsers _?=$INSTDIR"
      IfSilent 0 +2
        StrCpy $5 "/S $5"
      ClearErrors
      ExecShell "runas" "$EXEPATH" "$5"
      IfErrors 0 +3
        MessageBox MB_OK|MB_ICONSTOP "$(EscopoElevacaoErro)" /SD IDOK
        Quit
      Quit
    ${EndIf}
  ${Else}
    StrCpy $Escopo "CurrentUser"
    SetShellVarContext current
  ${EndIf}
FunctionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /IM Perin.exe /F'
  Pop $9
  Sleep 500
  ; Só o escopo deste desinstalador: atalhos, arquivos,
  ; registro e autostart dele, sem tocar no outro escopo.
  !insertmacro ApagarAtalhosPerin "$DESKTOP" "$SMPROGRAMS"
  Delete "$INSTDIR\Perin.exe"
  Delete "$INSTDIR\Perin.ico"
  Delete "$INSTDIR\desinstalar.exe"
  RMDir "$INSTDIR"
  DeleteRegKey SHCTX "${UNINSTALL_KEY}"
  SetRegView 32
  DeleteRegKey SHCTX "${UNINSTALL_KEY}"
  SetRegView 64
  DeleteRegKey SHCTX "Software\Classes\AppUserModelId\${AUMID}"
  ${If} $Escopo == "AllUsers"
    DeleteRegValue HKLM "${RUN_KEY}" "Perin"
    ; Autostart do usuário que desinstala sai se apontava para
    ; esta pasta; apontando para outra instalação, fica.
    ReadRegStr $0 HKCU "${RUN_KEY}" "Perin"
    StrCpy $1 $0
    StrLen $3 $INSTDIR
    ; O comando começa com aspas e a pasta instalada.
    StrCpy $4 $1 $3 1
    StrCmp $4 $INSTDIR 0 +3
      DeleteRegValue HKCU "${RUN_KEY}" "Perin"
      DeleteRegValue HKCU "${APPROVED_KEY}" "Perin"
  ${Else}
    DeleteRegValue HKCU "${RUN_KEY}" "Perin"
    DeleteRegValue HKCU "${APPROVED_KEY}" "Perin"
  ${EndIf}
SectionEnd
