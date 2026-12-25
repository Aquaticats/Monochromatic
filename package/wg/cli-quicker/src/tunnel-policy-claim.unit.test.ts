/**
 The policy claim an `up` writes before its fwmark is set and before any rule names its table.

 The claim is what tells a later start that a table the kernel still shows as free belongs
 to a tunnel that is being brought up, so the table the claim names is never handed to
 another interface.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type { WireguardConfig, } from '../dist/final/node/config.mjs';
import {
  OPENSNITCH_CONFIG_ENVIRONMENT,
  OPENSNITCH_DAEMON_CONFIG_ENVIRONMENT,
} from '../dist/final/node/opensnitch.mjs';
import {
  POLICY_CLAIM_ABSENT,
  readPolicyClaim,
} from '../dist/final/node/tunnel-policy-claim.mjs';
import { policyResourcesTakenByOthers, } from '../dist/final/node/tunnel-policy-claims.mjs';
import { up, } from '../dist/final/node/tunnel.mjs';
import {
  FLOCK_STAND_IN_SOURCE,
  standInProgram,
} from './fixture.stand-in-programs.ts';

/**
 Interface name this file's fixture uses.
 */
const INTERFACE = 'wgclaimfix';

/**
 Interface name of a second tunnel, which must not be given the claimed table.
 */
const OTHER_INTERFACE = 'wgclaimother';

/**
 Stand-in `ip`, which records every call and reports the fixture's link from a state file.

 A made link and a refused one are told apart by the state file, as `up` refuses a link
 that is already there.
 */
const STAND_IN_IP = `#!${process.execPath}
import { appendFileSync, existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
const words = process.argv.slice(2);
const runtime = process.env.WG_QUICKER_RUNTIME_DIRECTORY;
const claims = existsSync(runtime)
  ? readdirSync(runtime).filter((name) => name.endsWith('.policy.json')).map((name) => readFileSync(join(runtime, name), 'utf8'))
  : [];
if (words.includes('rule') && words.includes('add'))
  appendFileSync(process.env.WG_TEST_CALLS, 'claim-before-rule ' + JSON.stringify(claims) + '\\n');
appendFileSync(process.env.WG_TEST_CALLS, words.join(' ') + '\\n');
const state = process.env.WG_TEST_LINK_STATE;
if (words.includes('-json') && words.includes('rule')) {
  process.stdout.write('[]');
  process.exit(0);
}
if (words[0] === 'link' && words[1] === 'show') {
  process.exit(existsSync(state) ? 0 : 1);
}
if (words[0] === 'link' && words[1] === 'add') {
  writeFileSync(state, '');
  process.exit(0);
}
if (words[0] === 'link' && words[1] === 'delete') {
  rmSync(state, { force: true });
  process.exit(0);
}
process.exit(0);
`;

/**
 Stand-in `wg`, which reports no fwmark, accepts one, and names one allowed prefix.

 The prefix makes the up sequence install policy rules and a kill switch.
 */
const STAND_IN_WG = `#!${process.execPath}
import { appendFileSync, existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
const words = process.argv.slice(2);
const runtime = process.env.WG_QUICKER_RUNTIME_DIRECTORY;
if (words[0] === 'set' && words[2] === 'fwmark') {
  const claims = existsSync(runtime)
    ? readdirSync(runtime).filter((name) => name.endsWith('.policy.json')).map((name) => readFileSync(join(runtime, name), 'utf8'))
    : [];
  appendFileSync(process.env.WG_TEST_CALLS, 'claim-before-fwmark ' + JSON.stringify(claims) + '\\n');
}
appendFileSync(process.env.WG_TEST_CALLS, words.join(' ') + '\\n');
if (words[0] === 'show' && words[2] === 'fwmark') {
  process.stdout.write('off\\n');
  process.exit(0);
}
if (words[0] === 'show' && words[2] === 'allowed-ips') {
  process.stdout.write('peer-key\\t0.0.0.0/0\\n');
  process.exit(0);
}
process.exit(0);
`;

/**
 Stand-in `nft`, which lists no tables.

 The traffic block asks `nft --json list tables` what is there before an up changes anything,
 and the listing must be the JSON nft itself prints for an empty rule set.
 */
const STAND_IN_NFT = `#!${process.execPath}
const words = process.argv.slice(2);
if (words.includes('--json') || words.includes('-j')) {
  process.stdout.write(JSON.stringify({ nftables: [], },));
  process.exit(0);
}
process.exit(0);
`;

/**
 Text of a program standing in for a tool that succeeds.
 */
const SUCCEEDING_PROGRAM = `#!${process.execPath}\nprocess.exit(0,);\n`;

/**
 Builds the config of the fixture interface.

 @returns The config.
 */
function configOf(): WireguardConfig {
  return {
    interfaceName: INTERFACE,
    addresses: [],
    dns: [],
    dnsSearch: [],
    table: 'auto',
    endpointPorts: [],
    allowedFromFiles: [],
    preUp: [],
    postUp: [],
    preDown: [],
    postDown: [],
    wgConfig: '[Interface]\nPrivateKey = fixture\n',
  };
}

/**
 Runs one `up` over the stand-in programs and answers what it wrote.

 @returns The claim the interface holds and every call the stand-ins recorded.

 @throws Assertion error when the up refused, which names what it threw.
 */
async function upOverStandIns(): Promise<{
  readonly claim: Awaited<ReturnType<typeof readPolicyClaim>>;
  readonly calls: readonly string[];
  readonly taken: Awaited<ReturnType<typeof policyResourcesTakenByOthers>>;
}> {
  /**
   Scratch directory of this case.
   */
  const scratch = await mkdtemp(join(scratchRoot(), 'wg-quicker-claim-',),);
  /**
   Programs this case stands in for.
   */
  const bin = join(scratch, 'bin',);
  /**
   File the stand-ins append every call they receive to.
   */
  const callsFile = join(scratch, 'calls',);
  /**
   File the stand-in `ip` keeps the link in.
   */
  const linkState = join(scratch, 'link',);
  await mkdir(bin,);
  await mkdir(join(scratch, 'run',),);
  await writeFile(callsFile, '');
  await Promise.all(
    ([
      ['flock', standInProgram({ source: FLOCK_STAND_IN_SOURCE, },),],
      ['ip', STAND_IN_IP,],
      ['wg', STAND_IN_WG,],
      ['nft', STAND_IN_NFT,],
      ['resolvectl', SUCCEEDING_PROGRAM,],
      ['sysctl', SUCCEEDING_PROGRAM,],
      ['systemd-cat', SUCCEEDING_PROGRAM,],
      ['busctl', SUCCEEDING_PROGRAM,],
      ['sh', SUCCEEDING_PROGRAM,],
    ] as const).map(async ([name, text,]) => {
      const path = join(bin, name,);
      await writeFile(path, text,);
      await chmod(path, 0o700,);
    },),
  );
  /**
   The settings this case had before it started.
   */
  const previous = {
    PATH: process.env.PATH,
    WG_QUICKER_RUNTIME_DIRECTORY: process.env.WG_QUICKER_RUNTIME_DIRECTORY,
    [OPENSNITCH_CONFIG_ENVIRONMENT]: process.env[OPENSNITCH_CONFIG_ENVIRONMENT],
    [OPENSNITCH_DAEMON_CONFIG_ENVIRONMENT]: process.env[OPENSNITCH_DAEMON_CONFIG_ENVIRONMENT],
    WG_TEST_CALLS: process.env.WG_TEST_CALLS,
    WG_TEST_LINK_STATE: process.env.WG_TEST_LINK_STATE,
  };
  process.env.PATH = bin;
  process.env.WG_QUICKER_RUNTIME_DIRECTORY = join(scratch, 'run',);
  // Both OpenSnitch paths point into the scratch directory, so no firewall configuration of the machine is read or written.
  process.env[OPENSNITCH_CONFIG_ENVIRONMENT] = join(scratch, 'no-system-fw.json',);
  process.env[OPENSNITCH_DAEMON_CONFIG_ENVIRONMENT] = join(scratch, 'no-daemon.json',);
  process.env.WG_TEST_CALLS = callsFile;
  process.env.WG_TEST_LINK_STATE = linkState;
  await using restore = {
    async [Symbol.asyncDispose](): Promise<void> {
      for (const [name, value,] of Object.entries(previous,)) {
        if (value === undefined)
          Reflect.deleteProperty(process.env, name,);
        else
          process.env[name] = value;
      }
      await rm(scratch, { force: true, recursive: true, },);
    },
  };
  await up({ config: configOf(), },);
  /**
   Text the stand-ins recorded.
   */
  const calls = (await readFile(callsFile, 'utf8',)).trim()
    .split('\n',)
    .filter((line,) => line !== '');
  return {
    claim: await readPolicyClaim({ interfaceName: INTERFACE, },),
    calls,
    taken: await policyResourcesTakenByOthers({ interfaceName: OTHER_INTERFACE, },),
  };
}

await describe({
  name: 'the policy claim an up writes',
  // One at a time: each case owns the process's search path and its OpenSnitch settings.
  concurrency: 1,
  children: [
    it({
      name: 'names the table and the suppression preference before the rules exist, and every other interface sees it as taken',
      fn: async () => {
        const { claim, calls, taken, } = await upOverStandIns();
        expect(claim,).not.toBe(POLICY_CLAIM_ABSENT,);
        if (claim === POLICY_CLAIM_ABSENT)
          return;
        expect(claim.interfaceName,).toBe(INTERFACE,);
        expect(claim.families,).toContain('-4',);
        /**
         The `ip` calls that added a policy rule.
         */
        const ruleAdds = calls.filter((call,) => call.includes('rule add',) && (!call.startsWith('claim-before-',)),);
        expect(ruleAdds,).toHaveLength(2,);
        expect(ruleAdds[0],).toContain(`pref ${String(claim.suppressionPreference,)} table main suppress_prefixlength 0`,);
        expect(ruleAdds[1],).toContain(`pref ${String(claim.suppressionPreference + 1,)} not fwmark ${String(claim.table,)} table ${String(claim.table,)}`,);
        /**
         The claim records already on disk when the fwmark was set and when the first rule was added.
         */
        const claimBefore = (tag: string,): readonly string[] => calls
          .filter((call,) => call.startsWith(`${tag} `))
          .map((call,) => call.slice(tag.length + 1))
          .map((text,) => JSON.parse(text,) as string[])
          .flat();
        expect(claimBefore('claim-before-fwmark',),).toHaveLength(1,);
        expect(claimBefore('claim-before-rule',),).toHaveLength(2,);
        for (const text of claimBefore('claim-before-rule',)) {
          /**
           The claim text read while the rule was being added.
           */
          const onDisk = JSON.parse(text,) as { readonly interfaceName?: string; readonly table?: number; readonly suppressionPreference?: number; };
          expect(onDisk.interfaceName,).toBe(INTERFACE,);
          expect(onDisk.table,).toBe(claim.table,);
          expect(onDisk.suppressionPreference,).toBe(claim.suppressionPreference,);
        }
        /**
         The `wg` call that set the interface mark.
         */
        const mark = calls.filter((call,) => call.includes(`set ${INTERFACE} fwmark`,),);
        expect(mark,).toEqual([`set ${INTERFACE} fwmark ${String(claim.table,)}`,],);
        // What a second interface's allocator sees as taken, read while the runtime directory still stands.
        expect(taken.tables.has(claim.table,),).toBe(true,);
        expect(taken.preferences.has(claim.suppressionPreference,),).toBe(true,);
        expect(taken.preferences.has(claim.suppressionPreference + 1,),).toBe(true,);
      },
    },),
  ],
},);
