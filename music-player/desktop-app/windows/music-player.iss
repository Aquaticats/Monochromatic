; Music Player setup for the current Windows account (D174).
; The name, mutex name and audio extensions are guarded by tests in
; src/identity_tests.rs and src/playback_tests.rs; the package build step
; passes the version with /DAppVersion=<version>.

#define AppName "Music Player"
#define AppMutexName "Monochromatic.MusicPlayer.Running"
#define AppExeName "music-player.exe"
#define AppPublisher "Monochromatic"

#ifndef AppVersion
  #error AppVersion is not defined. Call ISCC.exe with /DAppVersion=<version> (the package build step passes it).
#endif

#ifndef VersionInfoVersion
  #error VersionInfoVersion is not defined. Call ISCC.exe with /DVersionInfoVersion=<x.y.z.w> (the package build step derives the numeric version).
#endif

#ifndef SourceExe
  #define SourceExe "..\target\release\music-player.exe"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\..\dist"
#endif
#ifndef OutputBaseFilename
  #define OutputBaseFilename "music-player-setup"
#endif

[Setup]
AppId={{7E0C1B52-9C0B-4B7E-8B0E-2F6C1E0D9A11}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
VersionInfoVersion={#VersionInfoVersion}
VersionInfoProductVersion={#VersionInfoVersion}
VersionInfoProductTextVersion={#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={localappdata}\Programs\{#AppName}
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
ChangesAssociations=yes
AppMutex={#AppMutexName}
CloseApplications=yes
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\{#AppExeName}
SetupIconFile=..\asset\music-player.ico
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBaseFilename}
Compression=lzma2
SolidCompression=yes

#ifdef Arm64Build
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "{#AppExeName}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\{#AppName}"; Filename: "{app}\{#AppExeName}"

[Registry]
Root: HKCU; Subkey: "Software\Classes\Monochromatic.MusicPlayer.Song"; ValueType: string; ValueData: "Song"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Monochromatic.MusicPlayer.Song\DefaultIcon"; ValueType: string; ValueData: "{app}\{#AppExeName},0"
Root: HKCU; Subkey: "Software\Classes\Monochromatic.MusicPlayer.Song\Application"; ValueType: string; ValueName: "ApplicationName"; ValueData: "{#AppName}"
Root: HKCU; Subkey: "Software\Classes\Monochromatic.MusicPlayer.Song\shell\open\command"; ValueType: string; ValueData: """{app}\{#AppExeName}"" ""%1"""
Root: HKCU; Subkey: "Software\Classes\Monochromatic.MusicPlayer.Song\shell\open"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"
Root: HKCU; Subkey: "Software\Classes\CLSID\{{8F3B0F9E-6A5C-4D7E-9B35-2C4A7D1E6F20}"; ValueType: string; ValueData: "Music Player Drop Target"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\CLSID\{{8F3B0F9E-6A5C-4D7E-9B35-2C4A7D1E6F20}\LocalServer32"; ValueType: string; ValueData: """{app}\{#AppExeName}"" -Embedding"
Root: HKCU; Subkey: "Software\Classes\Monochromatic.MusicPlayer.Song\shell\open\DropTarget"; ValueType: string; ValueName: "CLSID"; ValueData: "{{8F3B0F9E-6A5C-4D7E-9B35-2C4A7D1E6F20}"
Root: HKCU; Subkey: "Software\Classes\.flac\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".flac"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.wav\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wav"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.wave\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wave"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.mp3\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mp3"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.ogg\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ogg"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.oga\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".oga"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.opus\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".opus"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.m4a\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m4a"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.m4b\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m4b"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mp4"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".webm"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mkv"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.mka\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mka"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.aac\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".aac"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.aiff\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".aiff"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.aif\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".aif"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Classes\.aifc\OpenWithProgids"; ValueType: string; ValueName: "Monochromatic.MusicPlayer.Song"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".aifc"; ValueData: "Monochromatic.MusicPlayer.Song"
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "{#AppName}"
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Plays the songs of a folder"
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "{#AppName}"; ValueData: "Software\Monochromatic\MusicPlayer\Capabilities"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Monochromatic\MusicPlayer"; Flags: uninsdeletekey

[Messages]
ConfirmUninstall=Are you sure you want to remove %1? Your settings and cache are kept.
UninstalledAll=%1 was removed from your computer. Your settings and cache were kept.
