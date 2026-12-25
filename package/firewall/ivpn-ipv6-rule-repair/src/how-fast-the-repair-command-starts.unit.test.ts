/**
 How fast the built `ivpn-ipv6-rule-repair` command starts and answers that no IVPN chain is present, against Node
 writing the same line and doing nothing.

 The command names its firewall programs by fixed system paths, so the test installs stand-ins for `ip6tables`,
 `iptables` and `ip` in its own folder and a preload binds those fixed paths to the stand-ins. The stand-ins print
 empty listings, so the pass reports that the client's split tunnel is off and no rule is read or changed on any
 machine.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import {
  commandStartEnvironment,
  expectCommandWithinTimesOfAnEmptyNode,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  fileURLToPath,
  pathToFileURL,
} from 'node:url';

/**
 Built command the package's manifest names for the unit.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/repair.mjs', import.meta.url,),);

/**
 Fixed system paths the command names, which the preload points at the stand-ins.
 */
const FIXED_PROGRAM_PATHS = {
  ip6tables: '/usr/sbin/ip6tables',
  iptables: '/usr/sbin/iptables',
  ip: '/usr/sbin/ip',
} as const;

/**
 Preload source template, whose placeholder receives the redirect table from the fixed paths to the stand-ins.
 */
const REDIRECT_PRELOAD_SOURCE = `import { registerHooks } from 'node:module';

const redirects = new Map(__REDIRECTS__);

registerHooks({
  load(url, context, nextLoad) {
    if (url === 'node:child_process') {
      return {
        format: 'module',
        shortCircuit: true,
        source: \`
const real = process.getBuiltinModule('child_process');
const redirects = new Map(\${JSON.stringify([...redirects])});
function redirected(file) { return redirects.get(file) ?? file; }
export const spawn = (file, args, options) => real.spawn(redirected(file), args, options);
\`,
      };
    }
    return nextLoad(url, context);
  },
});
`;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 1.20 to 1.45.
 */
const MOST_TIMES_EMPTY_NODE = 2.5;

await describe({
  name: 'how fast the ivpn-ipv6-rule-repair command starts',
  concurrency: 1,
  children: [
    it({
      name: `answers that no IVPN chain is present within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-ivpn-ipv6-rule-repair-command-', },);
        /**
         Folder holding the stand-in firewall programs.
         */
        const programs = join(folder.path, 'programs',);
        await writeStandInNodePrograms({
          folder: programs,
          programs: {
            ip6tables: '',
            iptables: '',
            ip: '',
          },
        },);
        /**
         Redirect table binding each fixed path to its stand-in.
         */
        const redirects: [string, string][] = Object.entries(FIXED_PROGRAM_PATHS,)
          .map(function redirectOf([name, fixedPath,]: readonly [string, string,]): [string, string] {
            return [fixedPath, join(programs, name,)];
          },);
        /**
         Preload file that redirects the fixed program paths to the stand-ins.
         */
        const preload = join(folder.path, 'redirect-fixed-programs.mjs',);
        await writeFile(
          preload,
          REDIRECT_PRELOAD_SOURCE.replace('__REDIRECTS__', JSON.stringify(redirects,),),
          'utf8',
        );
        /**
         Complete environment of the child, with the stand-ins first on the search path too.
         */
        const env = await commandStartEnvironment({
          folder: folder.path,
          programPath: `${programs}:/usr/bin:/bin`,
        },);
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the ivpn-ipv6-rule-repair command answering that no IVPN chain is present',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: ['--check',],
          nodeFlags: [
            '--import',
            pathToFileURL(preload,).href,
          ],
          env,
          cwd: folder.path,
          answerLines: 1,
          answerStream: 'stderr',
          checkAnswer: function checkAnswer(run) {
            expect(run.errorText,).toContain('holds none of IVPN\'s six chains',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
