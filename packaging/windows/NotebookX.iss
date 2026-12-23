#define AppName "NotebookX"
#ifndef AppVersion
  #define AppVersion "0.3.0"
#endif
#define AppPublisher "NotebookX Contributors"
#define AppExeName "NotebookX.exe"

[Setup]
AppId={{D4C12A93-4E2E-4E82-9A70-7AB7D4E3F030}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL=https://github.com/rahul-0407/NotebookX
LicenseFile=LICENSE
DefaultDirName={localappdata}\Programs\NotebookX
DefaultGroupName=NotebookX
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=NotebookX-Setup-x64
SetupIconFile=packaging\windows\NotebookX.ico
UninstallDisplayIcon={app}\NotebookX.exe
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableProgramGroupPage=yes
CloseApplications=yes
RestartApplications=no

[Tasks]
Name: "desktopicon"; Description: "Create a Desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
Source: "package\windows-package\NotebookX.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "package\windows-package\NotebookX.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "package\windows-package\setup-python.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "package\windows-package\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\NotebookX"; Filename: "{app}\NotebookX.exe"; WorkingDir: "{app}"; IconFilename: "{app}\NotebookX.ico"
Name: "{autoprograms}\NotebookX\Set up Python for NotebookX"; Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\setup-python.ps1"""; WorkingDir: "{app}"; IconFilename: "{app}\NotebookX.ico"
Name: "{autodesktop}\NotebookX"; Filename: "{app}\NotebookX.exe"; WorkingDir: "{app}"; IconFilename: "{app}\NotebookX.ico"; Tasks: desktopicon

[Registry]
; Register an Open With ProgID without changing the user's current default app.
Root: HKCU; Subkey: "Software\Classes\NotebookX.ipynb"; ValueType: string; ValueName: ""; ValueData: "Jupyter Notebook (NotebookX)"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\NotebookX.ipynb\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\NotebookX.exe,0"
Root: HKCU; Subkey: "Software\Classes\NotebookX.ipynb\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\NotebookX.exe"" ""%1"""
Root: HKCU; Subkey: "Software\Classes\.ipynb\OpenWithProgids"; ValueType: string; ValueName: "NotebookX.ipynb"; ValueData: ""; Flags: uninsdeletevalue

[Run]
Filename: "{app}\NotebookX.exe"; Description: "Launch NotebookX"; Flags: postinstall nowait skipifsilent
