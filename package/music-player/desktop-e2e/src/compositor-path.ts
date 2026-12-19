/**
 Finding the nested compositor that the repository's toolchain installs, without naming its version.
 
 `pants --no-pantsd export-codegen //:chromapm.install` links every locked tool into `.cache/chromapm-bin`,
 and the repository environment puts that folder on `PATH`,
 so the runner takes the first `monochromatic-nested-wayland-session` on `PATH` and checks its capability instead of
 its version number (see `compositor-version.ts`).
 It starts the compositor from that absolute path,
 because the systemd unit that hosts the compositor does not get the task's `PATH`.
 The link names a launcher that picks the locked version by the name it was started under,
 so the path is used as found and never resolved to its target.
 
 @example
 ```ts
 const path = await installedCompositorPath({ searchPath: process.env.PATH ?? '', },);
 ```
 
 @packageDocumentation
 */

import { constants, } from 'node:fs';
import { access, } from 'node:fs/promises';
import {
  delimiter,
  dirname,
  isAbsolute,
  join,
} from 'node:path';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { CheckFailureError, } from './errors.ts';

/**
 The toolchain's name for the compositor, as `chromapm.lock.json` lists it.
 */
export const COMPOSITOR_TOOL = 'cargo:monochromatic-nested-wayland-session';

/**
 File name of the compositor executable on `PATH`.
 */
export const COMPOSITOR_EXECUTABLE = 'monochromatic-nested-wayland-session';

/**
 The places the compositor could be, one per absolute entry of a search path, in search order.
 
 @param searchPath - a `PATH` value; empty and relative entries are skipped, because the unit that starts the
 compositor runs in another folder
 
 @returns the candidate executable paths
 
 @example
 ```ts
 compositorCandidates('/r/.cache/chromapm-bin:bin:/usr/bin',); // ['/r/.cache/chromapm-bin/monochromatic-...', '/usr/bin/...']
 ```
 */
export function compositorCandidates(searchPath: string,): readonly string[] {
  return searchPath
    .split(delimiter,)
    .filter(function isAbsoluteEntry(entry,) {
      return isAbsolute(entry,);
    },)
    .map(function compositorIn(entry,) {
      return join(
        entry,
        COMPOSITOR_EXECUTABLE,
      );
    },);
}

/**
 Whether a path is a file this process may run.
 
 @param candidate - absolute path of a possible compositor
 
 @returns true when the path exists and is executable
 
 @example
 ```ts
 await isExecutable('/usr/bin/env',); // true
 ```
 */
async function isExecutable(candidate: string,): Promise<boolean> {
  /**
   Tagged logger naming the probe.
   */
  const rl = tagged({
    tag: isExecutable.name,
    l: logger,
  },);
  try {
    await access(
      candidate,
      constants.X_OK,
    );
    return true;
  }
  catch (error: unknown) {
    rl.debug(`${candidate} is not an executable compositor: ${String(error,)}`,);
    return false;
  }
}

/**
 Finds the compositor the toolchain installed: the first executable of that name on the search path.
 
 @param searchPath - the `PATH` to search, which the repository environment gives the toolchain's links folder
 
 @returns the absolute path of the compositor executable
 
 @throws CheckFailureError when no entry of the search path holds an executable compositor
 
 @example
 ```ts
 const path = await installedCompositorPath({ searchPath: process.env.PATH ?? '', },);
 ```
 */
export async function installedCompositorPath({ searchPath, }: { readonly searchPath: string; },): Promise<string> {
  /**
   Tagged logger naming the lookup.
   */
  const rl = tagged({
    tag: installedCompositorPath.name,
    l: logger,
  },);

  /**
   Where the compositor could be, in search order.
   */
  const candidates = compositorCandidates(searchPath,);

  /**
   Whether each candidate is executable, in the order of the candidates; the probes run together.
   */
  const executable = await Promise.all(candidates.map(isExecutable,),);

  /**
   The first executable candidate in search order, as a shell would pick it.
   */
  const found = candidates.find(function isExecutableCandidate(
    _candidate,
    index,
  ) {
    return executable[index] === true;
  },);
  if (found !== undefined) {
    rl.debug(`found the compositor at ${found}`,);
    return found;
  }

  /**
   The searched folders, for the message.
   */
  const folders = candidates.map(function folderOf(candidate,) {
    return dirname(candidate,);
  },);
  throw new CheckFailureError(
    `no executable ${COMPOSITOR_EXECUTABLE} in any of the ${candidates.length} absolute folders of PATH (`
      + `${folders.length === 0 ? 'none' : folders.join(', ',)}); `
      + `install it with "pants --no-pantsd export-codegen //:chromapm.install" and run it with `
      + `.cache/chromapm-bin on PATH, or set E2E_COMPOSITOR to the compositor executable`,
  );
}
