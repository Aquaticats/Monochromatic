// Entry point of the "anything so far?" command: prints every counter and every finding since this boot
// began, and exits 1 when it recorded something, 0 when it recorded nothing.
//
// Run it as `pants --no-pantsd export-codegen //package/hardware-error/watch:since-boot`, or directly with
// `node package/hardware-error/watch/src/bin/since-boot.ts`. It reads only; a start of the watcher is what
// writes the state and the heartbeat.

import { EXIT_FINDINGS, } from '../constants.ts';
import { liveTree, } from '../read-tree.ts';
import { resolvePaths, } from '../paths.ts';
import { sinceBoot, } from '../since-boot.ts';

/**
 Prints the answer and sets the exit status a script reads.
 
 @param env - environment with optional `HARDWARE_ERROR_WATCH_*` overrides
 
 @example
 ```ts
 await main(process.env,);
 ```
 */
async function main(env: Readonly<NodeJS.ProcessEnv>,): Promise<void> {
  /**
   The paths this run reads.
   */
  const paths = resolvePaths({
    env,
    ...(env.HOME === undefined ? {} : { home: env.HOME, }),
  },);
  /**
   The answer.
   */
  const report = await sinceBoot({
    tree: liveTree(),
    paths,
  },);
  for (const line of report.lines) console.log(line,);
  process.exitCode = report.findings
    .length
    === 0 ? 0 : EXIT_FINDINGS;
}

await main(process.env,);
