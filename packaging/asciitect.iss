#ifndef AppVersion
  #error AppVersion is missing: build with packaging/build-installer.ps1
#endif
[Setup]
AppId={{8E78C804-0DA3-4825-955A-31A31D18B12E}
AppName=Asciitect
AppVersion={#AppVersion}
AppPublisher=Mickael Mancini
DefaultDirName={localappdata}\Programs\Asciitect
PrivilegesRequired=lowest
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
DisableReadyPage=yes
SetupIconFile=..\crates\asciitect_app\assets\asciitect.ico
UninstallDisplayIcon={app}\asciitect.exe
Compression=lzma2
SolidCompression=yes
OutputDir=out
OutputBaseFilename=Asciitect-Setup-{#AppVersion}
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
[Files]
Source: "..\target\release\asciitect.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{autoprograms}\Asciitect"; Filename: "{app}\asciitect.exe"
Name: "{autodesktop}\Asciitect"; Filename: "{app}\asciitect.exe"
[Registry]
Root: HKCU; Subkey: "Software\Classes\.asciitect"; Flags: uninsdeletekeyifempty
Root: HKCU; Subkey: "Software\Classes\.asciitect\OpenWithProgids"; Flags: uninsdeletekeyifempty
Root: HKCU; Subkey: "Software\Classes\.asciitect"; ValueType: string; ValueName: ""; ValueData: "Asciitect.Drawing"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.asciitect\OpenWithProgids"; ValueType: string; ValueName: "Asciitect.Drawing"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\Asciitect.Drawing"; ValueType: string; ValueName: ""; ValueData: "Asciitect drawing"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Asciitect.Drawing\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\asciitect.exe,0"
Root: HKCU; Subkey: "Software\Classes\Asciitect.Drawing\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\asciitect.exe"" ""%1"""
[Run]
Filename: "{app}\asciitect.exe"; Description: "Launch Asciitect"; Flags: nowait postinstall skipifsilent
