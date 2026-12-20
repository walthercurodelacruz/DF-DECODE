; Script de Inno Setup 6 para df-decode v1.1.0
; Genera el instalador oficial de Windows con Launcher Nativo en Rust + Servidor Local

#define MyAppName "df-decode"
#define MyAppVersion "1.1.0"
#define MyAppPublisher "Walther Curo De La Cruz"
#define MyAppURL "https://github.com/walthercurodelacruz/DF-DECODE"
#define MyAppExeName "df-decode-launcher.exe"
#define MyAppCopyright "Copyright (c) 2026 Walther Curo De La Cruz - Licencia GNU GPL v3.0"

[Setup]
AppId={{8F4E2B7A-1A3D-4E9C-9F6B-DFD100000001}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
AppCopyright={#MyAppCopyright}
VersionInfoDescription=df-decode v1.1 — Launcher Nativo y Entorno de Diagramas de Flujo
VersionInfoProductName=df-decode
VersionInfoCompany=Walther Curo De La Cruz
VersionInfoCopyright={#MyAppCopyright}
VersionInfoVersion={#MyAppVersion}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
LicenseFile=LICENSE
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

; Instalacion sin privilegios elevados por defecto (ideal para estudiantes/docentes)
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog

OutputDir=dist-installer
OutputBaseFilename=df-decode-setup-{#MyAppVersion}
SetupIconFile=assets\icon.ico
Compression=lzma2/fast
SolidCompression=yes
WizardStyle=modern

UninstallDisplayIcon={app}\assets\icon.ico
UninstallDisplayName={#MyAppName}
ChangesAssociations=yes

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
; Binario nativo en Rust (Launcher + Servidor HTTP embebido)
Source: "launcher\target\release\df-decode-launcher.exe"; DestDir: "{app}"; Flags: ignoreversion

; Aplicacion web offline df-decode
Source: "index.html"; DestDir: "{app}"; Flags: ignoreversion
Source: "tests.html"; DestDir: "{app}"; Flags: ignoreversion
Source: "manifest.json"; DestDir: "{app}"; Flags: ignoreversion
Source: "sw.js"; DestDir: "{app}"; Flags: ignoreversion
Source: "css\*"; DestDir: "{app}\css"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "js\*"; DestDir: "{app}\js"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "tests\*"; DestDir: "{app}\tests"; Flags: ignoreversion recursesubdirs createallsubdirs

; Documentacion y licencia
Source: "LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\assets\icon.ico"; Comment: "df-decode v1.1 — Launcher y Entorno de Diagramas de Flujo"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\assets\icon.ico"; Tasks: desktopicon; Comment: "df-decode v1.1 — Launcher y Entorno de Diagramas de Flujo"

[Registry]
; Asociacion de archivos .dfx
Root: HKA; Subkey: "Software\Classes\.dfx"; ValueType: string; ValueName: ""; ValueData: "dfdecode.Diagram"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.dfx"; ValueType: string; ValueName: "Content Type"; ValueData: "application/x-dfx"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\dfdecode.Diagram"; ValueType: string; ValueName: ""; ValueData: "Diagrama de Flujo df-decode"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\dfdecode.Diagram\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\assets\icon.ico,0"
Root: HKA; Subkey: "Software\Classes\dfdecode.Diagram\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""

; Asociacion de archivos .dfd (DFD clasico)
Root: HKA; Subkey: "Software\Classes\.dfd"; ValueType: string; ValueName: ""; ValueData: "dfdecode.DFD"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.dfd"; ValueType: string; ValueName: "Content Type"; ValueData: "application/x-dfd"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\dfdecode.DFD"; ValueType: string; ValueName: ""; ValueData: "Diagrama DFD Clasico"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\dfdecode.DFD\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\assets\icon.ico,0"
Root: HKA; Subkey: "Software\Classes\dfdecode.DFD\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""

; Asociacion de archivos .dfdx (JSON heredado)
Root: HKA; Subkey: "Software\Classes\.dfdx"; ValueType: string; ValueName: ""; ValueData: "dfdecode.DFDX"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.dfdx"; ValueType: string; ValueName: "Content Type"; ValueData: "application/x-dfdx"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\dfdecode.DFDX"; ValueType: string; ValueName: ""; ValueData: "Diagrama df-decode JSON"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\dfdecode.DFDX\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\assets\icon.ico,0"
Root: HKA; Subkey: "Software\Classes\dfdecode.DFDX\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ResultCode: Integer;
begin
  Exec('taskkill.exe', '/F /IM df-decode-launcher.exe /T', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Result := '';
end;
