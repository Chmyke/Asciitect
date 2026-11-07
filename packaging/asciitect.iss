#ifndef AppVersion
  #error AppVersion is missing: build with packaging/build-installer.ps1
#endif
[Setup]
AppId={{8E78C804-0DA3-4825-955A-31A31D18B12E}
AppName=Asciitect
AppVersion={#AppVersion}
AppPublisher=Mickael Mancini
; Same wording as the version resource of the program itself (crates/asciitect_app/build.rs).
AppCopyright=Copyright (c) 2026 Mickael Mancini
; What Explorer shows for the setup file. ProductVersion and the copyright follow these.
VersionInfoVersion={#AppVersion}
VersionInfoProductName=Asciitect
VersionInfoCompany=Mickael Mancini
DefaultDirName={localappdata}\Programs\Asciitect
PrivilegesRequired=lowest
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
DisableReadyPage=yes
SetupIconFile=..\crates\asciitect_app\assets\asciitect.ico
UninstallDisplayIcon={app}\asciitect.exe
; Without it Windows lists "Asciitect version <number>" in Apps & features.
UninstallDisplayName=Asciitect
Compression=lzma2
SolidCompression=yes
OutputDir=out
OutputBaseFilename=Asciitect-Setup-{#AppVersion}
WizardStyle=modern
; No AppMutex: the program creates no mutex, so Setup would have nothing to look for. The
; [Code] section closes the running program itself, by its exact path. Restart Manager
; (CloseApplications) stays as a fallback.
; The language dialog opens on the language of Windows; the program speaks the one chosen.
ShowLanguageDialog=yes
LanguageDetectionMethod=uilanguage
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[CustomMessages]
english.LanguageCode=en
french.LanguageCode=fr
english.LaunchAsciitect=Launch Asciitect
french.LaunchAsciitect=Lancer Asciitect
english.DrawingType=Asciitect drawing
french.DrawingType=Dessin Asciitect
english.RemovedNotice=Asciitect is removed. Your drawings are untouched. Its settings, font library and backups stay in %APPDATA%\Asciitect: delete that folder to remove them.
french.RemovedNotice=Asciitect est désinstallé. Vos dessins sont intacts. Ses réglages, sa bibliothèque de polices et ses copies de secours restent dans %APPDATA%\Asciitect : supprimez ce dossier pour les effacer.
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
Root: HKCU; Subkey: "Software\Classes\Asciitect.Drawing"; ValueType: string; ValueName: ""; ValueData: "{cm:DrawingType}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Asciitect.Drawing\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\asciitect.exe,0"
Root: HKCU; Subkey: "Software\Classes\Asciitect.Drawing\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\asciitect.exe"" ""%1"""
[UninstallDelete]
; Written by [Code] after the files, so the uninstaller does not know it otherwise.
Type: files; Name: "{app}\language.txt"

[Run]
Filename: "{app}\asciitect.exe"; Description: "{cm:LaunchAsciitect}"; Flags: nowait postinstall skipifsilent
[Code]
function GetTickCount: Cardinal;
  external 'GetTickCount@kernel32.dll stdcall';

{ Lists the ids of the asciitect.exe processes whose image is exactly the installed program.
  The full path keeps a development build running from another folder out of reach. }
procedure FindRunning(Pids: TStringList);
var
  Locator, Service, Items, Item: Variant;
  I: Integer;
begin
  Pids.Clear;
  Locator := CreateOleObject('WbemScripting.SWbemLocator');
  Service := Locator.ConnectServer('.', 'root\CIMV2');
  Items := Service.ExecQuery('SELECT ProcessId, ExecutablePath FROM Win32_Process WHERE Name = ''asciitect.exe''');
  for I := 0 to Items.Count - 1 do
  begin
    Item := Items.ItemIndex(I);
    if not VarIsNull(Item.ExecutablePath) then
      if CompareText(Item.ExecutablePath, ExpandConstant('{app}\asciitect.exe')) = 0 then
        Pids.Add(IntToStr(Item.ProcessId));
  end;
end;

{ Without /F, taskkill posts WM_CLOSE to the windows of the process: the program quits the
  way its close button makes it quit. /F ends the process at once. }
procedure KillEach(Pids: TStringList; Switches: String);
var
  I, Code: Integer;
begin
  for I := 0 to Pids.Count - 1 do
    Exec(ExpandConstant('{sys}\taskkill.exe'), Switches + '/PID ' + Pids[I], '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

{ Waits up to TimeoutMs, on the wall clock (each WMI query takes time itself). Pids ends up
  holding the processes that are still running. }
function WaitForExit(Pids: TStringList; TimeoutMs: Cardinal): Boolean;
var
  Start: Cardinal;
begin
  Start := GetTickCount;
  repeat
    FindRunning(Pids);
    Result := Pids.Count = 0;
    if not Result then
      Sleep(200);
  until Result or (GetTickCount - Start >= TimeoutMs);
end;

{ Closes the installed program before its files are replaced or removed: politely first,
  for 10 seconds, then by force. A failure here never blocks Setup; Restart Manager is next. }
procedure CloseRunningAsciitect;
var
  Pids: TStringList;
begin
  Pids := TStringList.Create;
  try
    try
      FindRunning(Pids);
      if Pids.Count > 0 then
      begin
        Log('Closing running Asciitect processes');
        KillEach(Pids, '');
        if not WaitForExit(Pids, 10000) then
        begin
          Log('Graceful close timed out; ending what is left');
          KillEach(Pids, '/F ');
          if not WaitForExit(Pids, 5000) then
            Log('Asciitect is still running');
        end;
      end;
    except
      Log('Could not close Asciitect: ' + GetExceptionMessage);
    end;
  finally
    Pids.Free;
  end;
end;

{ The program reads the language chosen here from language.txt beside it, at its first launch
  only: a language the person later picks in its Settings wins. }
procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    SaveStringToFile(ExpandConstant('{app}\language.txt'), CustomMessage('LanguageCode'), False);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  CloseRunningAsciitect;
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  CloseRunningAsciitect;
  Result := True;
end;

{ The program keeps its settings, font library and backups outside the install folder, and
  the uninstaller leaves them: say so, and say where they are. }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if (CurUninstallStep = usPostUninstall) and not UninstallSilent then
    MsgBox(CustomMessage('RemovedNotice'), mbInformation, MB_OK);
end;
