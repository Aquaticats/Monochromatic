/**
 Unit tests for the texts a ReactOS guest is built and driven with: the command
 file a command runs from, the boot CD's two files and how they are written in
 place, the first logon's command file and INF, the line-at-a-time shell's
 helpers, and the command that names a guest. No machine is started.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  agentLoopCommandFile,
  changesFolder,
  createExecMarker,
  firstLogonCommandFile,
  installedLoaderMenu,
  lastPrintedLine,
  NOTHING_PRINTED,
  onlyOffsetOf,
  paddedReplacement,
  quietDevicesInf,
  REACTOS_COMMAND_FOLDER,
  REACTOS_TEMPLATE_COMPUTER_NAME,
  reactosCommandFileArgs,
  reactosCommandFilePath,
  reactosCommandFileText,
  reactosNamingCommand,
  reactosRemovalArgs,
  reactosSetupLoaderMenu,
  reactosUnattendedAnswers,
  shellLineCommand,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Line ending every text a ReactOS guest reads is written with.
 */
const CRLF = '\r\n';

/**
 Longest computer name ReactOS takes.
 */
const COMPUTER_NAME_LENGTH = 15;

await describe({
  name: '',
  children: [
    describe({
      name: reactosCommandFileText.name,
      children: [
        it({
          name: 'prints the marker first, calls the command as a label and exits with its status',
          fn: async () => {
            const marker = createExecMarker();
            expect(reactosCommandFileText({ command: 'ver', marker, },),).toBe(
              ['@echo off', `echo ${marker}`, 'call :mvm_command', 'exit %errorlevel%', ':mvm_command', 'ver', '',].join(CRLF,),
            );
          },
        },),
        it({
          name: 'writes a command of several lines with CRLF, whatever ending it came with',
          fn: async () => {
            const text = reactosCommandFileText({ command: 'cd C:\\\r\ndir\nver', marker: createExecMarker(), },);
            expect(
              text.endsWith(['cd C:\\', 'dir', 'ver', '',].join(CRLF,),),
            ).toBe(true,);
            expect(text.replaceAll(CRLF, '',).includes('\n',),).toBe(false,);
          },
        },),
        it({
          name: 'keeps quotes and percent signs as typed, for cmd.exe to read',
          fn: async () => {
            expect(reactosCommandFileText({ command: 'echo "a b" 50%%', marker: createExecMarker(), },),).toContain('echo "a b" 50%%',);
          },
        },),
      ],
    },),
    describe({
      name: reactosCommandFilePath.name,
      children: [
        it({
          name: 'names a file of its own per marker under the command folder',
          fn: async () => {
            const first = createExecMarker();
            const second = createExecMarker();
            expect(reactosCommandFilePath(first,),).toBe(`${REACTOS_COMMAND_FOLDER}\\${first}.cmd`,);
            expect(reactosCommandFilePath(first,),).not.toBe(reactosCommandFilePath(second,),);
          },
        },),
      ],
    },),
    describe({
      name: 'the launches',
      children: [
        it({
          name: 'runs the command file with cmd.exe and no AutoRun',
          fn: async () => {
            expect(reactosCommandFileArgs(String.raw`C:\x.cmd`,),).toEqual({ arg: ['/d', '/c', String.raw`C:\x.cmd`,], path: 'cmd.exe', },);
          },
        },),
        it({
          name: 'removes the file after printing a marker of its own, with no blank before the ampersand',
          fn: async () => {
            const marker = createExecMarker();
            expect(reactosRemovalArgs({ file: String.raw`C:\x.cmd`, marker, },).arg,).toEqual(['/d', '/c', `echo ${marker}& del /q C:\\x.cmd`,],);
          },
        },),
      ],
    },),
    describe({
      name: 'the boot CD',
      children: [
        it({
          name: 'boots setup at once with debugging off and setup\'s own options replaced',
          fn: async () => {
            const menu = reactosSetupLoaderMenu();
            expect(menu,).toContain('DefaultOS=Setup',);
            expect(menu,).toContain('TimeOut=0',);
            expect(menu,).toContain('Options=/SIFOPTIONSOVERRIDE /NODEBUG',);
            expect(menu.split(CRLF,).length,).toBeGreaterThan(1,);
          },
        },),
        it({
          name: 'answers setup unattended and runs the first-logon command file from any CD drive',
          fn: async () => {
            const answers = reactosUnattendedAnswers();
            expect(answers,).toContain('UnattendSetupEnabled = yes',);
            expect(answers,).toContain(`ComputerName="${REACTOS_TEMPLATE_COMPUTER_NAME}"`,);
            expect(answers,).toContain(String.raw`if exist %d:\MVMSETUP.CMD %d:\MVMSETUP.CMD`,);
            expect(REACTOS_TEMPLATE_COMPUTER_NAME.length,).toBeLessThanOrEqual(COMPUTER_NAME_LENGTH,);
          },
        },),
        it({
          name: 'pads a shorter replacement with blank lines to the old length',
          fn: async () => {
            const padded = paddedReplacement({ length: 9, text: 'ab', what: 'x', },);
            expect(padded.length,).toBe(9,);
            expect(padded.toString('latin1',),).toBe(`ab${CRLF}${CRLF}${CRLF}\r`,);
          },
        },),
        it({
          name: 'refuses a replacement longer than the old file',
          fn: async () => {
            expect(() => paddedReplacement({ length: 1, text: 'ab', what: 'freeldr.ini', },),).toThrow('longer than the 1',);
          },
        },),
        it({
          name: 'finds a file that occurs once, and refuses one that occurs nowhere or twice',
          fn: async () => {
            const original = Buffer.from('menu',);
            expect(onlyOffsetOf({ iso: Buffer.from('..menu..',), original, what: 'x', },),).toBe(2,);
            expect(() => onlyOffsetOf({ iso: Buffer.from('....',), original, what: 'x', },),).toThrow('not found',);
            expect(() => onlyOffsetOf({ iso: Buffer.from('menu menu',), original, what: 'x', },),).toThrow('more than once',);
          },
        },),
      ],
    },),
    describe({
      name: 'the first logon',
      children: [
        it({
          name: 'copies every file, keeps hard errors off the screen, starts the agent at logon and shuts down last',
          fn: async () => {
            const text = firstLogonCommandFile([{ cdName: 'F01.BIN', guestPath: String.raw`C:\mvm\qemu-ga.exe`, },],);
            const lines = text.split(CRLF,);
            expect(lines,).toContain(String.raw`copy /y %mvm_cd%\F01.BIN C:\mvm\qemu-ga.exe`,);
            expect(text,).toContain('/v ErrorMode /t REG_DWORD /d 2',);
            expect(text,).toContain(String.raw`CurrentVersion\Run /v mvmagent`,);
            expect(lines.at(-2,),).toBe('shutdown -s -t 0',);
          },
        },),
        it({
          name: 'answers the three quiet devices with an install section and no services section',
          fn: async () => {
            const inf = quietDevicesInf();
            expect(inf,).toContain(String.raw`ACPI\QEMU0002`,);
            expect(inf,).toContain(String.raw`PCI\VEN_1AF4&DEV_1002&SUBSYS_00051AF4&REV_00`,);
            expect(inf,).toContain(String.raw`{6FDE7547-1B65-48ae-B628-80BE62016026}\VIOSerialPort`,);
            expect(inf,).not.toContain('AddService',);
            expect(inf,).not.toContain('.Services',);
          },
        },),
        it({
          name: 'keeps the installed system\'s boot free of the debugger',
          fn: async () => {
            expect(installedLoaderMenu(),).toContain('Options=/FASTDETECT /NODEBUG',);
            expect(agentLoopCommandFile(),).toContain('goto again',);
          },
        },),
      ],
    },),
    describe({
      name: 'the shell',
      children: [
        ...['cd ..', 'CD\\', 'cd.', 'chdir C:\\', 'pushd C:\\', 'popd', 'D:',].map(function changes(line,) {
          return it({
            name: `reads ${line} as a line that may change the folder`,
            fn: async () => {
              expect(changesFolder(line,),).toBe(true,);
            },
          },);
        },),
        ...['dir', 'cdrom', 'echo cd', String.raw`D:\x.exe`,].map(function keeps(line,) {
          return it({
            name: `reads ${line} as a line that keeps the folder`,
            fn: async () => {
              expect(changesFolder(line,),).toBe(false,);
            },
          },);
        },),
        it({
          name: 'runs a line from the working folder, and prints the folder after one that may change it',
          fn: async () => {
            expect(shellLineCommand({ folder: String.raw`C:\Program Files`, line: 'dir', },),).toBe('cd /d C:\\Program Files\ndir',);
            expect(shellLineCommand({ folder: 'C:\\', line: 'cd ReactOS', },),).toBe('cd /d C:\\\ncd ReactOS\ncd',);
          },
        },),
        it({
          name: 'reads the last line that holds anything, or says nothing was printed',
          fn: async () => {
            expect(lastPrintedLine('a\r\nC:\\ReactOS\r\n\r\n',),).toBe(String.raw`C:\ReactOS`,);
            expect(lastPrintedLine('',),).toBe(NOTHING_PRINTED,);
          },
        },),
      ],
    },),
    describe({
      name: reactosNamingCommand.name,
      children: [
        it({
          name: 'writes the computer name in upper case, cut to fifteen, and the host name whole',
          fn: async () => {
            const command = reactosNamingCommand('reactos-acceptance-01',);
            expect(command,).toContain(`/d ${'REACTOS-ACCEPTANCE-01'.slice(0, COMPUTER_NAME_LENGTH,)} /f`,);
            expect(command,).toContain('/v Hostname /t REG_SZ /d reactos-acceptance-01 /f',);
            expect(command,).toContain('ActiveComputerName',);
          },
        },),
      ],
    },),
  ],
},);
