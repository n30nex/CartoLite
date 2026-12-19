; package.ps1 supplies the native binary and a verified 1.0.0 file list.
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
UsePreviousAppDir=no
DisableDirPage=yes
DisableProgramGroupPage=yes
WizardStyle=modern dynamic
SetupIconFile=CartoLite.ico
UninstallDisplayIcon={app}\CartoLite.exe
; Do not let the old .NET uninstall log remove modified files on a later uninstall.
UninstallLogMode=overwrite
OutputBaseFilename=CartoLite-Windows-{#ProductVersion}-x64-Setup
Compression=lzma2
SolidCompression=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#PublishDir}\CartoLite.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\CartoLite"; Filename: "{app}\CartoLite.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\CartoLite"; Filename: "{app}\CartoLite.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\CartoLite.exe"; Description: "{cm:LaunchProgram,CartoLite}"; Flags: nowait postinstall skipifsilent

[Code]
const
  AppKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\org.canadaverse.cartolite.windows_is1';
var
  IsLegacyUpgrade: Boolean;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  { The app uses its installed profile only at this location. }
  if CompareText(ExpandConstant('{app}'), ExpandConstant('{localappdata}\Programs\CartoLite')) <> 0 then
    Result := 'CartoLite Setup requires the default installation folder. For other folders, use the portable executable.';
end;

procedure RemoveLegacyFile(const RelativePath, ExpectedHash: String);
var
  Root, FileName, Part: String;
  Entry: TFindRec;
begin
  Root := ExpandConstant('{app}');
  FileName := AddBackslash(Root) + RelativePath;
  Part := FileName;
  { Skip missing files, junctions and links, including directory ancestors. }
  while True do begin
    if not FindFirst(Part, Entry) then Exit;
    FindClose(Entry);
    if (Entry.Attributes and FILE_ATTRIBUTE_REPARSE_POINT) <> 0 then Exit;
    if Part = Root then Break;
    Part := ExtractFileDir(Part);
    if Length(Part) < Length(Root) then Exit;
  end;
  try
    if CompareText(GetSHA256OfFile(FileName), ExpectedHash) <> 0 then Exit;
    if not DeleteFile(FileName) then Exit;
    Part := ExtractFileDir(FileName);
    while Length(Part) > Length(Root) do begin
      if not RemoveDir(Part) then Break;
      Part := ExtractFileDir(Part);
    end;
  except
    Log('Could not clean up legacy file: ' + RelativePath);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  OldVersion, OldPath: String;
begin
  if CurStep = ssInstall then
    IsLegacyUpgrade :=
      RegQueryStringValue(HKCU, AppKey, 'DisplayVersion', OldVersion) and (OldVersion = '1.0.0') and
      RegQueryStringValue(HKCU, AppKey, 'Inno Setup: App Path', OldPath) and
      (CompareText(OldPath, ExpandConstant('{app}')) = 0);

  if (CurStep = ssPostInstall) and IsLegacyUpgrade then begin
#include LegacyCleanup
  end;
end;
