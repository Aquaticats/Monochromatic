/**
 The CD the ReactOS install machine's first logon reads: the guest agent, the
 serial driver it answers through, the answers for three devices that need no
 driver, the boot menu the installed system keeps, and the command file that puts
 them in place and shuts the machine down.

 The CD is written by mvm's own ISO writer (`iso9660.ts`), which gives no long
 names, so every file has an upper-case name of eight and three letters on the CD
 and the command file copies it to its real name. ReactOS read such a CD on
 2026-12-18 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`).

 @module
 */

import { readFile, } from 'node:fs/promises';

import { createIso, } from './iso9660.ts';
import { REACTOS_COMMAND_FOLDER, } from './reactos-command-file.ts';
import type { CarriedFile, } from './reactos-guest-files.ts';

//region The texts

/**
 Line ending `cmd.exe` and ReactOS's INF reader take.
 */
const CRLF = '\r\n';

/**
 Folder in the guest that holds the agent.
 */
const AGENT_FOLDER = String.raw`C:\mvm`;

/**
 Name on the CD of the command file the first logon runs; the answer file looks
 for it on every CD drive (`reactos-boot-iso.ts`).
 */
export const FIRST_LOGON_COMMAND_FILE = 'MVMSETUP.CMD';

/**
 The boot menu the installed system keeps: ReactOS at once, with debugging off.
 Setup writes a menu whose default entry of a debug build stalls a long time
 sending to a kernel debugger on the first serial port (`base/setup/lib/bootsup.c`
 at commit `a9f9b6b`;
 `doc/troubleshooting/reactos-x64-debug-build-waits-for-a-kernel-debugger-on-com1.md`), and
 every guest has a serial port.

 @returns the menu's text

 @example
 ```ts
 installedLoaderMenu(); // => '[FREELOADER]\r\nDefaultOS=ReactOS\r\n...'
 ```
 */
export function installedLoaderMenu(): string {
  return [
    '[FREELOADER]',
    'DefaultOS=ReactOS',
    'TimeOut=0',
    '',
    '[Display]',
    'TitleText=ReactOS',
    'MinimalUI=Yes',
    '',
    '[Operating Systems]',
    'ReactOS="ReactOS"',
    '',
    '[ReactOS]',
    'BootType=Windows2003',
    String.raw`SystemPath=multi(0)disk(0)rdisk(0)partition(1)\ReactOS`,
    'Options=/FASTDETECT /NODEBUG',
    '',
  ].join(CRLF,);
}

/**
 An INF that matches three QEMU devices to an install section with no service,
 so ReactOS installs them with no driver instead of asking on the screen.
 ReactOS's `SetupDiInstallDevice` accepts an install section with no services
 section. Windows's documented form, `AddService=,2`, also let these devices
 install in a probe, though the services call beneath it returns success with
 `ERROR_INVALID_PARAMETER` still set
 (`doc/troubleshooting/reactos-setupapi-fails-an-inf-whose-addservice-names-no-service.md`).
 With this file in place all three installed quietly on 2026-12-18.

 @returns the INF's text

 @example
 ```ts
 quietDevicesInf(); // => '; mvm: ...\r\n[Version]\r\n...'
 ```
 */
export function quietDevicesInf(): string {
  return [
    '; mvm: lets ReactOS install three QEMU devices that need no driver, so no wizard waits on the screen.',
    '[Version]',
    'Signature="$Windows NT$"',
    'Class=System',
    'ClassGuid={4d36e97d-e325-11ce-bfc1-08002be10318}',
    'Provider=%Mvm%',
    'DriverVer=12/18/2026,1.0.0.0',
    '',
    '[Manufacturer]',
    '%Mvm%=Mvm,NTamd64',
    '',
    '[Mvm.NTamd64]',
    String.raw`%QemuFirmwareConfiguration%=MvmNoDriver,ACPI\QEMU0002`,
    String.raw`%VirtioBalloon%=MvmNoDriver,PCI\VEN_1AF4&DEV_1002&SUBSYS_00051AF4&REV_00`,
    String.raw`%VirtioSerialPort%=MvmNoDriver,{6FDE7547-1B65-48ae-B628-80BE62016026}\VIOSerialPort`,
    '',
    '[MvmNoDriver]',
    '',
    '[Strings]',
    'Mvm="mvm"',
    'QemuFirmwareConfiguration="QEMU firmware configuration"',
    'VirtioBalloon="VirtIO memory balloon"',
    'VirtioSerialPort="VirtIO serial port"',
    '',
  ].join(CRLF,);
}

/**
 The command file that keeps the agent running: it starts the agent again a few
 seconds after it ends.

 @returns the file's text

 @example
 ```ts
 agentLoopCommandFile(); // => '@echo off\r\n:again\r\n...'
 ```
 */
export function agentLoopCommandFile(): string {
  return [
    '@echo off',
    ':again',
    `${AGENT_FOLDER}\\qemu-ga.exe -l ${AGENT_FOLDER}\\qemu-ga.log`,
    'ping -n 3 127.0.0.1 > nul',
    'goto again',
    '',
  ].join(CRLF,);
}

//endregion The texts

//region The CD

/**
 One file on the CD: its name there, where the first logon copies it, and its
 bytes.
 */
type CdFile = {
  readonly bytes: Uint8Array;
  readonly cdName: string;
  readonly guestPath: string;
};

/**
 The command file the first logon runs: copy every file to its place, stop
 hard-error dialogs from holding a command, start the agent at every logon,
 and shut down.

 `ErrorMode` 2 makes a program that cannot start return an error instead of
 showing a dialog box nobody closes, measured on 2026-12-18 with a 32-bit program,
 which 64-bit ReactOS refuses. The agent is started from the logon, not as a
 service, so a graphical program a command starts appears on the screen.

 @param files - every other file on the CD

 @returns the file's text

 @example
 ```ts
 firstLogonCommandFile([{ bytes, cdName: 'F01.BIN', guestPath: 'C:\\mvm\\qemu-ga.exe' }]);
 ```
 */
export function firstLogonCommandFile(files: readonly Pick<CdFile, 'cdName' | 'guestPath'>[],): string {
  return [
    '@echo off',
    'set mvm_cd=%~d0',
    `mkdir ${AGENT_FOLDER}`,
    `mkdir ${REACTOS_COMMAND_FOLDER}`,
    String.raw`attrib -r -h -s C:\freeldr.ini`,
    ...files.map(function copyLine(file,) {
      return `copy /y %mvm_cd%\\${file.cdName} ${file.guestPath}`;
    },),
    String.raw`reg add HKLM\SYSTEM\CurrentControlSet\Control\Windows /v ErrorMode /t REG_DWORD /d 2 /f`,
    `reg add HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Run /v mvmagent /t REG_SZ /d "cmd.exe /c start /min ${AGENT_FOLDER}\\agent.cmd" /f`,
    'shutdown -s -t 0',
    '',
  ].join(CRLF,);
}

/**
 Builds the first-logon CD.

 @param agentFiles - the unpacked agent

 @param driverFiles - the unpacked serial driver

 @returns the ISO's bytes

 @example
 ```ts
 const iso = await firstLogonCd({ agentFiles, driverFiles });
 ```
 */
export async function firstLogonCd({
  agentFiles,
  driverFiles,
}: {
  readonly agentFiles: readonly CarriedFile[];
  readonly driverFiles: readonly CarriedFile[];
},): Promise<Uint8Array> {
  /**
   Encoder for the texts.
   */
  const encoder = new TextEncoder();
  /**
   Files read from the host, each given a numbered CD name.
   */
  const carried: readonly CdFile[] = await Promise.all([
    ...agentFiles.map(function toAgentFolder(file,) {
      return {
        ...file,
        guestPath: `${AGENT_FOLDER}\\${file.name}`,
      };
    },),
    ...driverFiles.map(function toDriverPlace(file,) {
      return {
        ...file,
        guestPath: file.name
          .endsWith('.inf',)
          ? `%SystemRoot%\\inf\\${file.name}`
          : (file.name
            .endsWith('.sys',) ? `%SystemRoot%\\system32\\drivers\\${file.name}` : `%SystemRoot%\\system32\\${file.name}`),
      };
    },),
  ].map(async function read(
    file: Readonly<CarriedFile & { readonly guestPath: string; }>,
    index: number,
  ): Promise<CdFile> {
    return {
      bytes: await readFile(file.hostPath,),
      cdName: `F${String(index + 1,)
        .padStart(
          2,
          '0',
        )}.BIN`,
      guestPath: file.guestPath,
    };
  },),);
  /**
   Files written from text.
   */
  const written: readonly CdFile[] = [
    {
      bytes: encoder.encode(agentLoopCommandFile(),),
      cdName: 'AGENT.CMD',
      guestPath: `${AGENT_FOLDER}\\agent.cmd`,
    },
    {
      bytes: encoder.encode(quietDevicesInf(),),
      cdName: 'MVMQUIET.INF',
      guestPath: String.raw`%SystemRoot%\inf\mvmquiet.inf`,
    },
    {
      bytes: encoder.encode(installedLoaderMenu(),),
      cdName: 'FREELDR.INI',
      guestPath: String.raw`C:\freeldr.ini`,
    },
  ];
  /**
   Every file the command file copies.
   */
  const copied = [
    ...carried,
    ...written,
  ];
  return createIso({
    files: [
      ...copied.map(function asIsoFile(file,) {
        return {
          data: file.bytes,
          name: file.cdName,
        };
      },),
      {
        data: encoder.encode(firstLogonCommandFile(copied,),),
        name: FIRST_LOGON_COMMAND_FILE,
      },
    ],
    volumeId: 'MVMSETUP',
  },);
}

//endregion The CD
