#define AppName "Widno"
#define AppVersion "1.2.2"
#define AppPublisher "Xander-Lein"
#define AppURL "https://github.com/Xander-Lein/widno"
#define AppExeName "widno.exe"

[Setup]
AppId={{A8D1A4A2-8B2C-4F8D-9F58-7D6C0B8C9E10}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
DefaultDirName={localappdata}\Programs\Widno
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=Widno-{#AppVersion}-Windows-x64-Setup
SetupIconFile=..\assets\widno-icon.ico
WizardImageFile=..\assets\widno-wizard.bmp
UninstallDisplayIcon={app}\{#AppExeName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
VersionInfoVersion={#AppVersion}.0
VersionInfoDescription=Widno Windows image viewer
VersionInfoCopyright=Copyright (c) 2026 Xander-Lein
LicenseFile=..\LICENSE

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Messages]
FinishedHeadingLabel=Widno installation completed
FinishedLabel=Choose optional actions below. Widno does not change your default Windows applications.

[Files]
Source: "..\target\release\widno.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\NOTICE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\scripts\register-file-associations.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Widno"; Filename: "{app}\{#AppExeName}"

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Launch Widno"; Flags: unchecked postinstall nowait skipifsilent
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\scripts\register-file-associations.ps1"" -Binary ""{app}\{#AppExeName}"""; Description: "Add Open with Widno"; Flags: postinstall runhidden waituntilterminated skipifsilent

[UninstallRun]
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\scripts\register-file-associations.ps1"" -Binary ""{app}\{#AppExeName}"" -Unregister"; Flags: runhidden waituntilterminated; RunOnceId: "WidnoContextMenuCleanup"

[Code]
var
  LaunchOption: TNewCheckBox;
  ContextOption: TNewCheckBox;
  DefaultAppsLabel: TNewStaticText;
  DefaultAppsButton: TNewButton;
  FinishedControlsCreated: Boolean;

procedure DefaultAppsButtonClick(Sender: TObject);
var
  ErrorCode: Integer;
begin
  ShellExec('open', 'ms-settings:defaultapps', '', '', SW_SHOWNORMAL, ewNoWait, ErrorCode);
end;

procedure CreateFinishedPageControls;
begin
  if FinishedControlsCreated then
    Exit;
  FinishedControlsCreated := True;

  LaunchOption := TNewCheckBox.Create(WizardForm);
  LaunchOption.Parent := WizardForm.FinishedPage;
  LaunchOption.Caption := 'Launch Widno';
  LaunchOption.Checked := False;
  LaunchOption.Left := WizardForm.FinishedLabel.Left;
  LaunchOption.Top := WizardForm.RunList.Top;
  LaunchOption.Width := ScaleX(240);
  LaunchOption.Height := WizardForm.RunList.MinItemHeight;

  ContextOption := TNewCheckBox.Create(WizardForm);
  ContextOption.Parent := WizardForm.FinishedPage;
  ContextOption.Caption := 'Add Open with Widno';
  ContextOption.Checked := True;
  ContextOption.Left := LaunchOption.Left;
  ContextOption.Top := LaunchOption.Top + WizardForm.RunList.MinItemHeight;
  ContextOption.Width := ScaleX(240);
  ContextOption.Height := WizardForm.RunList.MinItemHeight;

  DefaultAppsLabel := TNewStaticText.Create(WizardForm);
  DefaultAppsLabel.Parent := WizardForm.FinishedPage;
  DefaultAppsLabel.Caption := 'Use Widno by default:';
  DefaultAppsLabel.AutoSize := False;
  DefaultAppsLabel.WordWrap := True;

  DefaultAppsButton := TNewButton.Create(WizardForm);
  DefaultAppsButton.Parent := WizardForm.FinishedPage;
  DefaultAppsButton.Caption := 'Windows Default Apps settings';
  DefaultAppsButton.Width := ScaleX(300);
  DefaultAppsButton.Height := ScaleY(24);
  DefaultAppsButton.Left := WizardForm.FinishedLabel.Left;
  DefaultAppsButton.OnClick := @DefaultAppsButtonClick;

  DefaultAppsLabel.Left := WizardForm.FinishedLabel.Left;
  DefaultAppsLabel.Top := WizardForm.RunList.Top +
    WizardForm.RunList.MinItemHeight * 2 + ScaleY(8);
  DefaultAppsLabel.Width := DefaultAppsButton.Width;
  DefaultAppsLabel.Height := ScaleY(18);
  DefaultAppsButton.Top := DefaultAppsLabel.Top + DefaultAppsLabel.Height +
    ScaleY(8);
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpFinished then
  begin
    WizardForm.RunList.Visible := False;
    if not Assigned(LaunchOption) then
      CreateFinishedPageControls;
    WizardForm.CancelButton.Enabled := True;
  end;
end;

function ShouldRunItem(ItemIndex: Integer): Boolean;
begin
  if not Assigned(LaunchOption) then
    CreateFinishedPageControls;
  case ItemIndex of
    0: Result := LaunchOption.Checked;
    1: Result := ContextOption.Checked;
  else
    Result := True;
  end;
end;