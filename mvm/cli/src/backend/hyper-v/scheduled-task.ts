/**
 The scheduled task on the Windows host that ends one machine at its deadline,
 made with the machine and gone with it.

 The task is named by the machine's own Hyper-V identifier, never by its name,
 and its action names that identifier too, so a task can end only the machine
 it was made for.

 The task settings are built with `New-ScheduledTaskSettingsSet`,
 whose switches are the opposite sense of the properties it returns:
 `-AllowStartIfOnBatteries` sets `DisallowStartIfOnBatteries` to `$false`, and
 `-DontStopIfGoingOnBatteries` sets `StopIfGoingOnBatteries` to `$false`.
 The settings object has no `AllowStartIfOnBatteries` property at all: reading
 that name back answers `$null`, which prints as `False` and is why the trial
 read `AllowStartIfOnBatteries` as `False` after setting
 `-AllowStartIfOnBatteries`
 ([New-ScheduledTaskSettingsSet](https://learn.microsoft.com/en-us/powershell/module/scheduledtasks/new-scheduledtasksettingsset?view=windowsserver2025-ps),
 and the property list `Get-ScheduledTask` returns, read on the host
 2026-12-25: `DisallowStartIfOnBatteries`, `StopIfGoingOnBatteries`,
 `StartWhenAvailable`, and no `AllowStartIfOnBatteries`).
 The right values to read are `DisallowStartIfOnBatteries : False` and
 `StopIfGoingOnBatteries : False`.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';

//region Constants

/**
 Tasks mvm makes carry this prefix, followed by the machine's own identifier.
 */
export const DEADLINE_TASK_NAME_PREFIX = 'mvm-deadline-';

//endregion Constants

//region Names

/**
 Name of the deadline task for one machine, from its Hyper-V identifier.

 @param machineId - Hyper-V identifier of the machine

 @returns task name

 @example
 ```ts
 deadlineTaskName('abc-123'); // 'mvm-deadline-abc-123'
 ```
 */
export function deadlineTaskName(machineId: string,): string {
  return `${DEADLINE_TASK_NAME_PREFIX}${machineId}`;
}

//endregion Names

//region Settings

/**
 The settings flags of a deadline task: it also starts on battery, is not
 stopped when the computer goes on battery, catches up after a sleep that
 covered its time, and is deleted by Windows once its end has passed.
 */
export const DEADLINE_TASK_SETTINGS_SWITCHES = '-AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable -DeleteExpiredTaskAfter (New-TimeSpan -Hours 1)';

/**
 Days after its time a deadline task ends for good. A machine that is ended in
 the ordinary way takes its task along; one whose maker was cut off, or whose
 folder went first, left a task that nobody removed: thirteen stood on
 2026-12-31. A week lets a computer that slept over the time still end the
 machine when it wakes.
 */
const DEADLINE_TASK_KEPT_DAYS = 7;

/**
 What a task's settings read back, in positive sense.
 */
export type DeadlineTaskSettings = {
  readonly allowStartIfOnBatteries: boolean;
  readonly dontStopIfGoingOnBatteries: boolean;
  readonly startWhenAvailable: boolean;
};

/**
 Parses the settings a read-back script printed (`Name : value` lines of
 `DisallowStartIfOnBatteries`, `StopIfGoingOnBatteries`, `StartWhenAvailable`).

 @param text - read-back output

 @returns settings in positive sense

 @throws Error when one of the three properties is absent

 @example
 ```ts
 parseDeadlineTaskSettings('DisallowStartIfOnBatteries : False\nStopIfGoingOnBatteries : False\nStartWhenAvailable : True\n');
 ```
 */
export function parseDeadlineTaskSettings(text: string,): DeadlineTaskSettings {
  /**
   Values read by property name.
   */
  const values = new Map<string, boolean>();
  for (const line of text.split('\n',)) {
    /**
     Key and value parts of one line.
     */
    const parts = line.split(':',);
    if (parts.length < 2) {
      continue;
    }
    /**
     Property name without spaces.
     */
    const name = (parts[0] ?? '')
      .trim();
    /**
     Property value without spaces.
     */
    const value = (parts.slice(1,)
      .join(':',))
      .trim()
      .toLowerCase();
    if ((value === 'true') || (value === 'false')) {
      values.set(
        name,
        value === 'true',
      );
    }
  }
  /**
   Property the settings object names in negative sense.
   */
  const disallow = values.get('DisallowStartIfOnBatteries',);
  if (disallow === undefined) {
    throw new Error('the task settings read back no DisallowStartIfOnBatteries property',);
  }
  /**
   Property the settings object names in negative sense.
   */
  const stop = values.get('StopIfGoingOnBatteries',);
  if (stop === undefined) {
    throw new Error('the task settings read back no StopIfGoingOnBatteries property',);
  }
  /**
   Whether the task catches up after a sleep.
   */
  const startWhenAvailable = values.get('StartWhenAvailable',);
  if (startWhenAvailable === undefined) {
    throw new Error('the task settings read back no StartWhenAvailable property',);
  }
  return {
    allowStartIfOnBatteries: !disallow,
    dontStopIfGoingOnBatteries: !stop,
    startWhenAvailable,
  };
}

//endregion Settings

//region PowerShell

/**
 PowerShell that registers the deadline task for one machine, hidden, as
 SYSTEM, running the destroy script at the deadline, with the settings that let
 it run on battery and catch up after sleep.

 @param machineId - Hyper-V identifier of the machine the task ends

 @param deadlineIso - ISO 8601 deadline the trigger fires at

 @param destroyScriptPath - script on the host that ends the machine by identifier

 @param workingFolder - folder the destroy script runs from

 @returns PowerShell statements

 @example
 ```ts
 const script = registerDeadlineTaskScript({ machineId: 'abc', deadlineIso: '2026-12-25T22:00:00Z', destroyScriptPath: 'C:\\ProgramData\\mvm\\a\\destroy.ps1', workingFolder: 'C:\\ProgramData\\mvm\\a' });
 ```
 */
export function registerDeadlineTaskScript({
  deadlineIso,
  destroyScriptPath,
  machineId,
  workingFolder,
}: {
  readonly deadlineIso: string;
  readonly destroyScriptPath: string;
  readonly machineId: string;
  readonly workingFolder: string;
},): string {
  /**
   Task name built from the machine's own identifier.
   */
  const taskName = deadlineTaskName(machineId,);
  return [
    '$ErrorActionPreference = \'Stop\'',
    `$mvmAction = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument ${powerShellSingleQuoted(`-NoProfile -NonInteractive -ExecutionPolicy Bypass -File ${destroyScriptPath} -MachineId ${machineId}`,)} -WorkingDirectory ${powerShellSingleQuoted(workingFolder,)}`,
    `$mvmTrigger = New-ScheduledTaskTrigger -Once -At ([DateTime]::Parse(${powerShellSingleQuoted(deadlineIso,)}, [Globalization.CultureInfo]::InvariantCulture, [Globalization.DateTimeStyles]::RoundtripKind).ToLocalTime())`,
    `$mvmTrigger.EndBoundary = [DateTime]::Parse($mvmTrigger.StartBoundary, [Globalization.CultureInfo]::InvariantCulture).AddDays(${String(DEADLINE_TASK_KEPT_DAYS,)}).ToUniversalTime().ToString("yyyy-MM-dd'T'HH:mm:ss'Z'")`,
    `$mvmSettings = New-ScheduledTaskSettingsSet ${DEADLINE_TASK_SETTINGS_SWITCHES}`,
    `Register-ScheduledTask -TaskName ${powerShellSingleQuoted(taskName,)} -Action $mvmAction -Trigger $mvmTrigger -Settings $mvmSettings -User 'SYSTEM' -RunLevel Highest -Force | Out-Null`,
    `Write-Output 'REGISTERED'`,
  ]
    .join('\n',);
}

/**
 PowerShell that prints the three settings properties of one task, so the caller
 checks the values the settings object really carries.

 @param machineId - Hyper-V identifier of the machine the task ends

 @returns PowerShell statements

 @example
 ```ts
 const script = readDeadlineTaskSettingsScript({ machineId: 'abc' });
 ```
 */
export function readDeadlineTaskSettingsScript({ machineId, }: { readonly machineId: string; },): string {
  /**
   Task name built from the machine's own identifier.
   */
  const taskName = powerShellSingleQuoted(deadlineTaskName(machineId,),);
  return [
    `$mvmSettings = (Get-ScheduledTask -TaskName ${taskName}).Settings`,
    'Write-Output ("DisallowStartIfOnBatteries : " + $mvmSettings.DisallowStartIfOnBatteries)',
    'Write-Output ("StopIfGoingOnBatteries : " + $mvmSettings.StopIfGoingOnBatteries)',
    'Write-Output ("StartWhenAvailable : " + $mvmSettings.StartWhenAvailable)',
  ]
    .join('\n',);
}

/**
 PowerShell that removes one machine's deadline task, doing nothing when it
 stands not there.

 @param machineId - Hyper-V identifier of the machine the task ends

 @returns PowerShell statements

 @example
 ```ts
 const script = removeDeadlineTaskScript({ machineId: 'abc' });
 ```
 */
export function removeDeadlineTaskScript({ machineId, }: { readonly machineId: string; },): string {
  /**
   Task name built from the machine's own identifier.
   */
  const taskName = powerShellSingleQuoted(deadlineTaskName(machineId,),);
  return `Unregister-ScheduledTask -TaskName ${taskName} -Confirm:$false -ErrorAction SilentlyContinue | Out-Null`;
}

//endregion PowerShell
