#define ProductId "Jor-Tech.RedactLocal"

[Setup]
AppId={#ProductId}
AppName=RedactLocal
AppVersion={#Version}
VersionInfoVersion={#Version}.0
DefaultDirName={autopf}\RedactLocal
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
; Also offer the choice to users who previously installed v0.1.0.
UsePreviousPrivileges=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
DisableProgramGroupPage=yes
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile={#Source}\RedactLocal.ico
UninstallDisplayIcon={app}\RedactLocal.ico
CloseApplications=yes
ShowLanguageDialog=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "dutch"; MessagesFile: "compiler:Languages\Dutch.isl"

[Messages]
english.ConfirmUninstall=Are you sure you want to uninstall %1?
dutch.ConfirmUninstall=Weet je zeker dat je %1 wilt verwijderen?

[CustomMessages]
english.RuntimeRequired=Install or repair Microsoft Visual C++ v14 Redistributable (x64) and retry Setup.
dutch.RuntimeRequired=Installeer of herstel Microsoft Visual C++ v14 Redistributable (x64) en probeer het opnieuw.
english.RuntimeDownload=Open the official Microsoft download?
dutch.RuntimeDownload=De officiële download van Microsoft openen?
english.SharedTitle=Uninstall RedactLocal for all users?
dutch.SharedTitle=RedactLocal voor alle gebruikers verwijderen?
english.SharedInfo=All users keep their downloaded models and personal settings.
dutch.SharedInfo=Alle gebruikers behouden hun gedownloade modellen en persoonlijke instellingen.
english.SharedCleanup=To remove your own models or settings first, cancel and open Settings in RedactLocal.
dutch.SharedCleanup=Wil je eerst je eigen modellen of instellingen verwijderen? Annuleer dan en open Instellingen in RedactLocal.
english.SharedDirect=RedactLocal is installed for all users. To remove your own models or settings first, choose No in the next window and open Settings in RedactLocal.
dutch.SharedDirect=Je verwijdert RedactLocal voor alle gebruikers. Wil je eerst je eigen modellen of instellingen verwijderen? Kies dan Nee in het volgende venster en open Instellingen in RedactLocal.
english.ContinueRemoval=Continue
dutch.ContinueRemoval=Doorgaan
english.CancelRemoval=Cancel
dutch.CancelRemoval=Annuleren
english.CleanupUnavailable=Could not open the cleanup options. The app will be uninstalled. Your models and preferences will be kept.
dutch.CleanupUnavailable=De opruimopties konden niet worden geopend. De app wordt verwijderd. Je modellen en instellingen blijven behouden.

[Files]
Source: "{#Source}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\RedactLocal"; Filename: "{app}\redactlocal.exe"; IconFilename: "{app}\RedactLocal.ico"

[Run]
Filename: "{app}\redactlocal.exe"; Description: "Start RedactLocal"; Flags: nowait postinstall skipifsilent

[Code]
const
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#ProductId}_is1';
  SharedPrompt = '/RedactLocalSharedPrompt';

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Url: String;
  Code: Integer;
begin
  Result := '';
  { Use the x64 system runtime. Never download or run an installer silently. }
  if FileExists(ExpandConstant('{sys}\vcruntime140.dll')) and
     FileExists(ExpandConstant('{sys}\vcruntime140_1.dll')) and
     FileExists(ExpandConstant('{sys}\msvcp140.dll')) then
    Exit;
  Url := 'https://aka.ms/vc14/vc_redist.x64.exe';
  Result := CustomMessage('RuntimeRequired') + #13#10 + Url;
  if not WizardSilent then
    if MsgBox(Result + #13#10#13#10 + CustomMessage('RuntimeDownload'),
              mbConfirmation, MB_YESNO) = IDYES then
      ShellExecAsOriginalUser('open', Url, '', '', SW_SHOWNORMAL, ewNoWait, Code);
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Cmd: String;
begin
  if (CurStep <> ssPostInstall) or not IsAdminInstallMode then
    Exit;

  { Inno's built-in ConfirmUninstall is static. Only the interactive shared
    entry substitutes our own confirmation for it. Keep QuietUninstallString
    and the personal installation in HKCU entirely separate. }
  if RegQueryStringValue(HKLM64, UninstallKey, 'UninstallString', Cmd) and
     (CompareText(RemoveQuotes(Cmd), ExpandConstant('{uninstallexe}')) = 0) then
    if not RegWriteStringValue(HKLM64, UninstallKey, 'UninstallString',
        Cmd + ' ' + SharedPrompt + ' /SILENT') then
      Log('Could not register the shared uninstall confirmation.');
end;

function InitializeUninstall: Boolean;
var
  I, SilentCount: Integer;
  Interactive: Boolean;
begin
  Result := True;
  { The install mode is recorded in the uninstall log. Being an administrator
    alone does not turn a personal installation into a shared one. }
  if not IsAdminInstallMode then
    Exit;

  if not UninstallSilent then
  begin
    { Direct launch of unins000.exe still gets Inno's Yes/No question. }
    MsgBox(CustomMessage('SharedInfo') + #13#10#13#10 + CustomMessage('SharedDirect'),
      mbInformation, MB_OK);
    Exit;
  end;

  { Commands using QuietUninstallString or an explicit extra silent switch
    are unattended, even if a deployment tool reused UninstallString. }
  Interactive := False;
  SilentCount := 0;
  for I := 1 to ParamCount do
  begin
    if CompareText(ParamStr(I), SharedPrompt) = 0 then
      Interactive := True
    else if CompareText(ParamStr(I), '/SILENT') = 0 then
      SilentCount := SilentCount + 1
    else if (CompareText(ParamStr(I), '/VERYSILENT') = 0) or
            (CompareText(ParamStr(I), '/SUPPRESSMSGBOXES') = 0) then
      Exit;
  end;
  if Interactive and (SilentCount = 1) then
    Result := TaskDialogMsgBox(CustomMessage('SharedTitle'),
      CustomMessage('SharedInfo') + #13#10#13#10 + CustomMessage('SharedCleanup'),
      mbConfirmation, MB_OKCANCEL, [CustomMessage('ContinueRemoval'),
      CustomMessage('CancelRemoval')], 0) = IDOK;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ResultCode: Integer;
begin
  { Only after confirmation, while the app still exists. Never start the
    user's executable from an elevated or unattended uninstaller. }
  if (CurUninstallStep <> usUninstall) or UninstallSilent or
     IsAdminInstallMode or IsAdmin then
    Exit;
  if not Exec(ExpandConstant('{app}\redactlocal.exe'), '--uninstall-options',
              ExpandConstant('{app}'), SW_SHOWNORMAL, ewWaitUntilTerminated, ResultCode) then
    MsgBox(CustomMessage('CleanupUnavailable'), mbInformation, MB_OK);
end;

function UnderProgramFiles(const Dir, Base: String): Boolean;
var
  Prefix: String;
begin
  Prefix := AddBackslash(Base);
  Result := CompareText(Copy(AddBackslash(Dir), 1, Length(Prefix)), Prefix) = 0;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  Dir: String;
begin
  Result := True;
  if (CurPageID <> wpSelectDir) or IsAdminInstallMode then
    Exit;

  Dir := ExpandFileName(WizardDirValue);
  if UnderProgramFiles(Dir, ExpandConstant('{commonpf64}')) or
     UnderProgramFiles(Dir, ExpandConstant('{commonpf32}')) then
  begin
    SuppressibleMsgBox(
      'Installing in Program Files requires administrator approval.' + #13#10#13#10 +
      'Restart Setup and choose "Install for all users", or choose a personal folder such as ' +
      ExpandConstant('{autopf}\RedactLocal') + '.',
      mbInformation, MB_OK, IDOK);
    Result := False;
  end;
end;
