; The Windows installer: iscc /DVersion=0.2.0 installer\chisel.iss, after `cargo build --release`.
; It installs for the current user only, so it never asks for an administrator.

#ifndef Version
  #error Pass the version: iscc /DVersion=0.2.0 installer\chisel.iss
#endif

[Setup]
AppId={{6E0B7C55-1D0A-4B0E-9C39-5B0B5E8C2A41}
AppName=Chisel
AppVersion={#Version}
AppVerName=Chisel {#Version}
AppPublisher=rkarmaaa
AppPublisherURL=https://github.com/rkarmaaa/chisel
AppSupportURL=https://github.com/rkarmaaa/chisel/issues
AppCopyright=© 2026 rkarmaaa
VersionInfoVersion={#Version}
DefaultDirName={localappdata}\Programs\Chisel
PrivilegesRequired=lowest
; The taskbar is a native program: a build for x64 can't work inside the one of an ARM PC.
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0.22000
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
CloseApplications=no
SetupIconFile=..\crates\host\chisel.ico
UninstallDisplayIcon={app}\chisel.exe
UninstallDisplayName=Chisel
ShowLanguageDialog=auto
WizardStyle=modern dynamic
WizardSmallImageFile=wizard.png
WizardSmallImageFileDynamicDark=wizard.png
SolidCompression=yes
Compression=lzma2/max
OutputDir=..\target\installer
OutputBaseFilename=Chisel-{#Version}-setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"

[CustomMessages]
en.Autostart=Keep my style on when Windows starts
it.Autostart=Mantieni il mio stile all'avvio di Windows
en.Open=Open Chisel and style the taskbar
it.Open=Apri Chisel e personalizza la barra
en.Comment=Restyle the taskbar and the Start menu
it.Comment=Personalizza la barra delle applicazioni e il menu Start
en.RemoveStyles=Do you also want to delete your styles and themes?%n%nThey are in %1
it.RemoveStyles=Vuoi eliminare anche i tuoi stili e temi?%n%nSono in %1

[Tasks]
Name: "autostart"; Description: "{cm:Autostart}"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "..\target\release\chisel.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\chisel_tap.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\ui\codemirror\LICENSE"; DestDir: "{app}"; DestName: "LICENSE-CodeMirror.txt"; Flags: ignoreversion
Source: "..\ui\codemirror\LICENSE-prettier"; DestDir: "{app}"; DestName: "LICENSE-Prettier.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Chisel"; Filename: "{app}\chisel.exe"; Comment: "{cm:Comment}"
Name: "{autodesktop}\Chisel"; Filename: "{app}\chisel.exe"; Comment: "{cm:Comment}"; Tasks: desktopicon

[Run]
Filename: "{app}\chisel.exe"; Parameters: "autostart on"; Flags: runhidden; Tasks: autostart
Filename: "{app}\chisel.exe"; Description: "{cm:Open}"; Flags: postinstall nowait skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{app}\tap"

[Code]
procedure StopChisel;
var
  Code: Integer;
begin
  if FileExists(ExpandConstant('{app}\chisel.exe')) then
  begin
    Exec(ExpandConstant('{app}\chisel.exe'), 'stop', '', SW_HIDE, ewWaitUntilTerminated, Code);
    // The taskbar gets its own look back in the meantime.
    Sleep(1500);
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopChisel;
  Result := '';
end;

{ The taskbar keeps the library it loaded open until the next sign-in. Such a file can't be
  deleted, but it can be moved, and Windows empties its temporary folder by itself. }
procedure MoveTapAway;
var
  Found: TFindRec;
  Dir: String;
begin
  Dir := ExpandConstant('{app}\tap\');
  if FindFirst(Dir + '*.dll', Found) then
  try
    repeat
      if not DeleteFile(Dir + Found.Name) then
        RenameFile(Dir + Found.Name, ExpandConstant('{%TEMP}\') + Found.Name + '.' + IntToStr(Random(1000000)) + '.old');
    until not FindNext(Found);
  finally
    FindClose(Found);
  end;
end;

{ An update that Chisel started by itself opens it again the way it was, also if something went wrong. }
procedure DeinitializeSetup;
var
  Code: Integer;
  How: String;
begin
  How := ExpandConstant('{param:reopen|}');
  if How = 'run' then
    Exec(ExpandConstant('{localappdata}\Programs\Chisel\chisel.exe'), 'run', '', SW_HIDE, ewNoWait, Code)
  else if How = 'editor' then
    Exec(ExpandConstant('{localappdata}\Programs\Chisel\chisel.exe'), 'dev --no-open', '', SW_HIDE, ewNoWait, Code);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Code: Integer;
  Styles: String;
begin
  if Step = usUninstall then
  begin
    Exec(ExpandConstant('{app}\chisel.exe'), 'autostart off', '', SW_HIDE, ewWaitUntilTerminated, Code);
    StopChisel;
    MoveTapAway;
  end;
  if (Step = usPostUninstall) and not UninstallSilent then
  begin
    Styles := ExpandConstant('{%USERPROFILE}\.chisel');
    if DirExists(Styles) and (MsgBox(FmtMessage(CustomMessage('RemoveStyles'), [Styles]), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES) then
      DelTree(Styles, True, True, True);
  end;
end;
