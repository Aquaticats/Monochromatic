/**
 Builds the refusal for PowerShell deletions that break the literal-path rule.
 
 @module
 */

import type { LiteralRmPathFinding, } from './literal-rm-path-finding.ts';
import { findingSentence, } from './literal-rm-path-refusal.ts';

//region Constants

/**
 Most findings one refusal spells out before summarizing the rest.
 */
const LISTED_FINDING_LIMIT = 5;

/**
 Rule text for a PowerShell deletion whose target is not written literally.
 */
const POWERSHELL_LITERAL_RM_PATH_RULE: string = [
  'Blocked: this deletion command names its target in a way this repository forbids.',
  'The rule is that every deletion writes each path literally, in a single deletion command:',
  '`Remove-Item`, its `rm`, `del`, `rd`, `ri` and `erase` aliases, and `rm`, `rmdir`, `unlink` and `shred` alike.',
  'The rule forbids PowerShell variables such as `$target` and `$env:TEMP` in a deletion path,',
  'because an unset or empty value widens what gets deleted while the command still looks narrow;',
  'a subexpression such as `$(...)`, an array expression, or another computed path is unreadable for the same reason.',
  'A target that is `/`, `C:\\`, the account home folder, a top-level folder such as `C:\\Users`,',
  'a path holding `//`, or a path with a segment `undefined` or `null` is refused too,',
  'because that is the shape an empty value collapses to.',
]
  .join(' ',);

//endregion Constants

//region Refusals

/**
 Builds the refusal for PowerShell deletions that break the literal-path rule.
 
 @param findings - findings the deletion checks named, never empty
 
 @returns refusal naming each finding, its check, and the spelling the rule asks for
 
 @example
 ```ts
 powerShellLiteralRmPathRefusal({ findings: [{ command: 'Remove-Item $target', word: '$target', check: 'shell-computes-the-path' }] });
 ```
 */
export function powerShellLiteralRmPathRefusal({
  findings,
}: {
  readonly findings: readonly LiteralRmPathFinding[];
},): string {
  /**
   Findings this refusal spells out, kept bounded.
   */
  const listed = findings.slice(
    0,
    LISTED_FINDING_LIMIT,
  );
  /**
   Findings the limit left out, summarized by count.
   */
  const omittedCount = findings.length - listed.length;
  return [
    POWERSHELL_LITERAL_RM_PATH_RULE,
    `Found: ${listed.map(function sentenceOf(finding,): string {
      return findingSentence(finding,);
    },)
      .join('; ',)}${omittedCount === 0 ? '' : `; and ${String(omittedCount,)} more`}.`,
    'Write each path literally, in a single deletion command,',
    'for example `Remove-Item -Recurse -Force ~/temp/agent/<folder>/scratch`.',
    'Do not re-express the deletion through a script, a here-string, another tool,',
    'code mode, or another program: those forms delete the same paths,',
    'and the reader still cannot see which ones.',
  ]
    .join(' ',);
}

//endregion Refusals
