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
#ifndef PublisherRepository
#define PublisherRepository "snowmanwa/CatCursor-Windows-rust"
#endif
#if PublisherRepository == "snowmanwa/CatCursor-Windows-rust"
#define PublisherBase "https://github.com/snowmanwa/CatCursor-Windows-rust"
#elif PublisherRepository == "snowmanwa/ChasePaw"
#define PublisherBase "https://github.com/snowmanwa/ChasePaw"
#else
#error Unsupported official publisher repository
#endif
#define AppVersion GetStringFileInfo(SourceExe, "ProductVersion")
#define AppFixedVersion GetVersionNumbersString(SourceExe)
#define AppPayloadSHA256 GetSHA256OfFile(SourceExe)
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
AppPublisherURL={#PublisherBase}
AppUpdatesURL={#PublisherBase}/releases/latest
AppSupportURL={#PublisherBase}/issues
DefaultDirName={localappdata}\Programs\CatCursor Rust
DefaultGroupName=ChasePaw
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed={#ArchExpr}
ArchitecturesInstallIn64BitMode={#ArchExpr}
MinVersion=10.0.19041
AppMutex=Local\CatCursor.Windows,Local\CatCursorRust.Update.Transaction,Local\CatCursorRust.Setup.Transaction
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
english.Updating=ChasePaw or another installer is busy. Close it and retry.
chinesesimplified.Updating=ChasePaw 正在运行、更新或执行安装。请关闭后重试。
english.PointerRecoveryFailed=Windows pointer recovery could not be verified. Nothing has been removed. Close any running ChasePaw instance and retry. If necessary, repair this installation with a Setup that supports safe pointer recovery.
chinesesimplified.PointerRecoveryFailed=无法确认 Windows 指针已安全恢复，未删除任何程序或备份。请关闭运行中的 ChasePaw 后重试；必要时使用支持指针安全恢复的新安装包修复当前安装。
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
const RecoverySchemaValue = 'ChasePawPointerRecoverySchema';
const RecoveryOwnerValue = 'ChasePawPointerRecoveryOwner';
var OldGroup: String;
var UpgradeOwned: Boolean;
    SetupGate: THandle;
function GateCreate(Attributes: LongWord; InitialOwner: LongInt; Name: String): THandle;
  external 'CreateMutexW@kernel32.dll stdcall';
function GateLastError(): LongWord;
  external 'GetLastError@kernel32.dll stdcall';
function GateClose(Value: THandle): LongInt;
  external 'CloseHandle@kernel32.dll stdcall';
procedure ReleaseSetupGate;
begin
  if SetupGate <> 0 then begin
    GateClose(SetupGate);
    SetupGate := 0;
  end;
end;
// A separate Setup existence gate closes the ordinary app-start race between
// the initial AppMutex check and the actual file/registry changes. Recheck
// the app/update gates after acquiring our gate; close ours on conflict.
function AcquireSetupGate: Boolean;
var LastError: LongWord;
begin
  Result := False;
  if SetupGate <> 0 then begin
    Result := True;
    Exit;
  end;
  if CheckForMutexes('Local\CatCursor.Windows,Local\CatCursorRust.Update.Transaction,Local\CatCursorRust.Setup.Transaction') then Exit;
  SetupGate := GateCreate(0, 0, 'Local\CatCursorRust.Setup.Transaction');
  LastError := GateLastError();
  if SetupGate = 0 then Exit;
  if LastError = 183 then begin
    ReleaseSetupGate;
    Exit;
  end;
  if CheckForMutexes('Local\CatCursor.Windows,Local\CatCursorRust.Update.Transaction') then begin
    ReleaseSetupGate;
    Exit;
  end;
  Result := True;
end;
procedure DeinitializeSetup;
begin
  ReleaseSetupGate;
end;
procedure DeinitializeUninstall;
begin
  ReleaseSetupGate;
end;
function SamePath(A, B: String): Boolean;
begin
  Result := (A <> '') and (B <> '') and (CompareText(RemoveBackslashUnlessRoot(ExpandFileName(A)), RemoveBackslashUnlessRoot(ExpandFileName(B))) = 0);
end;
// Ask the current native Windows token for its SID; no user name or SID is
// written to the log. The command path is fixed, and no shell is invoked.
function CurrentOwnerSid(var Sid: String): Boolean;
var Output: TExecOutput; ExitCode, I, J, MatchCount: Integer; Line, Candidate: String;
begin
  Result := False; Sid := ''; MatchCount := 0;
  try
    if not ExecAndCaptureOutput(ExpandConstant('{sys}\whoami.exe'), '/user /fo csv /nh',
      '', SW_HIDE, ewWaitUntilTerminated, ExitCode, Output) then Exit;
    if (ExitCode <> 0) or Output.Error then Exit;
    for I := 0 to GetArrayLength(Output.StdOut)-1 do begin
      Line := Trim(Output.StdOut[I]);
      if Line <> '' then begin
        Candidate := '';
        if Length(Line) < 8 then Exit;
        if Line[Length(Line)] <> '"' then Exit;
        for J := Length(Line)-4 downto 1 do begin
          if Copy(Line, J, 5) = '","S-' then begin
            Candidate := Copy(Line, J+3, Length(Line)-J-3);
            Break;
          end;
        end;
        if (Length(Candidate) < 5) or (Length(Candidate) > 184) then Exit;
        if (Copy(Candidate, 1, 4) <> 'S-1-') or (Candidate[Length(Candidate)] = '-') then Exit;
        for J := 3 to Length(Candidate) do
          if ((Candidate[J] < '0') or (Candidate[J] > '9')) and (Candidate[J] <> '-') then Exit;
        Sid := Candidate; MatchCount := MatchCount+1;
      end;
    end;
    Result := (MatchCount = 1);
  except
    Log('Could not obtain the current token SID');
  end;
end;

// Only our corresponding current-user registration may certify a Setup.
// A byte replacement performed by the updater can never create this marker.
procedure WritePointerRecoveryMarker;
var Location, RegisteredName, Sid, Target: String;
begin
  try
    Target := ExpandConstant('{app}\CatCursorRust.exe');
    if not RegQueryStringValue(HKCU64, UninstallKey, 'InstallLocation', Location) or
       not SamePath(Location, ExpandConstant('{app}')) then Exit;
    if not RegQueryStringValue(HKCU64, UninstallKey, 'DisplayName', RegisteredName) or
       (CompareText(RegisteredName, 'ChasePaw') <> 0) then Exit;
    if not RegWriteDWordValue(HKCU64, UninstallKey, RecoverySchemaValue, 0) then Exit;
    if not FileExists(Target) or
       (CompareText(GetSHA256OfFile(Target), '{#AppPayloadSHA256}') <> 0) or
       not CurrentOwnerSid(Sid) then begin
      Log('Pointer recovery opt-in not certified: installation payload or owner could not be verified');
      Exit;
    end;
    if RegWriteStringValue(HKCU64, UninstallKey, RecoveryOwnerValue, Sid) and
       RegWriteDWordValue(HKCU64, UninstallKey, RecoverySchemaValue, 1) then
      Log('Pointer recovery capable Setup marker written')
    else Log('Pointer recovery opt-in not certified: marker write failed');
  except Log('Pointer recovery opt-in not certified'); end;
end;

procedure AbortPointerUninstall;
begin
  Log('Pointer recovery not confirmed; uninstall stopped before any cleanup');
  if not UninstallSilent then MsgBox(CustomMessage('PointerRecoveryFailed'), mbError, MB_OK);
  Abort;
end;

procedure RestorePointersBeforeUninstall(Target: String);
var Location, Sid, RecordedOwner: String; Schema: Cardinal; Existing, Built: Int64; ExitCode: Integer; Verified: Boolean;
begin
  // SetupGate is already held and the normal application/update instances
  // are absent. Still reject a different account or an unverifiable payload.
  if not RegQueryStringValue(HKCU64, UninstallKey, 'InstallLocation', Location) or
     not SamePath(Location, ExpandConstant('{app}')) or not CurrentOwnerSid(Sid) then AbortPointerUninstall;
  if RegQueryStringValue(HKCU64, UninstallKey, RecoveryOwnerValue, RecordedOwner) then begin
    if CompareText(Sid, RecordedOwner) <> 0 then AbortPointerUninstall;
  end else if RegQueryDWordValue(HKCU64, UninstallKey, RecoverySchemaValue, Schema) and (Schema = 1) then AbortPointerUninstall;
  if not FileExists(Target) or
     not GetPackedVersion(Target, Existing) or not StrToVersion('{#AppFixedVersion}', Built) or
     (ComparePackedVersion(Existing, Built) < 0) then AbortPointerUninstall;
  // For this exact Setup version, do not accidentally launch a prior
  // experimental same-version EXE that has no recovery entry point.
  Verified := False;
  try
    Verified := (ComparePackedVersion(Existing, Built) > 0) or
      (CompareText(GetSHA256OfFile(Target), '{#AppPayloadSHA256}') = 0);
  except Log('Recovery helper payload could not be read'); end;
  if not Verified then AbortPointerUninstall;
  // The pending-only command performs no SPI or user-scheme write when
  // there is no journal. A nonzero exit (including identity/conflict/safe
  // desktop/verification failure) MUST stop uninstall and retain everything.
  Verified := False; ExitCode := -1;
  try
    Verified := Exec(Target, '--restore-before-uninstall', ExpandConstant('{app}'), SW_HIDE,
      ewWaitUntilTerminated, ExitCode);
  except Log('Recovery helper could not be executed'); end;
  Log(Format('Pointer recovery helper exit=%d',[ExitCode]));
  if not Verified or (ExitCode <> 0) then AbortPointerUninstall;
  Log('Pointer recovery confirmed before uninstall cleanup');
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
  if (Result = '') and not AcquireSetupGate then Result := CustomMessage('Updating');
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
  WritePointerRecoveryMarker;
  // File and registration writes have finished; the postinstall Run action
  // may now start the app normally.
  ReleaseSetupGate;
end;
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var Shell, Link: Variant; P, Target, Args, Actual, Command, GroupName: String;
begin
  if CurUninstallStep <> usUninstall then Exit;
  // Inno calls InitializeUninstall BEFORE its built-in AppMutex check.
  // Acquire only at usUninstall (after the built-in check, before writes),
  // otherwise our own SetupGate would block the same uninstaller.
  if not AcquireSetupGate then begin
    MsgBox(CustomMessage('Updating'), mbError, MB_OK);
    Abort;
  end;
  Target := ExpandConstant('{app}\CatCursorRust.exe');
  RestorePointersBeforeUninstall(Target);
  Log('ChasePaw owned cleanup: enter usUninstall');
  // New labels are uninsneveruninstall so a subsequently replaced foreign
  // display link is not blindly removed by the new installer's log.
  // In uninstall code derive the installed group from its existing HKCU
  // registration, rather than depending on the Setup wizard's group constant.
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
      Log(Format('ChasePaw startup link exists; target=%d args=%d',[Ord(SamePath(Actual,Target)),Ord(Args='--startup')]));
      if SamePath(Actual, Target) and (Args = '--startup') then begin
        if DeleteFile(P) then Log('ChasePaw startup link delete=success') else Log('Could not remove this installation startup shortcut');
      end;
    except Log('Could not establish startup link ownership; leaving it unchanged'); end;
  end else Log('ChasePaw startup link absent');
  if RegQueryStringValue(HKCU, RunKey, 'CatCursorPure', Command) then begin
    Log(Format('ChasePaw Run exists; exact=%d',[Ord(CompareText(Command, '"' + Target + '" --startup') = 0)]));
    if CompareText(Command, '"' + Target + '" --startup') = 0 then begin
      if RegDeleteValue(HKCU, RunKey, 'CatCursorPure') then Log('ChasePaw Run delete=success') else Log('ChasePaw Run delete=failed');
    end;
  end else Log('ChasePaw Run absent');
  if RegQueryStringValue(HKCU64, RunKey, 'CatCursorPure', Command) then
    Log(Format('ChasePaw HKCU64 Run exists; exact=%d',[Ord(CompareText(Command, '"' + Target + '" --startup') = 0)]))
  else Log('ChasePaw HKCU64 Run absent');
end;
