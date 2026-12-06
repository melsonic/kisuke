[Setup]
AppId=Kisuke.DevLab
AppName=Kisuke
AppVersion={#KisukeVersion}
DefaultDirName={localappdata}\DevLab\bin
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\assets\kisuke.ico
UninstallDisplayIcon={app}\devlab.exe
DisableStartupPrompt=yes
DisableProgramGroupPage=yes
OutputDir=..\dist
OutputBaseFilename=devlab-windows-x86_64-setup
SolidCompression=yes

[Files]
Source: "..\dist\devlab-windows-x86_64.exe"; DestDir: "{app}"; DestName: "devlab.exe"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Kisuke"; Filename: "{app}\devlab.exe"

[Run]
Filename: "{app}\devlab.exe"; Description: "{cm:LaunchProgram,Kisuke}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\devlab.exe.update.lock"
