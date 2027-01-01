/* oxlint-disable eslint/no-await-in-loop -- The parts are copied into one cache in order so a failure stops before the next is written. */
// An editor build embeds the language runtime and the list of crate licences.
// The tasks `runtime` and `notices` write both into the package's own `target` folder,
// so a check that builds into a cache of its own starts with neither and its build stops.
import { cp } from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { join } from 'node:path';

/**
 Copies what the build embeds from the package's `target` folder into the cache a check builds in.
 A cache that holds an older copy gets the present one.
 
 
 
 
 @throws Error when the tasks that make the files have not run
 
 @param origin - package folder whose tasks prepared the files
 
 @param cache - folder the check's container sees as `target`
 
 @param profile - Cargo profile the check builds
 
 @internal
 */
export async function bringWhatTheBuildEmbeds({
  origin,
  cache,
  profile
}: {
  readonly origin: string;
  readonly cache: string;
  readonly profile: string;
}): Promise<void> {
  for (const part of [
    join(
      profile,
      'runtime'
    ),
    'crate-licenses.json'
  ]) {
    /**
     The prepared value.
     */
    const prepared = join(
      origin,
      'target',
      part
    );
    if (!(await pathExists(prepared))) {
      throw new Error(`The editor build embeds ${  prepared
         }, which is not there. Run \`pants --no-pantsd export-codegen //package/ide/app:runtime\` and \`pants --no-pantsd export-codegen //package/ide/app:notices\` first.`);
    }
    (await cp(
      prepared,
      join(
        cache,
        part
      ),
      { recursive: true }
    ));
  }
}
/* oxlint-enable eslint/no-await-in-loop */
