/**
 The Hyper-V backend's own pieces: the maker identity written into the attempt
 folder, the deadline task's battery settings, and the clean-up of a cut-off
 create, which must wait for the maker process before it looks for a machine.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createMachineScript,
  cutOffCreateCleared,
  cutOffCreateCleanUpScript,
  deadlineDestroyScript,
  DEADLINE_TASK_SETTINGS_SWITCHES,
  deadlineTaskName,
  DEFAULT_LINUX_DISK_GIB,
  endMakerProcessScript,
  isSameMakerProcess,
  makerIdentityFirstActScript,
  makerIdentityPath,
  NOT_MAKER_IDENTITY,
  parseCutOffCreateOutcome,
  parseDeadlineTaskSettings,
  parseMakerIdentity,
  readDeadlineTaskSettingsScript,
  registerDeadlineTaskScript,
} from '../../../dist/final/node/index.mjs';

//region Fixtures

/**
 One attempt folder on the Windows host, shaped like the command that made it
 passes it.
 */
const ATTEMPT_FOLDER = String.raw`C:\ProgramData\mvm\m1-attempt-1`;

/**
 One machine identifier coupling the task and clean-up, a made-up value because
 Hyper-V identifiers are random per machine and stand for no program output.
 */
const MACHINE_ID = '00000000-0000-0000-0000-000000000001';

//endregion Fixtures

await describe({
  name: 'hyper-v maker identity, deadline task and cut-off clean-up',
  children: [
    it({
      name: 'gives the Linux machine the shared default disk size, larger than its 3.5 GB base',
      fn: async () => {
        const script = createMachineScript({
          baseDiskPath: String.raw`C:\ProgramData\mvm\base\ubuntu.vhdx`,
          diskPath: String.raw`C:\ProgramData\mvm\web-1\disk.vhdx`,
          folder: String.raw`C:\ProgramData\mvm\web-1`,
          machineName: 'mvm-web-1',
          memoryGiB: 2,
          seedPath: String.raw`C:\ProgramData\mvm\web-1\seed.iso`,
          vcpus: 2,
        },);
        expect(script,).toContain(`-SizeBytes ${String(DEFAULT_LINUX_DISK_GIB,)}GB`,);
        expect(script,).toContain(String.raw`-Differencing -ParentPath 'C:\ProgramData\mvm\base\ubuntu.vhdx'`,);
      },
    },),
    it({
      name: 'writes pid and start time into the attempt folder as the maker first act',
      fn: async () => {
        expect(makerIdentityPath(ATTEMPT_FOLDER,),).toBe(`${ATTEMPT_FOLDER}\\maker.json`,);
        const script = makerIdentityFirstActScript({ folder: ATTEMPT_FOLDER, },);
        const folderAt = script.indexOf('New-Item -ItemType Directory',);
        const writeAt = script.indexOf('[System.IO.File]::WriteAllText',);
        expect(folderAt,).toBeGreaterThanOrEqual(0,);
        expect(writeAt,).toBeGreaterThan(folderAt,);
        expect(script,).toContain('$PID',);
        expect(script,).toContain('StartTime',);
        expect(script,).toContain('maker.json',);
      },
    },),
    it({
      name: 'parses a maker identity and refuses one without pid or start time',
      fn: async () => {
        expect(parseMakerIdentity('{"pid":42,"startTime":"2026-12-25T21:00:00.0000000Z"}',),).toEqual({
          pid: 42,
          startTime: '2026-12-25T21:00:00.0000000Z',
        },);
        expect(parseMakerIdentity('{"startTime":"t"}',),).toBe(NOT_MAKER_IDENTITY,);
        expect(parseMakerIdentity('{"pid":0,"startTime":"t"}',),).toBe(NOT_MAKER_IDENTITY,);
        expect(parseMakerIdentity('{"pid":1.5,"startTime":"t"}',),).toBe(NOT_MAKER_IDENTITY,);
        expect(parseMakerIdentity('{"pid":4,"startTime":""}',),).toBe(NOT_MAKER_IDENTITY,);
        expect(parseMakerIdentity('not json',),).toBe(NOT_MAKER_IDENTITY,);
      },
    },),
    it({
      name: 'treats a reused process number as another process',
      fn: async () => {
        expect(isSameMakerProcess({
          identity: {
            pid: 42,
            startTime: 't1',
          },
          running: {
            pid: 42,
            startTime: 't1',
          },
        },),).toBe(true,);
        expect(isSameMakerProcess({
          identity: {
            pid: 42,
            startTime: 't1',
          },
          running: {
            pid: 42,
            startTime: 't2',
          },
        },),).toBe(false,);
        expect(isSameMakerProcess({
          identity: {
            pid: 42,
            startTime: 't1',
          },
          running: {
            pid: 43,
            startTime: 't1',
          },
        },),).toBe(false,);
      },
    },),
    it({
      name: 'ends the maker process only while its start time matches and reports it gone or left',
      fn: async () => {
        const script = endMakerProcessScript({
          folder: ATTEMPT_FOLDER,
          waitMilliseconds: 5_000,
        },);
        expect(script,).toContain('maker.json',);
        expect(script,).toContain('StartTime',);
        const matchAt = script.indexOf('-ne $mvmMaker.startTime',);
        const stopAt = script.indexOf('Stop-Process',);
        expect(matchAt,).toBeGreaterThanOrEqual(0,);
        expect(stopAt,).toBeGreaterThan(matchAt,);
        expect(script,).toContain("MAKER_GONE",);
        expect(script,).toContain("MAKER_LEFT",);
      },
    },),
    it({
      name: 'makes the deadline task of the machine identifier with battery start and catch-up',
      fn: async () => {
        expect(deadlineTaskName(MACHINE_ID,),).toBe(`mvm-deadline-${MACHINE_ID}`,);
        const script = registerDeadlineTaskScript({
          deadlineIso: '2026-12-25T22:00:00Z',
          destroyScriptPath: String.raw`C:\ProgramData\mvm\m1-attempt-1\destroy.ps1`,
          machineId: MACHINE_ID,
          workingFolder: ATTEMPT_FOLDER,
        },);
        expect(script,).toContain(DEADLINE_TASK_SETTINGS_SWITCHES,);
        expect(script,).toContain('-AllowStartIfOnBatteries',);
        expect(script,).toContain('-DontStopIfGoingOnBatteries',);
        expect(script,).toContain('-StartWhenAvailable',);
        // Windows deletes the task by itself only when it has both: an end, and the wish to go after it.
        expect(script,).toContain('$mvmTrigger.EndBoundary = ',);
        expect(script,).toContain('-DeleteExpiredTaskAfter ',);
        expect(script,).toContain(`mvm-deadline-${MACHINE_ID}`,);
        expect(script,).toContain('-User \'SYSTEM\'',);
        const read = readDeadlineTaskSettingsScript({ machineId: MACHINE_ID, },);
        expect(read,).toContain('DisallowStartIfOnBatteries',);
        expect(read,).toContain('StopIfGoingOnBatteries',);
        expect(read,).not.toContain('AllowStartIfOnBatteries',);
      },
    },),
    it({
      name: 'makes the deadline destroy script without touching notes.json',
      fn: async () => {
        const script = deadlineDestroyScript({
          folder: ATTEMPT_FOLDER,
          machineId: MACHINE_ID,
        },);
        expect(script,).not.toContain('notes.json',);
        expect(script,).not.toContain('mvmNotes',);
        expect(script,).toContain('Remove-VM',);
        expect(script,).toContain('Remove-Item',);
        expect(script,).toContain('Remove-Item -LiteralPath $mvmFolder',);
      },
    },),
    it({
      name: 'reads battery start and stop from the negative-sense properties the settings object has',
      fn: async () => {
        const settings = parseDeadlineTaskSettings([
          'DisallowStartIfOnBatteries : False',
          'StopIfGoingOnBatteries : False',
          'StartWhenAvailable : True',
          '',
        ]
          .join('\n',),);
        expect(settings,).toEqual({
          allowStartIfOnBatteries: true,
          dontStopIfGoingOnBatteries: true,
          startWhenAvailable: true,
        },);
        let refused: unknown;
        try {
          parseDeadlineTaskSettings('StopIfGoingOnBatteries : False\nStartWhenAvailable : True\n',);
        }
        catch (error: unknown) {
          refused = error;
        }
        expect(String(refused,),).toContain('DisallowStartIfOnBatteries',);
      },
    },),
    it({
      name: 'ends the maker process before any look for a machine left by a cut-off create',
      fn: async () => {
        const script = cutOffCreateCleanUpScript({
          folder: ATTEMPT_FOLDER,
          machineId: MACHINE_ID,
          settleMilliseconds: 1_000,
          waitMilliseconds: 5_000,
        },);
        const endMakerAt = script.indexOf("Write-Output 'MAKER_GONE'",);
        const firstLookAt = script.indexOf('Get-VM | Where-Object',);
        expect(endMakerAt,).toBeGreaterThanOrEqual(0,);
        expect(firstLookAt,).toBeGreaterThan(endMakerAt,);
        expect(script,).toContain('Stop-VM -VM $mvmMachine -Force -TurnOff',);
        expect(script,).toContain('Remove-VM -VM',);
        expect(script,).toContain('Unregister-ScheduledTask',);
        expect(script,).not.toContain('Get-VM -Name',);
        const outcome = parseCutOffCreateOutcome([
          'MAKER_GONE',
          `MACHINE ${MACHINE_ID}`,
          'FOLDER_GONE',
          '',
        ]
          .join('\n',),);
        expect(outcome,).toEqual({
          folderGone: true,
          machines: [MACHINE_ID,],
          makerGone: true,
        },);
        expect(cutOffCreateCleared({
          folderGone: true,
          machines: [],
          makerGone: true,
        },),).toBe(true,);
        expect(cutOffCreateCleared({
          folderGone: true,
          machines: [MACHINE_ID,],
          makerGone: true,
        },),).toBe(false,);
        expect(cutOffCreateCleared({
          folderGone: true,
          machines: [],
          makerGone: false,
        },),).toBe(false,);
      },
    },),
  ],
},);
