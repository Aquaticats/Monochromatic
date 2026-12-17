/**
 Runs the `opensnitch-rules` subcommand after its arguments are validated.

 @module
 */

import { stat, } from 'node:fs/promises';
import { homedir, } from 'node:os';
import { dirname, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { assertHomeBelongsToCaller, } from './opensnitch-caller-home.ts';
import { resolveOpenSnitchRulesDirectory, } from './opensnitch-daemon-config.ts';
import { checkOpenSnitchRules, } from './opensnitch-rule-check.ts';
import { toolchainRuleSpecs, } from './opensnitch-toolchain-rule-patterns.ts';
import {
  applyToolchainRules,
  findRepositoryRoot,
  inspectToolchainRules,
  removeSupersededRejects,
  removeToolchainRules,
  REPOSITORY_ROOT_ABSENT,
  resolveToolchainRuleRoots,
} from './opensnitch-toolchain-rules.ts';
import { parseOpenSnitchRulesArgs, } from './opensnitch-rules-command-arguments.ts';

export { assertHomeBelongsToCaller, } from './opensnitch-caller-home.ts';
export {
  parseOpenSnitchRulesArgs,
  type OpenSnitchRulesArgs,
} from './opensnitch-rules-command-arguments.ts';

/**
 Module logger for the `opensnitch-rules` subcommand.
 */
const l = tagged({ tag: 'opensnitch-rules-command', },);

/**
 Writes one line of command output to standard output.

 @param line - Text without a newline.

 @example
 ```ts
 printLine({ line: 'created 000-allow-...' });
 ```
 */
function printLine({ line, }: { readonly line: string; },): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Finds the checkout containing this bundle when the command line names none.

 @returns The checkout root as a one-element list,
 or an empty list with a warning when this bundle is outside a checkout.

 @example
 ```ts
 await bundleRepositoryRoots();
 ```
 */
async function bundleRepositoryRoots(): Promise<readonly string[]> {
  /**
   Checkout found above this module.
   */
  const root = await findRepositoryRoot({ start: import.meta.dirname, },);
  if (root === REPOSITORY_ROOT_ABSENT) {
    l.warn(
      'No checkout root was found above this bundle and none was given; '
        + 'the exposure-link rule is skipped. Pass --repository-root <dir> to add it.',
    );
    return [];
  }
  return [root,];
}

/**
 Prints the allowance's state and the rules around it.

 @param rulesDirectory - Daemon rules directory.

 @param roots - Spellings of each covered directory.

 @example
 ```ts
 await printStatus({ rulesDirectory, roots });
 ```
 */
async function printStatus(
  {
    rulesDirectory,
    roots,
  }: {
    readonly rulesDirectory: string;
    readonly roots: Parameters<typeof inspectToolchainRules>[0]['roots'];
  },
): Promise<void> {
  /**
   State of the allowance and its neighbors.
   */
  const inspection = await inspectToolchainRules({
    rulesDirectory,
    roots,
  },);
  printLine({ line: `present: ${inspection.present
    .join(', ',)
    || 'none'}`, },);
  printLine({ line: `missing: ${inspection.missing
    .join(', ',)
    || 'none'}`, },);
  for (const rule of inspection.superseded) {
    printLine({
      line: `superseded reject or deny: ${rule.name} (${rule.processPath}) covered by ${rule.coveredBy}`,
    },);
  }
  for (const rule of inspection.earlierWinners)
    printLine({ line: `sorts before the allowance and can win (${rule.reason}): ${rule.name}`, },);
  for (const path of inspection.unreadable)
    printLine({ line: `unreadable rule file: ${path}`, },);
}

/**
 Runs `opensnitch-rules`:
 installs,
 reports,
 or removes the daemon rules that let the toolchain's update traffic through OpenSnitch.

 The command must run as root because the daemon's rule files are mode `0600`.

 @param argv - Arguments after the subcommand name.

 @throws {@link CliUsageError} for a bad command line.

 @example
 ```ts
 await runOpenSnitchRulesCommand({ argv: ['status',] });
 ```
 */
export async function runOpenSnitchRulesCommand({ argv, }: { readonly argv: readonly string[]; },): Promise<void> {
  /**
   Function-scoped lifecycle logger.
   */
  const fl = tagged({
    tag: runOpenSnitchRulesCommand.name,
    l,
  },);
  /**
   Validated command line.
   */
  const args = parseOpenSnitchRulesArgs({ argv, },);
  /**
   Directory the daemon watches.
   */
  const rulesDirectory = args.rulesDirectory ?? await resolveOpenSnitchRulesDirectory();
  if (args.action === 'answer') {
    /**
     Result of checking every target.
     */
    const result = await checkOpenSnitchRules({
      rulesDirectory,
      programs: args.programs,
      commandLines: args.commandLines,
      question: {
        ...(args.port === undefined ? {} : { port: args.port, }),
        ...(args.host === undefined ? {} : { host: args.host, }),
        ...(args.address === undefined ? {} : { address: args.address, }),
        ...(args.protocol === undefined ? {} : { protocol: args.protocol, }),
      },
      home: process.env
        .HOME
        ?? homedir(),
    },);
    if (!result.allAllowed)
      process.exitCode = 1;
    return;
  }
  /**
   Checkout roots from the command line,
   or the checkout containing this bundle.
   */
  const repositoryRoots = args.repositoryRoots
    .length
    > 0 ? args.repositoryRoots : await bundleRepositoryRoots();
  /**
   Home directory every default is derived from.
   */
  const home = process.env
    .HOME
    ?? homedir();
  assertHomeBelongsToCaller({
    home,
    homeOwnerUid: (await stat(home,)).uid,
    effectiveUid: process.geteuid?.() ?? 0,
    explicitHomes: (args.dataHome !== undefined) && (args.cargoHome !== undefined)
      && (args.rustupHome !== undefined),
    ...(process.env
      .SUDO_UID
      === undefined ? {} : { sudoUid: process.env
        .SUDO_UID, }),
  },);
  /**
   Spellings of every covered directory.
   */
  const roots = await resolveToolchainRuleRoots({
    options: {
      home,
      repositoryRoots,
      ...(args.dataHome === undefined ? {} : { dataHome: args.dataHome, }),
      ...(args.cargoHome === undefined ? {} : { cargoHome: args.cargoHome, }),
      ...(args.rustupHome === undefined ? {} : { rustupHome: args.rustupHome, }),
    },
  },);
  fl.debug(`${args.action} in ${rulesDirectory}`,);
  if (args.action === 'apply') {
    /**
     Files written or confirmed.
     */
    const report = await applyToolchainRules({
      rulesDirectory,
      roots,
      now: new Date(),
    },);
    for (const spec of toolchainRuleSpecs({ roots, },))
      printLine({ line: `${spec.name}: ${spec.pattern}`, },);
    printLine({
      line: `created ${String(report.created
        .length,)}, updated ${String(report.updated
          .length,)}, `
        + `unchanged ${String(report.unchanged
          .length,)} in ${rulesDirectory}`,
    },);
    return;
  }
  if (args.action === 'remove') {
    /**
     Names of the deleted allowance rules.
     */
    const removed = await removeToolchainRules({ rulesDirectory, },);
    printLine({ line: `removed ${String(removed.length,)} toolchain allowance rule(s) from ${rulesDirectory}`, },);
    return;
  }
  if (args.action === 'remove-superseded') {
    /**
     Backup directory beside the rules directory,
     outside the watched path.
     */
    const backupDirectory = args.backupDirectory ?? `${dirname(rulesDirectory,)}/rules-superseded-backup`;
    /**
     Rejects removed,
     or listed in a dry run.
     */
    const removed = await removeSupersededRejects({
      rulesDirectory,
      roots,
      backupDirectory,
      dryRun: args.dryRun,
    },);
    /**
     Verb for the report lines.
     */
    const verb = args.dryRun ? 'would remove' : 'removed';
    for (const rule of removed)
      printLine({ line: `${verb} ${rule.name} (${rule.processPath})`, },);
    printLine({
      line: `${verb} ${String(removed.length,)} superseded rule(s)${args.dryRun ? '' : `, backups in ${backupDirectory}`}`,
    },);
    return;
  }
  await printStatus({
    rulesDirectory,
    roots,
  },);
}
