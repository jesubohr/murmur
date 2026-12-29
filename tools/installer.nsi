Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Murmur"
Name "Murmur"
OutFile "${OUTPUT}\Murmur_${VERSION}_x64-setup.exe"
InstallDir "$LOCALAPPDATA\Murmur"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define MUI_ICON "..\desktop\icons\icon.ico"
!define MUI_UNICON "${MUI_ICON}"
WindowIcon on
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
    ${IfNot} ${RunningX64}
        MessageBox MB_OK "Murmur requires 64-bit Windows."
        Abort
    ${EndIf}
    SetShellVarContext current
    StrCpy $0 $INSTDIR 1
    StrCmp $0 '$\"' 0 +2
    StrCpy $INSTDIR $INSTDIR -1 1
FunctionEnd

; Older versions start the app if --quit finds no running instance.
!macro RequireClosed
    retry:
    IfFileExists "$INSTDIR\murmur.exe" 0 closed
    ClearErrors
    FileOpen $0 "$INSTDIR\murmur.exe" a
    IfErrors locked
    FileClose $0
    Goto closed
    locked:
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Quit Murmur from the system tray, then choose Retry." /SD IDCANCEL IDRETRY retry
    Abort
    closed:
!macroend

Section "Murmur"
    !insertmacro RequireClosed
    SetOutPath "$INSTDIR"
    File "${RELEASE}\murmur.exe"
    File "${RELEASE}\DirectML.dll"
    SetOutPath "$INSTDIR\llama"
    File /r "..\desktop\resources\llama\*"
    SetOutPath "$INSTDIR\eloq"
    File /r /x __pycache__ /x *.pyc "..\desktop\resources\eloq\*"
    SetOutPath "$INSTDIR\transcribe"
    File /r "..\desktop\resources\transcribe\*"
    SetOutPath "$INSTDIR\kirinki"
    File /r "..\desktop\resources\kirinki\*"
    SetOutPath "$INSTDIR\licenses"
    File /oname=Murmur.txt "..\LICENSE"
    File /oname=Rune-UI.txt "..\desktop\src\ui\LICENSE"
    File "..\desktop\src\ui\LICENSE-RUNE.txt"
    File "..\desktop\src\ui\LICENSE-LUCIDE.txt"
    File /oname=DM-Sans.txt "..\desktop\src\ui\font_dm_sans\OFL.txt"
    File /oname=Geist-Mono.txt "..\desktop\src\ui\font_geist_mono\OFL.txt"
    File /oname=Inter.txt "..\desktop\src\ui\font_inter\OFL.txt"
    SetOutPath "$INSTDIR"
    WriteUninstaller "$INSTDIR\uninstall.exe"
    CreateShortcut "$SMPROGRAMS\Murmur.lnk" "$INSTDIR\murmur.exe" "" "$INSTDIR\murmur.exe" 0
    System::Call 'shell32::SHChangeNotify(i 0x2000, i 0x5, w "$INSTDIR\murmur.exe", p 0)'
    System::Call 'shell32::SHChangeNotify(i 0x2000, i 0x5, w "$SMPROGRAMS\Murmur.lnk", p 0)'
    WriteRegStr HKCU "${UNINSTALL_KEY}" "MainBinaryName" "murmur.exe"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "Murmur"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Murmur"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\murmur.exe"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '$\"$INSTDIR\uninstall.exe$\"'
    WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '$\"$INSTDIR\uninstall.exe$\" /S'
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
    SetShellVarContext current
    !insertmacro RequireClosed
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Murmur"
    Delete "$SMPROGRAMS\Murmur.lnk"
    Delete "$INSTDIR\murmur.exe"
    Delete "$INSTDIR\DirectML.dll"
    RMDir /r "$INSTDIR\llama"
    RMDir /r "$INSTDIR\eloq"
    RMDir /r "$INSTDIR\transcribe"
    RMDir /r "$INSTDIR\kirinki"
    RMDir /r "$INSTDIR\licenses"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"
    DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
