/**
 Reads the deletion commands in one PowerShell script that break the literal-path rule.

 PowerShell is not Bash, so the Bash parser is not used here:
 the script's simple commands are read in PowerShell's own quoting and expression words,
 `Remove-Item` and its aliases are recognized case-insensitively with their parameters,
 and each target word is judged by the shared deletion checks.
 A parameter the reader does not know leaves its command alone rather than refused.

 @module
 */

import { lineOfOffset, } from './deletion-source-read.ts';
import { deletionFindingDrafts, } from './deletion-target-findings.ts';
import type { LiteralRmPathFinding, } from './literal-rm-path-finding.ts';
import {
  NO_POWERSHELL_DELETION_PROGRAM,
  powerShellDeletionProgramOf,
  powerShellDeletionTargetsOf,
} from './powershell-deletion-targets.ts';
import { powerShellScriptCommands, } from './powershell-script-commands.ts';
import { powerShellWordCarriesExpansion, } from './powershell-word-carries-expansion.ts';
import {
  commandLineOfWords,
  withoutRedirectionWords,
} from './script-command-words.ts';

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
   Findings collected in source order.
   */
  const findings: LiteralRmPathFinding[] = [];
  for (const command of powerShellScriptCommands({ source, },)) {
    /**
     Command words without redirection operators and their targets.
     */
    const commandWords = withoutRedirectionWords(command.words,);
    if (commandWords.length === 0)
      continue;
    /**
     Program word of the command.
     */
    const programWord = commandWords[0]
      ?.value
      ?? '';
    /**
     Deletion program the program word names, or the sentinel for any other program.
     */
    const program = powerShellDeletionProgramOf(programWord,);
    if (program === NO_POWERSHELL_DELETION_PROGRAM)
      continue;
    /**
     Command line as written, without its redirections.
     */
    const commandText = commandLineOfWords(commandWords,);
    /**
     Line the command starts on.
     */
    const line = lineOfOffset({
      text: source,
      offset: commandWords[0]
        ?.offset
        ?? command.offset,
    },);
    if (command.pipedFromPrevious) {
      findings.push({
        command: commandText,
        word: program.programWord,
        check: 'another-program-supplies-the-paths',
        file: path,
        line,
      },);
      continue;
    }
    /**
     Targets and option parsing result of this deletion program's words.
     */
    const targets = powerShellDeletionTargetsOf({
      program,
      words: commandWords.slice(1,),
    },);
    if (!targets.known)
      continue;
    for (const draft of deletionFindingDrafts({
      programWord: program.programWord,
      targets: targets.targets,
      unwrittenPaths: false,
      homeFolder,
      carriesExpansion: powerShellWordCarriesExpansion,
    },)) {
      findings.push({
        command: commandText,
        word: draft.word,
        check: draft.check,
        ...(draft.detail === undefined ? {} : { detail: draft.detail, }),
        file: path,
        line,
      },);
    }
  }
  return findings;
}

//endregion Reads

export { powerShellScriptDeletionFindings, };
