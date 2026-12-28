/**
 Reads every `.ps1` script file a PowerShell command runs.
 
 The command word itself, a dot-sourced path, or `pwsh -File` names the
 script; each file is read under the guard byte bound and judged with the
 same literal deletion checks as the command text.
 
 @module
 */

import { resolve, } from 'node:path';

import { readGuardFileText, } from './guard-file-read.ts';
import type { LiteralRmPathFinding, } from './literal-rm-path-finding.ts';
import type { PowerShellCommand, } from './powershell-command-events.ts';
import { powerShellProgramName, } from './powershell-nested-sources.ts';
import { readPowerShellCommands, } from './powershell-command-reader.ts';
import { findPowerShellDeletionFindings, } from './powershell-deletion-checks.ts';
import type { PowerShellWordToken, } from './powershell-token-types.ts';

/**
 Reads every script file a PowerShell command names as `<name>.ps1`.
 
 @param commands - commands whose words are inspected
 
 @param cwd - working folder relative paths resolve against
 
 @param homeFolder - account home folder for collapse comparison
 
 @param unreadReasons - reason list unread script text appends to
 
 @returns findings from script files in command order
 
 @example
 ```ts
 await scriptFileFindings({ commands, cwd: '/repo', homeFolder: '/home/me', unreadReasons: [] });
 ```
 */
export async function scriptFileFindings({
  commands,
  cwd,
  homeFolder,
  unreadReasons,
}: {
  readonly commands: readonly PowerShellCommand[];
  readonly cwd: string;
  readonly homeFolder: string;
  readonly unreadReasons: string[];
},): Promise<readonly LiteralRmPathFinding[]> {
  /**
   Script paths already scheduled for reading, so one file is read once.
   */
  const readPaths = new Set<string>();
  /**
   Findings from every script file read.
   */
  const findings: LiteralRmPathFinding[] = [];
  for (const command of commands) {
    /**
     First command word, which names the program or script.
     */
    const first = command.words
      .at(0,);
    if (first === undefined)
      continue;
    /**
     Lowercase first word value.
     */
    const firstLower = first.value
      .toLowerCase();
    /**
     Program name after its last path separator, lowercased.
     */
    const program = powerShellProgramName(first.value,);
    /**
     Script words this command runs.
     */
    const scriptWords: PowerShellWordToken[] = [];
    if (firstLower.endsWith('.ps1',)) {
      scriptWords.push(first,);
    }
    else if ((firstLower === '.') && (command.words[1] !== undefined)) {
      scriptWords.push(command.words[1],);
    }
    else if ((program === 'pwsh') || (program === 'pwsh.exe')
      || (program === 'powershell')
      || (program === 'powershell.exe')) {
      for (let index = 1; index
        < command.words
          .length; index += 1) {
        /**
         Argument word inspected for the -File option.
         */
        const argument = command.words[index];
        if (argument === undefined)
          break;
        /**
         Lowercase option or value text.
         */
        const lower = argument.value
          .toLowerCase();
        if ((lower === '-file') || (lower === '-f')
          || (lower === '--file')) {
          /**
           Script path following the -File option.
           */
          const value = command.words[index + 1];
          if (value !== undefined)
            scriptWords.push(value,);
          break;
        }
      }
    }
    for (const word of scriptWords) {
      if (word.expands) {
        unreadReasons.push('a script file path is computed at run time',);
        continue;
      }
      if (!word.value
        .toLowerCase()
        .endsWith('.ps1',))
        continue;
      /**
       Absolute path the word names from the working folder.
       */
      const path = resolve(
        cwd,
        word.value,
      );
      readPaths.add(path,);
    }
  }
  /**
   Reads of every script path, started together and kept in path order.
   */
  const reads = await Promise.all([...readPaths,]
    .map(async function readScript(path,): Promise<{
      readonly path: string;
      readonly read: Awaited<ReturnType<typeof readGuardFileText>>;
    }> {
      return {
        path,
        read: await readGuardFileText({ path, },),
      };
    },));
  for (const {
    path,
    read,
  } of reads) {
    if (read.outcome !== 'read-whole')
      continue;
    /**
     PowerShell read of the script text.
     */
    const script = readPowerShellCommands({ source: read.text, },);
    for (const reason of script.unreadReasons)
      unreadReasons.push(`script ${path}: ${reason}`,);
    /**
     Commands the script read.
     */
    const scriptCommands = script.events
      .flatMap(function commandOf(event,): readonly PowerShellCommand[] {
        return event.kind === 'command' ? [event.command,] : [];
      },);
    findings.push(...findPowerShellDeletionFindings({
      commands: scriptCommands,
      homeFolder,
      file: path,
    },),);
  }
  return findings;
}
