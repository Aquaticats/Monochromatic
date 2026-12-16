/**
 What a libvirt tool running inside the virt-manager Flatpak can see of mvm's
 images folder, and what to say when it can see nothing there.

 `libvirt-tools.ts` runs `virsh` and `qemu-img` inside the Flatpak when neither is
 on `PATH` (`doc/handover/mvm-flatpak-libvirt.md` records that route), and a
 sandbox sees only the folders its permissions name. The images folder moved into
 the account's cache folder, which is a folder a Flatpak does not grant by
 default, so this module answers two questions from the Flatpak's own metadata:

 - does a filesystem the application was granted hold the images folder?
 - when none does, which command grants it?

## Why `xdg-cache` is not the answer

`flatpak-metadata(5)` describes `xdg-cache` as "Directories defined by the
freedesktop.org Base Directory Specification", and `flatpak-run(1)` says Flatpak
"overrides the XDG environment variables to point sandboxed applications at their
writable filesystem locations below `~/.var/app/$PID/`", `XDG_CACHE_HOME` among
them. A grant of `xdg-cache` therefore hands the application its own cache folder,
mounted where `$HOME/.cache` is inside the sandbox, and the account's
`~/.cache/mvm/images` is not there. The folder has to be granted as a path, or the
whole home directory has to be.

## What this does not do

It changes no permission. `flatpak override` writes a file outside every checkout,
and a run of `mvm` has no business rewriting what a person granted an application;
mvm prints the command instead.

@module
 */

import {
  resolve,
  sep,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VIRT_MANAGER_FLATPAK, } from './libvirt-tools.ts';
import { spawn, } from './spawn.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds the permission read may take.

 `flatpak info` reads local files and prints, so a call slower than this is a
 Flatpak that is not answering. What the read adds is advice, so a create goes on
 without it rather than waiting for a Flatpak that will not answer.
 */
const PERMISSION_READ_DEADLINE_MS = 10_000;

/**
 Sentinel for "the permissions could not be read", which is not the same answer as
 "no grant reaches the folder": only the second is worth advice.
 */
const PERMISSIONS_UNREADABLE: unique symbol = Symbol('the application metadata could not be read',);

/**
 The key of the metadata group this module reads.
 */
const FILESYSTEMS_KEY = 'filesystems';

//region Reading the permissions

/**
 The filesystem grants in a Flatpak's effective metadata.

 `flatpak info --show-permissions <application>` prints the metadata groups the
 application runs with, one `key=value` per line, the values separated by `;`. Only
 the `filesystems` key is read here.

 @param printed - everything `flatpak info --show-permissions` printed

 @returns each granted filesystem without its `:ro`/`:rw`/`:create` suffix; none
 when the output holds no such key

 @example
 ```ts
 flatpakFilesystemGrants({ printed: '[Context]\nfilesystems=home;~/.cache/mvm;\n' });
 // => ['home', '~/.cache/mvm']
 ```
 */
export function flatpakFilesystemGrants({ printed, }: { readonly printed: string; },): readonly string[] {
  /**
   The metadata lines, without the padding the printed groups carry.
   */
  const lines: readonly string[] = printed.split('\n',)
    .map(function withoutPadding(line,) {
      return line.trim();
    },);
  /**
   The one line holding the key, `undefined` when the metadata names no filesystem.
   */
  const keyLine = lines
    .find(function isFilesystemsKey(line,) {
      return line.startsWith(`${FILESYSTEMS_KEY}=`,);
    },);
  if (keyLine === undefined)
    return [];
  return keyLine
    .slice(FILESYSTEMS_KEY.length + 1,)
    .split(';',)
    .filter(function notEmpty(entry,) {
      return entry !== '';
    },)
    .map(function withoutAccess(entry,) {
      /**
       The grant up to its `:ro`/`:rw`/`:create` suffix.
       */
      const [grant,] = entry.split(':',);
      return grant ?? '';
    },);
}

/**
 Whether one filesystem grant reaches a path.

 `flatpak-metadata(5)` says what each keyword names: `home` is "the entire home
 directory"; `host` is "the entire host file system, except for directories that
 are handled specially by Flatpak" (`/home` among the directories it shares), and
 `host-root` "the complete host operating system" below `/run/host/root`. A grant
 of `~/path` or `/path` names that one directory. Every other keyword names a
 folder that is not this one: `xdg-cache`, `xdg-data`, `xdg-config`, `xdg-run` and
 the special directories are mounted where `flatpak-run(1)` puts them, `host-os`
 and `host-etc` are below `/run/host`.

 @param grant - one entry of the `filesystems` key, without its access suffix

 @param home - the account's home directory, which `~` is relative to

 @param path - absolute path to test

 @returns whether a tool with this grant can open `path`

 @example
 ```ts
 flatpakGrantReaches({ grant: 'home', home: '/home/somebody', path: '/home/somebody/.cache/mvm' }); // true
 flatpakGrantReaches({ grant: 'xdg-cache', home: '/home/somebody', path: '/home/somebody/.cache/mvm' }); // false
 ```
 */
export function flatpakGrantReaches({
  grant,
  home,
  path,
}: {
  readonly grant: string;
  readonly home: string;
  readonly path: string;
},): boolean {
  /**
   The path with its relative parts resolved, which is what a grant is compared
   with.
   */
  const wanted = resolve(path,);

  /**
   Whether a folder holds `wanted`, or is it.

   @param folder - absolute path of one granted folder

   @returns whether `wanted` is that folder or stands inside it
   */
  function holds(folder: string,): boolean {
    /**
     The folder without a trailing separator, so `/a/b/` reads as `/a/b`.
     */
    const trimmed = folder.endsWith(sep,)
      ? folder.slice(
        0,
        -1,
      )
      : folder;
    return (wanted === trimmed)
      || wanted.startsWith(`${trimmed}${sep}`,);
  }

  if (grant === 'home')
    return holds(resolve(home,),);
  if ((grant === 'host') || (grant === 'host-root'))
    return true;
  if (grant.startsWith('~/',))
    return holds(
      resolve(
        home,
        grant.slice(2,),
      ),
    );
  if (grant.startsWith('/',))
    return holds(resolve(grant,),);
  return false;
}

//endregion Reading the permissions

//region What mvm says

/**
 Reads one application's effective metadata, or says it could not.

 @param readPermissions - prints one application's metadata; a test hands in the
 printer it wants

 @returns the printed metadata, or {@link PERMISSIONS_UNREADABLE}

 @example
 ```ts
 const printed = await permissionsOf({ readPermissions: printFlatpakPermissions });
 ```
 */
async function permissionsOf({
  readPermissions,
}: {
  readonly readPermissions: (application: string,) => Promise<string>;
},): Promise<string | typeof PERMISSIONS_UNREADABLE> {
  /**
   Logger scoped to the read so a failure names it.
   */
  const rl = tagged({
    tag: permissionsOf.name,
    l,
  },);
  try {
    return await readPermissions(VIRT_MANAGER_FLATPAK,);
  }
  catch (error) {
    rl.debug(
      `could not read the permissions of the ${VIRT_MANAGER_FLATPAK} Flatpak: ${caughtValueText(error,)}`,
    );
    return PERMISSIONS_UNREADABLE;
  }
}

/**
 Says what to run when the Flatpak running libvirt and QEMU cannot see mvm's
 images folder.

 Says nothing when a grant reaches the folder, and nothing when the permissions
 cannot be read: a sandbox that refuses the folder says so itself when a tool
 fails, and advice invented from a failed read would be worse than silence.

 @param imagesFolder - folder holding the images a libvirt tool has to read

 @param home - the account's home directory, which a `~` grant is relative to

 @param readPermissions - prints one application's metadata; the default asks
 `flatpak`, and a test hands in the printer it wants

 @returns the lines it printed; empty when it printed none

 @example
 ```ts
 const said = await sayWhenTheFlatpakCannotSeeTheImages({
   home: '/home/somebody',
   imagesFolder: '/home/somebody/.cache/mvm/images',
 });
 ```
 */
export async function sayWhenTheFlatpakCannotSeeTheImages({
  home,
  imagesFolder,
  readPermissions = printFlatpakPermissions,
}: {
  readonly home: string;
  readonly imagesFolder: string;
  readonly readPermissions?: (application: string,) => Promise<string>;
},): Promise<readonly string[]> {
  /**
   Logger scoped to this check so its outcome is attributable.
   */
  const rl = tagged({
    tag: sayWhenTheFlatpakCannotSeeTheImages.name,
    l,
  },);

  /**
   The application's effective metadata, or the sentinel for one that could not be
   read.
   */
  const printed = await permissionsOf({ readPermissions, },);
  if (printed === PERMISSIONS_UNREADABLE)
    return [];

  /**
   Whether any grant holds the images folder.
   */
  const reachable = flatpakFilesystemGrants({ printed, },)
    .some(function reaches(grant,) {
      return flatpakGrantReaches({
        grant,
        home,
        path: imagesFolder,
      },);
    },);
  if (reachable)
    return [];

  /**
   What grants the folder, and why the natural-looking grant does not.
   */
  const grant = `flatpak override --user --filesystem=${imagesFolder} ${VIRT_MANAGER_FLATPAK}`;
  /**
   The line a person reads, which names the folder and the command.
   */
  const said =
    `mvm's images are in ${imagesFolder}, and the ${VIRT_MANAGER_FLATPAK} Flatpak runs libvirt and QEMU with no access to it, `
      + 'so a guest made there cannot open the template it was made from. '
      + `Grant the folder to the Flatpak with \`${grant}\`, which keeps every other folder the sandbox had. `
      + '`--filesystem=xdg-cache` does not do this: Flatpak points a sandbox\'s XDG_CACHE_HOME at its own folder '
      + 'below ~/.var/app, so that grant hands the application its own cache and not the account\'s.';
  rl.info(said,);
  return [said,];
}

/**
 Prints one Flatpak application's effective metadata.

 @param application - Flatpak application identifier

 @returns everything `flatpak info --show-permissions` printed

 @throws {@link ExecutableNotFoundError} when `flatpak` is not installed

 @throws {@link CommandFailedError} when `flatpak` refuses, such as for an
 application that is not installed

 @example
 ```ts
 const printed = await printFlatpakPermissions('org.virt_manager.virt-manager');
 ```
 */
async function printFlatpakPermissions(application: string,): Promise<string> {
  return await spawn({
    args: [
      'info',
      '--show-permissions',
      application,
    ],
    command: 'flatpak',
    deadlineMs: PERMISSION_READ_DEADLINE_MS,
  },);
}

//endregion What mvm says
