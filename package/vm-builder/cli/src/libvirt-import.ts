/**
 Puts the built qcow2 into libvirt as a domain: the copy QEMU may open, the definition `virsh define` installs, and the
 Flatpak grant virt-manager needs to reach the disk.

 `import.ts` and `build-and-import.ts` both run these steps, so each command has one owner and one unit test that records
 it instead of running it: this host has no hypervisor, and a test must not create or change a libvirt domain.
 */
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { generateDomainXml, } from './domain-xml.ts';
import {
  type CommandRunner,
  exec,
} from './exec.ts';
import { resolveCurrentUser, } from './output-ownership.ts';

/**
 Application ID of the virt-manager Flatpak, which the overrides name.
 */
const VIRT_MANAGER_FLATPAK_ID = 'org.virt_manager.virt-manager';

/**
 Suffixes `flatpak override --filesystem` accepts on a path, which a comparison of granted paths drops
 (`flatpak-override(1)`, `--filesystem`: "The optional :ro suffix", `:rw` and `:create`).
 */
const FILESYSTEM_SUFFIXES: readonly string[] = [
  ':ro',
  ':rw',
  ':create',
];

/**
 Copies the built qcow2 where QEMU may open it, then hands the copy to the user running the pipeline.

 Both commands run as root: the destination directory is root-owned, and the root-owned `sudo cp` leaves the copy owned
 by root, which the user's QEMU process could not write. The owner comes from {@link resolveCurrentUser}, the one rule
 both entry points use, rather than from a field each caller could fill differently.

 @param sourcePath - Qcow2 the converter produced

 @param destinationPath - Path of the copy inside the libvirt images directory

 @param env - environment to read the account name from, normally `process.env`; a test passes a fixture instead

 @param runner - Command runner; tests pass one that records the calls instead of running them

 @throws `SubprocessError` from {@link exec} when the copy or the ownership change fails

 @example
 ```ts
 await copyDiskImageIntoLibvirt({
   sourcePath: '/home/user/.cache/monochromatic-dev/vm-builder/output/qcow2/disk.qcow2',
   destinationPath: '/var/lib/libvirt/images/monochromatic-dev.qcow2',
   env: process.env,
 },);
 ```
 */
export async function copyDiskImageIntoLibvirt(
  {
    sourcePath,
    destinationPath,
    env,
    runner = exec,
  }: {
    readonly sourcePath: string;
    readonly destinationPath: string;
    readonly env: Readonly<NodeJS.ProcessEnv>;
    readonly runner?: CommandRunner;
  },
): Promise<void> {
  /**
   Login name the copy is handed back to, resolved by the package's one owner rule.
   */
  const owner = resolveCurrentUser({ env, },);
  console.log(`[vm-builder] copying ${sourcePath} to ${destinationPath}...`,);
  await runner({
    cmd: 'sudo',
    args: [
      'cp',
      sourcePath,
      destinationPath,
    ],
  },);
  await runner({
    cmd: 'sudo',
    args: [
      'chown',
      `${owner}:${owner}`,
      destinationPath,
    ],
  },);
}

/**
 Renders the domain document into the output directory and defines it on the given connection.

 The document is written first because `virsh define` reads a path, and keeping it beside the built image lets a later run
 inspect what the domain was defined from.

 @param name - Libvirt domain name to create

 @param memoryMib - Guest memory in MiB as the renderer takes it

 @param vcpus - Guest vCPU count as the renderer takes it

 @param uri - Libvirt connection URI the definition is made on

 @param qcow2Path - Absolute path of the disk image the domain boots

 @param outputDirectory - Directory the document is written into

 @param runner - Command runner; tests pass one that records the calls instead of defining a domain

 @throws `SubprocessError` from {@link exec} when `virsh define` fails

 @example
 ```ts
 await installDomainIntoLibvirt({
   name: 'monochromatic-dev',
   memoryMib: '16384',
   vcpus: '8',
   uri: 'qemu:///session',
   qcow2Path: '/var/lib/libvirt/images/monochromatic-dev.qcow2',
   outputDirectory: '/home/user/.cache/monochromatic-dev/vm-builder/output',
 },);
 ```
 */
export async function installDomainIntoLibvirt(
  {
    name,
    memoryMib,
    vcpus,
    uri,
    qcow2Path,
    outputDirectory,
    runner = exec,
  }: {
    readonly name: string;
    readonly memoryMib: string;
    readonly vcpus: string;
    readonly uri: string;
    readonly qcow2Path: string;
    readonly outputDirectory: string;
    readonly runner?: CommandRunner;
  },
): Promise<void> {
  console.log(`[vm-builder] importing '${name}' into libvirt from ${qcow2Path}...`,);
  /**
   On-disk location of the rendered document; `virsh define` reads from this path, not stdin.
   */
  const domainXmlPath = join(
    outputDirectory,
    'domain.xml',
  );
  await writeFile(
    domainXmlPath,
    generateDomainXml({
      name,
      memoryMib,
      vcpus,
      qcow2Path,
    },),
  );
  await runner({
    cmd: 'virsh',
    args: [
      '--connect',
      uri,
      'define',
      domainXmlPath,
    ],
  },);
}

/**
 Grants the virt-manager Flatpak read-write access to the output directory, and retires the grant older versions
 made for a checkout's `output` folder.

 No-op when virt-manager is not installed as a Flatpak: the probe's failure is logged via {@link caughtValueText} and
 the pipeline carries on, because the domain is defined either way.

 The grant names the output directory by absolute path. `flatpak-override(1)` lists "an absolute path" among the
 values `--filesystem` takes, and `flatpak-metadata(5)` calls `/path` "an arbitrary absolute path" while documenting a
 relocation in the sandbox only for the `host-*` keywords, which are mounted under `/run/host`; the `xdg-cache`
 keyword is not used here because `flatpak-run(1)` documents that the sandbox's `XDG_CACHE_HOME` points at
 `~/.var/app/<app id>/cache`, so that keyword names the sandbox's cache folder and not the host folder the builder
 wrote into.

 The old grant exposed a whole checkout's `output` folder to virt-manager for good, and nothing reads that folder
 any more. It is removed rather than left behind, but only when `flatpak override --user --show` names it: a
 `--nofilesystem` for a path that was never granted also writes a lasting denial, which a run of the old code would
 leave behind for every checkout it ran in.

 @param outputDirectory - directory in the account's cache folder the Flatpak is granted

 @param retiredOutputDirectory - a checkout's `output` folder, granted by older versions of this package

 @param runner - Command runner; tests pass one that records the calls instead of overriding a Flatpak

 @throws `SubprocessError` from {@link exec} when the probe succeeds and granting or retiring fails

 @example
 ```ts
 await grantFlatpakAccess({
   outputDirectory: '/home/user/.cache/monochromatic-dev/vm-builder/output',
   retiredOutputDirectory: '/repo/package/vm-builder/cli/output',
 },);
 ```
 */
export async function grantFlatpakAccess(
  {
    outputDirectory,
    retiredOutputDirectory,
    runner = exec,
  }: {
    readonly outputDirectory: string;
    readonly retiredOutputDirectory: string;
    readonly runner?: CommandRunner;
  },
): Promise<void> {
  try {
    await runner({
      cmd: 'flatpak',
      args: [
        'info',
        VIRT_MANAGER_FLATPAK_ID,
      ],
    },);
  }
  catch (error) {
    console.warn(
      `[vm-builder] virt-manager Flatpak probe failed; skipping the filesystem grant for ${outputDirectory}: ${caughtValueText(error,)}`,
    );
    return;
  }
  await retireGrantForRetiredOutputDirectory({
    outputDirectory,
    retiredOutputDirectory,
    runner,
  },);
  console.log(`[vm-builder] granting virt-manager Flatpak access to ${outputDirectory}...`,);
  await runner({
    cmd: 'flatpak',
    args: [
      'override',
      '--user',
      `--filesystem=${outputDirectory}`,
      VIRT_MANAGER_FLATPAK_ID,
    ],
  },);
}

/**
 Reads the filesystem entries a per-application Flatpak override grants, as `flatpak override --user --show` prints
 them.

 A negated entry (`!path`, what `--nofilesystem` writes) is not a grant and is left out, so a grant this code already
 retired is not retired again.

 @param overrides - output of `flatpak override --user --show`, or the override file's own text

 @returns Absolute paths the override grants, without the `:ro`, `:rw` or `:create` suffixes

 @example
 ```ts
 const granted = grantedFileSystemPaths({ overrides: '[Context]\nfilesystems=/repo/output;\n', });
 // ['/repo/output']
 ```
 */
export function grantedFileSystemPaths({ overrides, }: { readonly overrides: string; },): readonly string[] {
  /**
   Every absolute path the override's `filesystems` entries name.
   */
  const granted: string[] = [];
  for (const line of overrides.split('\n',)) {
    /**
     The line without the indentation an override file may hold.
     */
    const trimmed = line.trim();
    /**
     Where the line's key ends, or one past its length when it sets no key at all.
     */
    if (!trimmed.includes('=',)) {
      continue;
    }
    /**
     Where the line's key ends.
     */
    const keyEnds = trimmed.indexOf('=',);
    /**
     Name of the key this line sets, compared without its case.
     */
    const key = trimmed.slice(
      0,
      keyEnds,
    );
    /**
     The key without the spacing and the case an override file may spell it in.
     */
    const keyName = key.trim()
      .toLowerCase();
    if (keyName !== 'filesystems') {
      continue;
    }
    /**
     The entries this line's list holds.
     */
    const entries = trimmed
      .slice(keyEnds + 1,)
      .split(';',);
    for (const entry of entries) {
      /**
       Path the entry names, without the whitespace around it or its access suffix.
       */
      const path = grantedPathOf({ entry, },);
      if (path === '') {
        continue;
      }
      if (path.startsWith('!',)) {
        continue;
      }
      if (path.startsWith('#',)) {
        continue;
      }
      granted.push(path,);
    }
  }
  return granted;
}

/**
 Drops one suffix `--filesystem` accepts from a granted entry.

 An index scan rather than a pattern, so an entry holding a colon of its own is compared as it stands.

 @param entry - one entry of a `filesystems` list

 @returns The path the entry names, without its access suffix

 @example
 ```ts
 grantedPathOf({ entry: '/repo/output:ro' }); // '/repo/output'
 ```
 */
function grantedPathOf({ entry, }: { readonly entry: string; },): string {
  /**
   The entry without the whitespace a hand-written override file may leave around it.
   */
  const trimmed = entry.trim();
  for (const suffix of FILESYSTEM_SUFFIXES) {
    if (trimmed.endsWith(suffix,)) {
      return trimmed.slice(
        0,
        trimmed.length - suffix.length,
      );
    }
  }
  return trimmed;
}

/**
 Reports whether the per-application override file names a grant for the retired folder.

 A read that fails is reported and answers that no grant is listed, because an override file this code cannot read is
 not evidence that the grant is absent: the warning names the two commands a person runs to look and to remove it.

 @param retiredOutputDirectory - checkout folder an older version of this package granted

 @param runner - Command runner; tests pass one that records the calls

 @returns Whether the override file names the retired folder
 */
async function retiredGrantIsListed(
  {
    retiredOutputDirectory,
    runner,
  }: {
    readonly retiredOutputDirectory: string;
    readonly runner: CommandRunner;
  },
): Promise<boolean> {
  try {
    /**
     The override file as `flatpak override --user --show` prints it.
     */
    const overrides = await runner({
      cmd: 'flatpak',
      args: [
        'override',
        '--user',
        '--show',
        VIRT_MANAGER_FLATPAK_ID,
      ],
    },);
    return grantedFileSystemPaths({ overrides, },)
      .includes(retiredOutputDirectory,);
  }
  catch (error) {
    console.warn(
      `[vm-builder] could not read the virt-manager Flatpak overrides, so a grant older versions made for ${retiredOutputDirectory} is left as it is; check it with: flatpak override --user --show ${VIRT_MANAGER_FLATPAK_ID}, and remove it with: flatpak override --user --nofilesystem=${retiredOutputDirectory} ${VIRT_MANAGER_FLATPAK_ID} (${caughtValueText(error,)})`,
    );
    return false;
  }
}

/**
 Removes the grant older versions of this package made for a checkout's `output` folder, when one is there.

 @param outputDirectory - directory granted now, which is never retired

 @param retiredOutputDirectory - checkout folder an older version of this package granted

 @param runner - Command runner; tests pass one that records the calls

 @throws `SubprocessError` from {@link exec} when the removal of a grant the override file names fails
 */
async function retireGrantForRetiredOutputDirectory(
  {
    outputDirectory,
    retiredOutputDirectory,
    runner,
  }: {
    readonly outputDirectory: string;
    readonly retiredOutputDirectory: string;
    readonly runner: CommandRunner;
  },
): Promise<void> {
  if (retiredOutputDirectory === outputDirectory) {
    return;
  }
  /**
   Whether the override file this run read names the retired folder.
   */
  const listed = await retiredGrantIsListed({
    retiredOutputDirectory,
    runner,
  },);
  if (!listed) {
    return;
  }
  console.log(`[vm-builder] removing the virt-manager Flatpak grant older versions made for ${retiredOutputDirectory}...`,);
  await runner({
    cmd: 'flatpak',
    args: [
      'override',
      '--user',
      `--nofilesystem=${retiredOutputDirectory}`,
      VIRT_MANAGER_FLATPAK_ID,
    ],
  },);
}
