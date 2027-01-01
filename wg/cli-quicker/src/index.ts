#!/usr/bin/env node

/**
 CLI entry point for bringing a WireGuard interface up or down without the
 quadratic bash config parsing that makes `wg-quick` hang on a large
 `AllowedIPs` value.
 
 @example
 ```sh
 wg-quicker up mx-que-mx1
 wg-quicker down mx-que-mx1
 wg-quicker opensnitch-rules apply
 ```

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { parseCliArgs, } from './cli-args.ts';
import { restorePrivilegeContext, } from './privilege-context.ts';
import { relaunchWithRootIfNeeded, } from './privilege.ts';

/**
 Module logger for command lifecycle.
 */
const l = tagged({ tag: 'wg-quicker', },);

/**
 Subcommand maintaining the daemon rules that let toolchain update traffic through OpenSnitch.
 */
const OPENSNITCH_RULES_SUBCOMMAND = 'opensnitch-rules';

/**
 Arguments after runtime and script path.
 */
const processArguments = await restorePrivilegeContext();
if (processArguments[0] === OPENSNITCH_RULES_SUBCOMMAND) {
  /**
   Arguments after the subcommand name.
   */
  const rulesArguments = processArguments.slice(1,);
  /**
   The subcommand's own command code, loaded only when that subcommand was asked for.
   */
  const {
    parseOpenSnitchRulesArgs,
    runOpenSnitchRulesCommand,
  } = await import('./opensnitch-rules-command.ts',);
  /**
   The action asked for,
   which decides whether the work runs under root.
   */
  const { action: rulesAction, } = parseOpenSnitchRulesArgs({ argv: rulesArguments, },);
  if (rulesAction === 'answer') {
    await runOpenSnitchRulesCommand({ argv: rulesArguments, },);
  }
  else {
    /**
     Whether non-root process handed the rule maintenance to a sudo child.
     */
    const rulesDelegated = await relaunchWithRootIfNeeded();
    if (!rulesDelegated) {
      await runOpenSnitchRulesCommand({ argv: rulesArguments, },);
    }
  }
}
else {
  /**
   Parsed subcommand and config target.
   */
  const {
    subcommand,
    target,
  } = parseCliArgs({ argv: processArguments, },);
  l.debug(`${subcommand} ${target}`,);
  /**
   Whether non-root process handed entire operation to sudo child.
   */
  const delegated = await relaunchWithRootIfNeeded();
  if (!delegated) {
    /**
     The tunnel's config, command and notice modules, loaded only after a command line this run accepts.
     */
    const [
      { loadConfig, },
      { printStartNotice, },
      { runSubcommand, },
      {
        down,
        up
      },
    ] = await Promise.all([
      import('./config.ts',),
      import('./start-notice-terminal.ts',),
      import('./run-subcommand.ts',),
      import('./tunnel.ts',),
    ],);
    /**
     Parsed config for requested interface.
     */
    const config = await loadConfig({
      arg: target,
      expandAllowedIps: subcommand === 'up',
    },);
    await runSubcommand({
      subcommand,
      target,
      config,
      steps: {
        up,
        down,
        printNotice: printStartNotice,
      },
    },);
  }
}
