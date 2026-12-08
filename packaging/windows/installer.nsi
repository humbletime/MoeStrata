Unicode true
!include "MUI2.nsh"

!ifndef SRC
  !error "需要 -DSRC=<win-unpacked 目录>"
!endif
!ifndef ICON
  !define ICON "icon.ico"
!endif
!ifndef LICENSEFILE
  !define LICENSEFILE "..\..\LICENSE"
!endif
!ifndef OUTFILE
  !define OUTFILE "MoeStrata-0.1.0-win-x64-setup.exe"
!endif

Name "MoeStrata"
BrandingText "MoeStrata 0.1.0"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\MoeStrata"
InstallDirRegKey HKCU "Software\MoeStrata" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

VIProductVersion "0.1.0.0"
VIAddVersionKey "ProductName" "MoeStrata"
VIAddVersionKey "ProductVersion" "0.1.0"
VIAddVersionKey "FileVersion" "0.1.0.0"
VIAddVersionKey "FileDescription" "MoeStrata 本地大模型部署与对话"
VIAddVersionKey "LegalCopyright" "MIT License"

!define MUI_ABORTWARNING
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\MoeStrata.exe"
!define MUI_FINISHPAGE_RUN_TEXT "启动 MoeStrata"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${LICENSEFILE}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"

Section "MoeStrata" SecMain
  SectionIn RO
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File /r "${SRC}\*.*"
  File "${ICON}"
  CreateDirectory "$INSTDIR\models"

  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortCut "$DESKTOP\MoeStrata.lnk" "$INSTDIR\MoeStrata.exe" "" "$INSTDIR\icon.ico" 0
  CreateDirectory "$SMPROGRAMS\MoeStrata"
  CreateShortCut "$SMPROGRAMS\MoeStrata\MoeStrata.lnk" "$INSTDIR\MoeStrata.exe" "" "$INSTDIR\icon.ico" 0
  CreateShortCut "$SMPROGRAMS\MoeStrata\卸载 MoeStrata.lnk" "$INSTDIR\Uninstall.exe"

  WriteRegStr HKCU "Software\MoeStrata" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoeStrata" "DisplayName" "MoeStrata"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoeStrata" "DisplayVersion" "0.1.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoeStrata" "Publisher" "MoeStrata contributors"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoeStrata" "DisplayIcon" "$INSTDIR\icon.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoeStrata" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoeStrata" "InstallLocation" "$INSTDIR"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoeStrata" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoeStrata" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$DESKTOP\MoeStrata.lnk"
  RMDir /r "$SMPROGRAMS\MoeStrata"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoeStrata"
  DeleteRegKey HKCU "Software\MoeStrata"

  RMDir /r "$INSTDIR\resources"
  RMDir /r "$INSTDIR\locales"
  Delete "$INSTDIR\*.*"
  Delete "$INSTDIR\icon.ico"
  RMDir "$INSTDIR"
SectionEnd
