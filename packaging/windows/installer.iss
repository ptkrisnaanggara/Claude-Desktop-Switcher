; Windows installer (Inno Setup 6). Invoked by build.ps1.
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef AppURL
  #define AppURL ""
#endif

[Setup]
AppId={{6B3D2C1E-8F4A-4C7B-9E2D-5A1F0C3B7D91}
AppName=Claude Account Switcher
AppVersion={#AppVersion}
AppPublisher=Claude Account Switcher
DefaultDirName={localappdata}\Programs\Claude Account Switcher
DefaultGroupName=Claude Account Switcher
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\..\dist
OutputBaseFilename=ClaudeAccountSwitcher-{#AppVersion}-windows-setup
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\claude-switcher.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=force
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\..\target\release\claude-switcher.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Claude Account Switcher"; Filename: "{app}\claude-switcher.exe"
Name: "{autodesktop}\Claude Account Switcher"; Filename: "{app}\claude-switcher.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\claude-switcher.exe"; Description: "{cm:LaunchProgram,Claude Account Switcher}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/IM claude-switcher.exe /F"; Flags: runhidden; RunOnceId: "StopSwitcher"

[UninstallDelete]
; Remove the "start at login" entry the app may have created.
Type: files; Name: "{userstartup}\Claude Account Switcher.lnk"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "Claude Account Switcher"; Flags: uninsdeletevalue dontcreatekey
