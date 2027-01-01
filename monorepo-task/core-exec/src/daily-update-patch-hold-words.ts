/**
 The sentence the owner reads when a run held packages at the exact versions their `patchedDependencies` entries name.

 @module
 */

import { listOf, } from './daily-update-hold-words.ts';
import type { PatchedPackage, } from './daily-update-patch-entries.ts';

/**
 The sentence the owner reads when a run held packages at the versions their patch entries name.

 @param groupName - the group the command belongs to

 @param commandLabel - the command that updated dependencies

 @param held - the packages held and the patch entries that held them

 @param firstHeldAt - the night an earlier record gave this hold, when one did

 @returns the sentence, one paragraph per thing it says

 @example
 ```ts
 const sentence = patchHoldSentence({ groupName: 'dependency locks', commandLabel: 'pants --no-pantsd export-codegen //:deps.update', held: patches, });
 ```
 */
export function patchHoldSentence({
  groupName,
  commandLabel,
  held,
  firstHeldAt,
}: {
  readonly groupName: string;
  readonly commandLabel: string;
  readonly held: readonly PatchedPackage[];
  readonly firstHeldAt?: string;
},): string {
  /**
   The lines the owner reads, in the order that survives a shortened notification.
   */
  const lines = [
    `${groupName}: \`${commandLabel}\` held ${
      listOf(held.map(function heldClause(entry,) {
        return `\`${entry.name}\` at ${entry.version}`;
      },),)
    } for this run because \`pnpm-workspace.yaml\` patches ${
      listOf(held.map(function patchClause(entry,) {
        return `\`${entry.patchKey}\` (${entry.patchPath})`;
      },),)
    }; moving past a patched version would leave its patch unused, so the rest of the group's dependency update went on.`,
    `Update or drop ${listOf(held.map(function entryClause(entry,) {
      return `\`${entry.patchKey}\``;
    },),)} in \`pnpm-workspace.yaml\` to let ${listOf(held.map(function nameClause(entry,) {
      return `\`${entry.name}\``;
    },),)} move.`,
    ...((typeof firstHeldAt) === 'string' ? [`Held since ${firstHeldAt}.`,] : []),
  ];
  return lines.join('\n',);
}
