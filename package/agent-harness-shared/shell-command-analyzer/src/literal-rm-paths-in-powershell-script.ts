/**
 Reads the deletion commands in one PowerShell script that break the literal-path rule.

 The script is read with the same PowerShell 7 lexer the Claude Code tool guard uses,
 so a script file and a tool call are judged by one reader.

 @module
 */

import type { LiteralRmPathFinding, } from './literal-rm-path-finding.ts';
import { findPowerShellDeletionFindings, } from './powershell-deletion-checks.ts';
import type { PowerShellCommand, } from './powershell-command-events.ts';
import { readPowerShellCommands, } from './powershell-command-reader.ts';

//region Reads

/**
 Reads every deletion in one PowerShell script that breaks the literal-path rule.

 @param path - file path the script came from, reported with every finding

 @param source - whole text of the PowerShell script

 @param homeFolder - the account's home folder the script's targets are judged against

 @returns one finding per offending command and word

 @example
 ```ts
 powerShellScriptDeletionFindings({
   path: '/repo/clean.ps1',
   source: 'Remove-Item -Recurse $d\n',
   homeFolder: '/home/x',
 });
 ```
 */
function powerShellScriptDeletionFindings({
  path,
  source,
  homeFolder,
}: {
  readonly path: string;
  readonly source: string;
  readonly homeFolder: string;
},): readonly LiteralRmPathFinding[] {
  /**
   PowerShell read of the whole script.
   */
  const read = readPowerShellCommands({ source, },);
  /**
   Commands the script read, in walk order.
   */
  const commands = read.events
    .flatMap(function commandOf(event,): readonly PowerShellCommand[] {
      return event.kind === 'command' ? [event.command,] : [];
    },);
  return findPowerShellDeletionFindings({
    commands,
    homeFolder,
    file: path,
  },);
}

//endregion Reads

export { powerShellScriptDeletionFindings, };
