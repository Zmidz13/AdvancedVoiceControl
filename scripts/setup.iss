[Setup]
AppId=AdvancedVoiceControl
AppName=AdvancedVoiceControl
AppVersion=0.1.0-alpha.4
AppPublisher=AdvancedVoiceControl contributors
AppPublisherURL=https://github.com/Zmidz13/AdvancedVoiceControl
DefaultDirName={localappdata}\Programs\AdvancedVoiceControl
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
SetupIconFile=..\assets\brand\favicon.ico
UninstallDisplayIcon={app}\AdvancedVoiceControl.exe
OutputDir=..\dist\alpha4
OutputBaseFilename=AdvancedVoiceControl-0.1.0-alpha.4-Setup-x64
Compression=lzma2
SolidCompression=yes
DisableProgramGroupPage=yes
[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
Name: "startup"; Description: "{cm:LaunchOnStartup}"; Flags: unchecked
[CustomMessages]
pt.LaunchOnStartup=Iniciar com o Windows
en.LaunchOnStartup=Start with Windows
es.LaunchOnStartup=Iniciar con Windows
pt.Runtime=Instala primeiro o Microsoft Visual C++ Redistributable x64. Abrir a transferência da Microsoft?
en.Runtime=Microsoft Visual C++ Redistributable x64 is required. Open the Microsoft download?
es.Runtime=Se requiere Microsoft Visual C++ Redistributable x64. ¿Abrir la descarga de Microsoft?
[Files]
Source: "..\dist\portable4\*"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{userprograms}\AdvancedVoiceControl"; Filename: "{app}\AdvancedVoiceControl.exe"
Name: "{userdesktop}\AdvancedVoiceControl"; Filename: "{app}\AdvancedVoiceControl.exe"; Tasks: desktopicon
[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "AdvancedVoiceControl"; ValueData: """{app}\AdvancedVoiceControl.exe"""; Tasks: startup; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "AdvancedVoiceControl"; Tasks: not startup; Flags: deletevalue
[Run]
Filename: "{app}\AdvancedVoiceControl.exe"; Description: "{cm:LaunchProgram,AdvancedVoiceControl}"; Flags: postinstall nowait skipifsilent
[Code]
function InitializeSetup(): Boolean;
var Code: Integer;
begin
  Result := FileExists(ExpandConstant('{sys}\MSVCP140.dll')) and
            FileExists(ExpandConstant('{sys}\VCRUNTIME140.dll')) and
            FileExists(ExpandConstant('{sys}\VCRUNTIME140_1.dll'));
  if not Result then
    if SuppressibleMsgBox(CustomMessage('Runtime'), mbConfirmation, MB_YESNO, IDNO) = IDYES then
      ShellExec('open', 'https://aka.ms/vs/17/release/vc_redist.x64.exe', '', '', SW_SHOWNORMAL, ewNoWait, Code);
end;
