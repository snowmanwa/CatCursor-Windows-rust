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
AppName=CatCursor Rust
AppVersion={#AppVersion}
AppPublisher=CatCursor Rust contributors
AppPublisherURL=https://github.com/snowmanwa/CatCursor-Windows-rust
AppUpdatesURL=https://github.com/snowmanwa/CatCursor-Windows-rust/releases/latest
AppSupportURL=https://github.com/snowmanwa/CatCursor-Windows-rust/issues
DefaultDirName={localappdata}\Programs\CatCursor Rust
DefaultGroupName=CatCursor Rust
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed={#ArchExpr}
ArchitecturesInstallIn64BitMode={#ArchExpr}
MinVersion=10.0.19041
AppMutex=Local\CatCursor.Windows
CloseApplications=no
RestartApplications=no
UninstallDisplayName=CatCursor Rust
UninstallDisplayIcon={app}\CatCursorRust.exe
SetupIconFile=..\assets\AppIcon.ico
OutputBaseFilename=CatCursor-Rust-v{#AppVersion}-Windows-{#TargetArch}-Setup
VersionInfoVersion={#AppVersion}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "chinesesimplified"; MessagesFile: "{#ChineseMessages}"
[CustomMessages]
english.Occupied=The destination contains an executable not owned by this installer. Select a new directory.
chinesesimplified.Occupied=目标目录包含非本安装程序管理的可执行文件，请选择新目录。
english.Newer=The destination already contains a newer CatCursor Rust version. Use the current program or install the latest version.
chinesesimplified.Newer=目标目录已有更新的 CatCursor Rust 版本，请保留现有程序或安装最新版本。
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "CatCursorRust.exe"
Source: "..\LICENSE"; DestDir: "{app}"
Source: "..\NOTICE.md"; DestDir: "{app}"
Source: "{#ThirdPartyLicenses}"; DestDir: "{app}"; DestName: "THIRD-PARTY-LICENSES.txt"
Source: "INNO-SETUP-LICENSE.txt"; DestDir: "{app}"
Source: "CHINESE-TRANSLATION-LICENSE.txt"; DestDir: "{app}"
[Icons]
Name: "{group}\CatCursor Rust"; Filename: "{app}\CatCursorRust.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\CatCursor Rust"; Filename: "{app}\CatCursorRust.exe"; WorkingDir: "{app}"; Tasks: desktopicon
[Run]
Filename: "{app}\CatCursorRust.exe"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,CatCursor Rust}"; Flags: postinstall nowait skipifsilent
[Code]
const UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\CatCursor.Rust_is1';
const RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
function SamePath(A, B: String): Boolean;
begin
  Result := (A <> '') and (B <> '') and (CompareText(RemoveBackslashUnlessRoot(ExpandFileName(A)), RemoveBackslashUnlessRoot(ExpandFileName(B))) = 0);
end;
function PrepareToInstall(var NeedsRestart: Boolean): String;
var Dest, OldDir: String; Existing, Incoming: Int64;
begin
  Result := '';
  Dest := ExpandConstant('{app}\CatCursorRust.exe');
  if FileExists(Dest) then begin
    if not (RegQueryStringValue(HKCU64, UninstallKey, 'InstallLocation', OldDir) and SamePath(OldDir, ExpandConstant('{app}'))) then
      Result := CustomMessage('Occupied')
    else if not (GetPackedVersion(Dest, Existing) and StrToVersion('{#AppFixedVersion}', Incoming)) then
      Result := CustomMessage('Occupied')
    else if ComparePackedVersion(Existing, Incoming) > 0 then
      Result := CustomMessage('Newer');
  end;
end;
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var Shell, Link: Variant; P, Target, Args, Actual, Command: String;
begin
  if CurUninstallStep <> usUninstall then Exit;
  Target := ExpandConstant('{app}\CatCursorRust.exe');
  P := ExpandConstant('{userstartup}\CatCursorPure.lnk');
  if FileExists(P) then begin
    try
      Shell := CreateOleObject('WScript.Shell');
      Link := Shell.CreateShortcut(P);
      Actual := Link.TargetPath; Args := Link.Arguments;
      if SamePath(Actual, Target) and (Args = '--startup') then begin
        if not DeleteFile(P) then Log('Could not remove this installation startup shortcut');
      end;
    except Log('Could not establish startup link ownership; leaving it unchanged'); end;
  end;
  if RegQueryStringValue(HKCU, RunKey, 'CatCursorPure', Command) then begin
    if CompareText(Command, '"' + Target + '" --startup') = 0 then
      RegDeleteValue(HKCU, RunKey, 'CatCursorPure');
  end;
end;
