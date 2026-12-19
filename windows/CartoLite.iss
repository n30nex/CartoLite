; package.ps1 supplies the version and a clean, self-contained x64 publish.
[Setup]
AppId=org.canadaverse.cartolite.windows
AppName=CartoLite
AppVersion={#ProductVersion}
VersionInfoVersion={#ProductVersion}.0
AppPublisher=CartoLite contributors
AppPublisherURL=https://github.com/n30nex/CartoLite
AppSupportURL=https://github.com/n30nex/CartoLite/issues
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DefaultDirName={localappdata}\Programs\CartoLite
DisableDirPage=yes
DisableProgramGroupPage=yes
WizardStyle=modern dynamic
SetupIconFile=CartoLite\CartoLite.ico
UninstallDisplayIcon={app}\CartoLite.exe
OutputBaseFilename=CartoLite-Windows-{#ProductVersion}-x64-Setup
Compression=lzma2
SolidCompression=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#PublishDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{userprograms}\CartoLite"; Filename: "{app}\CartoLite.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\CartoLite"; Filename: "{app}\CartoLite.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\CartoLite.exe"; Description: "{cm:LaunchProgram,CartoLite}"; Flags: nowait postinstall skipifsilent
