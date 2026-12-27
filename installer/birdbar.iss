; The setup of BirdBar, made with Inno Setup 6. Build the program first, then: installer\build.ps1
; For the current user only, so no administrator rights are needed.
#ifndef Exe
  #define Exe "..\target\release\birdbar.exe"
#endif
#define Version GetVersionNumbersString(Exe)
#define Short Copy(Version, 1, RPos(".", Version) - 1)

[Setup]
AppId={{6B0E6E0B-6C0C-4B7C-9A53-4D1B0B1DBA12}
AppName=BirdBar
AppVersion={#Short}
AppPublisher=BlackBird
AppPublisherURL=https://github.com/bbirdg/BirdBar
AppSupportURL=https://github.com/bbirdg/BirdBar/issues
VersionInfoVersion={#Version}
DefaultDirName={autopf}\BirdBar
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
OutputDir=..\target\setup
OutputBaseFilename=BirdBar-Setup-{#Short}
SetupIconFile=..\crates\shell\res\birdbar.ico
UninstallDisplayIcon={app}\birdbar.exe
UninstallDisplayName=BirdBar
WizardStyle=modern dynamic
Compression=lzma2
SolidCompression=yes
CloseApplications=no
; Protects setups with administrator rights. Everything started from here would inherit it, so the bar and all that is opened from it could not
; follow folder links (junctions) that were made without those rights.
RedirectionGuard=no
UsePreviousLanguage=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ar"; MessagesFile: "compiler:Languages\Arabic.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"

[CustomMessages]
en.Busy=BirdBar is still running. Close it (right-click the bar, Quit) and try again.
ar.Busy=ما زال BirdBar يعمل. أغلقه (انقر بالزر الأيمن على الشريط ثم إنهاء) وحاول من جديد.
pl.Busy=BirdBar nadal działa. Zamknij go (prawy przycisk na pasku, Zakończ) i spróbuj ponownie.
en.DropData=Delete your BirdBar settings, notes and clipboard list too?
ar.DropData=هل تريد أيضًا حذف إعدادات BirdBar وملاحظاتك وقائمة الحافظة؟
pl.DropData=Usunąć też ustawienia BirdBar, notatki i listę schowka?

en.Autostart=Start BirdBar with Windows
ar.Autostart=تشغيل BirdBar مع Windows
pl.Autostart=Uruchamiaj BirdBar razem z Windows

[Tasks]
; Asked once. Later it is a switch in the settings of the program, which a new version leaves as it is.
Name: autostart; Description: "{cm:Autostart}"; Check: Fresh

[Files]
Source: "{#Exe}"; DestDir: "{app}"; DestName: "birdbar.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\crates\shell\res\fonts\OFL-*.txt"; DestDir: "{app}\fonts"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\BirdBar"; Filename: "{app}\birdbar.exe"; WorkingDir: "{app}"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "BirdBar"; ValueData: """{app}\birdbar.exe"""; Tasks: autostart

[Run]
Filename: "{app}\birdbar.exe"; Description: "{cm:LaunchProgram,BirdBar}"; Flags: nowait postinstall skipifsilent

[Code]
var
  First, Begun: Boolean;

function Fresh(): Boolean;
begin
  Result := First;
end;

{ Started by the program itself, to bring a new version. }
function Updating(): Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

function InitializeSetup(): Boolean;
begin
  First := not RegKeyExists(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{6B0E6E0B-6C0C-4B7C-9A53-4D1B0B1DBA12}_is1');
  Result := True;
end;

{ A program that runs cannot be opened for writing. }
function Free(const Name: String): Boolean;
var
  F: TFileStream;
begin
  try
    F := TFileStream.Create(Name, fmOpenReadWrite or fmShareExclusive);
    F.Free;
    Result := True;
  except
    Result := False;
  end;
end;

{ Ask the running copy to leave. It gives the Windows taskbar back first, and so does its helper; both have the file open until then. }
function Closed(): Boolean;
var
  Exe: String;
  Code, I: Integer;
begin
  Exe := ExpandConstant('{app}\birdbar.exe');
  Result := True;
  if not FileExists(Exe) then
    Exit;
  { Not waiting for it: a damaged copy may never end. }
  Exec(Exe, '--quit', '', SW_HIDE, ewNoWait, Code);
  Sleep(300);
  for I := 1 to 150 do
  begin
    Result := Free(Exe);
    if Result then
      Exit;
    Sleep(200);
  end;
end;

{ The language chosen here is the one of the program, too. }
procedure CurStepChanged(Step: TSetupStep);
var
  Dir: String;
  Code: Integer;
begin
  { A copy that was only downloaded may run from elsewhere. The new one could not start next to it. }
  if (Step = ssPostInstall) and First then
    Exec(ExpandConstant('{app}\birdbar.exe'), '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Dir := ExpandConstant('{localappdata}\BirdBar');
  if (Step = ssPostInstall) and First and not FileExists(Dir + '\config.toml') and ForceDirectories(Dir) then
    SaveStringToFile(Dir + '\config.toml', '[general]' + #10 + 'language = "' + ActiveLanguage() + '"' + #10, False);
end;

{ Not as our child: a copy that was started by an older setup hands its restrictions on to the setup it starts, and so to the new copy. }
procedure StartBar(const Exe: String);
var
  Code, I: Integer;
begin
  if Exec(ExpandConstant('{win}\explorer.exe'), '"' + Exe + '"', '', SW_SHOWNORMAL, ewNoWait, Code) then
    for I := 1 to 50 do
    begin
      { The window of a running copy that hears about the system. }
      if FindWindowByClassName('BirdBarHost') <> 0 then
        Exit;
      Sleep(200);
    end;
  { No Explorer, no answer. }
  Exec(Exe, '', ExpandConstant('{app}'), SW_SHOWNORMAL, ewNoWait, Code);
end;

{ After an update the bar is back, with the new version or, if that did not work, with the old one. }
procedure DeinitializeSetup();
var
  Exe: String;
  I: Integer;
begin
  if not (Updating() and Begun) then
    Exit;
  Exe := ExpandConstant('{app}\birdbar.exe');
  { Whoever looks for viruses may be reading it. After a while it is started anyway: next to a running copy it does no harm. }
  for I := 1 to 50 do
  begin
    if Free(Exe) then
      Break;
    Sleep(200);
  end;
  StartBar(Exe);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Begun := True;
  if Closed() then
    Result := ''
  else
    Result := CustomMessage('Busy');
end;

function InitializeUninstall(): Boolean;
var
  Exe: String;
  Code, I: Integer;
begin
  Result := Closed();
  if Result then
  begin
    { If the program and its helper were both ended by force, nobody has given the Windows taskbar back yet. }
    Exe := ExpandConstant('{app}\birdbar.exe');
    if FileExists(Exe) and Exec(Exe, '--restore', '', SW_HIDE, ewNoWait, Code) then
      for I := 1 to 50 do
      begin
        Sleep(200);
        if Free(Exe) then
          Break;
      end;
  end;
  if not Result then
    SuppressibleMsgBox(CustomMessage('Busy'), mbError, MB_OK, IDOK);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if Step <> usPostUninstall then
    Exit;
  { Set by the program when "Start with Windows" is on. }
  RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'BirdBar');
  RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run', 'BirdBar');
  { Notes of the program to itself, and copies of what is elsewhere. }
  DeleteFile(ExpandConstant('{localappdata}\BirdBar\update.json'));
  DeleteFile(ExpandConstant('{localappdata}\BirdBar\crash.txt'));
  DelTree(ExpandConstant('{localappdata}\BirdBar\update'), True, True, True);
  DelTree(ExpandConstant('{localappdata}\BirdBar\calendars'), True, True, True);
  if DirExists(ExpandConstant('{localappdata}\BirdBar')) then
    if SuppressibleMsgBox(CustomMessage('DropData'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
      DelTree(ExpandConstant('{localappdata}\BirdBar'), True, True, True);
end;
