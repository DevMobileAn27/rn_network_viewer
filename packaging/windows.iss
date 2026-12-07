; Build only; no automatic publishing or test installation.
#ifndef AppVersion
  #error AppVersion required
#endif
#ifndef OutputName
  #error OutputName required
#endif
[Setup]
AppId={{41411C45-9022-4189-B2D5-4D4484C32376}
AppName=RN Network Viewer
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\RN Network Viewer
DefaultGroupName=RN Network Viewer
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
RestartApplications=no
UninstallDisplayIcon={app}\rn_network_viewer.exe
SetupIconFile=..\assets\icons\AppIcon.ico
OutputDir=..\dist
OutputBaseFilename={#OutputName}
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
[Files]
Source: "..\dist\windows-x64\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
[Icons]
Name: "{group}\RN Network Viewer"; Filename: "{app}\rn_network_viewer.exe"

[Run]
Filename: "{app}\rn_network_viewer.exe"; Flags: nowait runasoriginaluser
