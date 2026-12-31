#ifndef SourceExe
#error Supply /DSourceExe=absolute-path-to-tested-CatCursorRust.exe
#endif
#ifndef TargetArch
#error Supply /DTargetArch=x64 or arm64
#endif
#ifndef ChineseMessages
#error Supply pinned Chinese translation path
#endif
#ifndef ThirdPartyLicenses
#error Supply third-party notice path
#endif
#define AppVersion GetStringFileInfo(SourceExe, "ProductVersion")
#define AppFixedVersion GetVersionNumbersString(SourceExe)
#if TargetArch == "x64"
#define ArchExpr "x64compatible and not arm64"
#elif TargetArch == "arm64"
#define ArchExpr "arm64"
#else
#error Unsupported architecture
#endif
[Setup]
AppId=CatCursor.Rust
AppName=ChasePaw
AppVersion={#AppVersion}
AppPublisher=ChasePaw contributors
AppPublisherURL=https://github.com/snowmanwa/CatCursor-Windows-rust
AppUpdatesURL=https://github.com/snowmanwa/CatCursor-Windows-rust/releases/latest
AppSupportURL=https://github.com/snowmanwa/CatCursor-Windows-rust/issues
DefaultDirName={localappdata}\Programs\CatCursor Rust
DefaultGroupName=ChasePaw
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed={#ArchExpr}
ArchitecturesInstallIn64BitMode={#ArchExpr}
MinVersion=10.0.19041
AppMutex=Local\CatCursor.Windows
CloseApplications=no
RestartApplications=no
UninstallDisplayName=ChasePaw
UninstallDisplayIcon={app}\CatCursorRust.exe
SetupIconFile=..\assets\AppIcon.ico
OutputBaseFilename=ChasePaw-v{#AppVersion}-Windows-{#TargetArch}-Setup
VersionInfoVersion={#AppVersion}
VersionInfoProductName=ChasePaw
VersionInfoDescription=ChasePaw Setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "chinesesimplified"; MessagesFile: "{#ChineseMessages}"
[CustomMessages]
english.Occupied=The destination contains an executable not owned by this installer. Select a new directory.
chinesesimplified.Occupied=目标目录包含非本安装程序管理的可执行文件，请选择新目录。
english.Newer=The destination already contains a newer ChasePaw version. Use the current program or install the latest version.
chinesesimplified.Newer=目标目录已有更新的 ChasePaw 版本，请保留现有程序或安装最新版本。
english.OtherPath=An existing installation is registered at another location. Upgrade it in place, or uninstall it before choosing a new directory.
chinesesimplified.OtherPath=已有安装记录位于其他目录。请在原目录升级，或先卸载旧版再选择新目录。
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "CatCursorRust.exe"; Flags: replacesameversion
Source: "..\LICENSE"; DestDir: "{app}"
Source: "..\NOTICE.md"; DestDir: "{app}"
Source: "{#ThirdPartyLicenses}"; DestDir: "{app}"; DestName: "THIRD-PARTY-LICENSES.txt"
Source: "INNO-SETUP-LICENSE.txt"; DestDir: "{app}"
Source: "CHINESE-TRANSLATION-LICENSE.txt"; DestDir: "{app}"
[Icons]
Name: "{group}\ChasePaw"; Filename: "{app}\CatCursorRust.exe"; WorkingDir: "{app}"; Check: CanWritePawMenu; Flags: uninsneveruninstall
Name: "{userdesktop}\ChasePaw"; Filename: "{app}\CatCursorRust.exe"; WorkingDir: "{app}"; Tasks: desktopicon; Check: CanWritePawDesktop; Flags: uninsneveruninstall
[Run]
Filename: "{app}\CatCursorRust.exe"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,ChasePaw}"; Flags: postinstall nowait skipifsilent
[Code]
const UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\CatCursor.Rust_is1';
const RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
var OldGroup: String;
var UpgradeOwned: Boolean;
function SamePath(A, B: String): Boolean;
begin
  Result := (A <> '') and (B <> '') and (CompareText(RemoveBackslashUnlessRoot(ExpandFileName(A)), RemoveBackslashUnlessRoot(ExpandFileName(B))) = 0);
end;
// AppId, install directory, PE compatibility name and startup keys are
// intentionally unchanged; only the visible product and shortcut labels move.
function OwnedDisplayLink(P, Target: String): Boolean;
var Shell, Link: Variant; Actual, Args: String;
begin
  Result := False;
  if not FileExists(P) then Exit;
  try
    Shell := CreateOleObject('WScript.Shell');
    Link := Shell.CreateShortcut(P);
    Actual := Link.TargetPath; Args := Link.Arguments;
    Result := SamePath(Actual, Target) and (Args = '');
  except Log('Could not establish display shortcut ownership; leaving it unchanged'); end;
end;
procedure RemoveOwnedDisplayLink(P, Target: String);
begin
  if (P <> '') and OwnedDisplayLink(P, Target) then
    if not DeleteFile(P) then Log('Could not remove owned display shortcut: ' + P);
end;
function CanWritePawMenu: Boolean;
var P: String;
begin
  P := ExpandConstant('{group}\ChasePaw.lnk');
  Result := not FileExists(P) or OwnedDisplayLink(P, ExpandConstant('{app}\CatCursorRust.exe'));
  if not Result then Log('Keeping foreign ChasePaw Start menu shortcut');
end;
function CanWritePawDesktop: Boolean;
var P: String;
begin
  P := ExpandConstant('{userdesktop}\ChasePaw.lnk');
  Result := not FileExists(P) or OwnedDisplayLink(P, ExpandConstant('{app}\CatCursorRust.exe'));
  if not Result then Log('Keeping foreign ChasePaw desktop shortcut');
end;
function GroupDisplayLink(GroupName, LabelName: String): String;
var Root, P: String;
begin
  Result := '';
  if GroupName = '' then Exit;
  // Use the stored group only inside the current user's Programs directory.
  // Never enumerate/rewrite arbitrary shortcuts or remove a folder tree.
  try
    Root := AddBackslash(RemoveBackslashUnlessRoot(ExpandFileName(ExpandConstant('{userprograms}'))));
    P := ExpandFileName(Root + GroupName + '\' + LabelName + '.lnk');
    if CompareText(Copy(P, 1, Length(Root)), Root) = 0 then Result := P;
  except Log('Invalid legacy Start menu group; leaving it unchanged'); end;
end;
procedure InitializeWizard;
var PreviousGroup: String;
begin
  // Honor custom prior groups. Move only the previous standard brand group.
  if RegQueryStringValue(HKCU64, UninstallKey, 'Inno Setup: Icon Group', PreviousGroup) and
     (CompareText(PreviousGroup, 'CatCursor Rust') = 0) and
     (CompareText(WizardForm.GroupEdit.Text, 'CatCursor Rust') = 0) then
    WizardForm.GroupEdit.Text := 'ChasePaw';
end;
function PrepareToInstall(var NeedsRestart: Boolean): String;
var Dest, OldDir: String; Existing, Incoming: Int64;
begin
  Result := '';
  OldGroup := '';
  UpgradeOwned := False;
  Dest := ExpandConstant('{app}\CatCursorRust.exe');
  if RegQueryStringValue(HKCU64, UninstallKey, 'InstallLocation', OldDir) and (OldDir <> '') then begin
    if not SamePath(OldDir, ExpandConstant('{app}')) then begin
      Result := CustomMessage('OtherPath');
      Exit;
    end;
    UpgradeOwned := True;
    RegQueryStringValue(HKCU64, UninstallKey, 'Inno Setup: Icon Group', OldGroup);
  end;
  if FileExists(Dest) then begin
    if not UpgradeOwned then
      Result := CustomMessage('Occupied')
    else if not (GetPackedVersion(Dest, Existing) and StrToVersion('{#AppFixedVersion}', Incoming)) then
      Result := CustomMessage('Occupied')
    else if ComparePackedVersion(Existing, Incoming) > 0 then
      Result := CustomMessage('Newer');
  end;
end;
procedure CurStepChanged(CurStep: TSetupStep);
var Target, NewMenu, NewDesktop: String;
begin
  if CurStep <> ssPostInstall then Exit;
  Target := ExpandConstant('{app}\CatCursorRust.exe');
  NewMenu := ExpandConstant('{group}\ChasePaw.lnk');
  NewDesktop := ExpandConstant('{userdesktop}\ChasePaw.lnk');
  // Remove old owned labels only after the newly installed link actually
  // exists and belongs to this payload. A conflicting foreign new label
  // must not cause us to remove the user's existing working old link.
  if UpgradeOwned and OwnedDisplayLink(NewMenu, Target) then begin
    RemoveOwnedDisplayLink(GroupDisplayLink(OldGroup, 'CatCursor Rust'), Target);
    RemoveOwnedDisplayLink(ExpandConstant('{group}\CatCursor Rust.lnk'), Target);
    RemoveOwnedDisplayLink(ExpandConstant('{userprograms}\CatCursor Rust\CatCursor Rust.lnk'), Target);
  end;
  if WizardIsTaskSelected('desktopicon') then begin
    if UpgradeOwned and OwnedDisplayLink(NewDesktop, Target) then
      RemoveOwnedDisplayLink(ExpandConstant('{userdesktop}\CatCursor Rust.lnk'), Target);
  end else if UpgradeOwned then begin
    RemoveOwnedDisplayLink(ExpandConstant('{userdesktop}\CatCursor Rust.lnk'), Target);
    RemoveOwnedDisplayLink(NewDesktop, Target);
  end;
end;
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var Shell, Link: Variant; P, Target, Args, Actual, Command, Command64, GroupName: String;
    TargetMatch, ArgsMatch, RunMatch: Boolean;
begin
  if CurUninstallStep <> usUninstall then Exit;
  Log('ChasePaw owned cleanup: entered usUninstall');
  Target := ExpandConstant('{app}\CatCursorRust.exe');
  // New labels are uninsneveruninstall so a subsequently replaced foreign
  // display link is not blindly removed by the new installer's log.
  if RegQueryStringValue(HKCU64, UninstallKey, 'Inno Setup: Icon Group', GroupName) then
    RemoveOwnedDisplayLink(GroupDisplayLink(GroupName, 'ChasePaw'), Target);
  RemoveOwnedDisplayLink(ExpandConstant('{userprograms}\ChasePaw\ChasePaw.lnk'), Target);
  RemoveOwnedDisplayLink(ExpandConstant('{userdesktop}\ChasePaw.lnk'), Target);
  P := ExpandConstant('{userstartup}\CatCursorPure.lnk');
  if FileExists(P) then begin
    try
      Shell := CreateOleObject('WScript.Shell');
      Link := Shell.CreateShortcut(P);
      Actual := Link.TargetPath; Args := Link.Arguments;
      TargetMatch := SamePath(Actual, Target);
      ArgsMatch := Args = '--startup';
      Log(Format('ChasePaw startup link exists; exact target=%d args=%d', [Ord(TargetMatch), Ord(ArgsMatch)]));
      if TargetMatch and ArgsMatch then begin
        if DeleteFile(P) then Log('ChasePaw owned startup link delete=success')
        else Log('Could not remove this installation startup shortcut');
      end;
    except Log('Could not establish startup link ownership; leaving it unchanged'); end;
  end else Log('ChasePaw startup link absent');
  // Diagnostic only: verify the legacy HKCU64 read and existing HKCU view
  // independently. Preserve the original exact command ownership predicate.
  if RegQueryStringValue(HKCU64, RunKey, 'CatCursorPure', Command64) then
    Log(Format('ChasePaw HKCU64 Run exists; exact=%d',
      [Ord(CompareText(Command64, '"' + Target + '" --startup') = 0)]))
  else Log('ChasePaw HKCU64 Run absent');
  if RegQueryStringValue(HKCU, RunKey, 'CatCursorPure', Command) then begin
    RunMatch := CompareText(Command, '"' + Target + '" --startup') = 0;
    Log(Format('ChasePaw HKCU Run exists; exact=%d', [Ord(RunMatch)]));
    if RunMatch then begin
      if RegDeleteValue(HKCU, RunKey, 'CatCursorPure') then
        Log('ChasePaw owned Run delete=success')
      else Log('ChasePaw owned Run delete=failed');
    end;
  end else Log('ChasePaw HKCU Run absent');
end;
