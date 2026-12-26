/**
 A pretend guest on this host whose `/root` only its stand-in `sudo` may enter,
 for the cases about files brought back from a `run-commit` machine.

 A stand-in written by hand. The guest's `/root` is a folder with no
 permissions, `sudo` opens it for one command, and `scp` refuses every path
 below the guest's `/root` in the words OpenSSH's `scp` had, on 2026-12-25, both
 for a file in a folder it may not enter and for a file that is not there. The
 guest's command lines run in this host's `/bin/sh` with this host's coreutils,
 so it shows what they do, and nothing about Google Cloud.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  copyFile,
  mkdir,
  readdir,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

/**
 Where the guest's closed folder begins in a path the guest is asked about.
 */
const GUEST_ROOT_PREFIX = '/root/';

/**
 Where the guest's login account home begins in a path the guest is asked
 about.
 */
const GUEST_HOME_PREFIX = '/home/ubuntu/';

/**
 Permissions of the guest's `/root` while no `sudo` command runs.
 */
const CLOSED = 0o000;

/**
 Permissions that open it again.
 */
const OPEN = 0o700;

/**
 Start of a detached guest runner's own run folder under the guest's temporary
 folder.
 */
const DETACHED_RUN_FOLDER_PREFIX = 'mvm-run-';

/**
 Hexadecimal digits after the prefix in a detached guest runner's run folder:
 the 32 digits of a UUID with its dashes removed (`run-commit-detached-stream.ts`,
 `run-commit-guest-runner.ts`).
 */
const DETACHED_RUN_FOLDER_HEX_LENGTH = 32;

/**
 Whether a name is a detached guest runner's own run folder under the guest's
 temporary folder.

 @param name - entry name of the guest's temporary folder

 @returns whether the name is `mvm-run-` followed by 32 lowercase hexadecimal digits

 @example
 ```ts
 isDetachedRunFolder('mvm-run-0123456789abcdef0123456789abcdef'); // true
 ```
 */
function isDetachedRunFolder(name: string,): boolean {
  if (!name.startsWith(DETACHED_RUN_FOLDER_PREFIX,))
    return false;
  /**
   Characters after the prefix.
   */
  const suffix = name.slice(DETACHED_RUN_FOLDER_PREFIX.length,);
  if (suffix.length !== DETACHED_RUN_FOLDER_HEX_LENGTH)
    return false;
  for (const character of suffix) {
    /**
     Whether the character is a decimal digit.
     */
    const isDigit = (character >= '0') && (character <= '9');
    /**
     Whether the character is a lowercase hexadecimal letter.
     */
    const isHexLetter = (character >= 'a') && (character <= 'f');
    if ((!isDigit) && (!isHexLetter))
      return false;
  }
  return true;
}

/**
 One prepared guest.

 @example
 ```ts
 await using guest = await prepareStandInGuest({ folder, repository: '/root/work' });
 ```
 */
export type StandInGuest = {
  /**
   Folder holding the guest.
   */
  readonly folder: string;
  /**
   Where the guest's temporary files go.
   */
  readonly temporary: string;
  /**
   Opens the closed folder again, so the case's folders can be removed.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Words of the stand-in `sudo`. A lock keeps two commands that run at once from
 closing the folder under each other.

 @param folder - folder holding the guest

 @returns the script
 */
function sudoScriptOf(folder: string,): string {
  return [
    '#!/bin/sh',
    'while [ "$1" != "--" ]; do shift; done',
    'shift',
    `exec flock '${join(
      folder,
      'sudo.lock',
    )}' sh -c 'chmod u+rwx "$0"; "$@"; status=$?; chmod 000 "$0"; exit "$status"' '${join(
      folder,
      'root',
    )}' "$@"`,
    '',
  ].join('\n',);
}

/**
 A command line with the guest's `/root` read as the pretend guest's own folder.
 Only a quoted word that begins there is a path of the guest's. A word that
 begins with the pretend guest's folder, which may itself lie below this host's
 `/root`, stays as it is.

 @param command - line the guest was asked to run

 @param folder - folder holding the guest

 @returns the line this host runs
 */
function onThisHost({
  command,
  folder,
}: {
  readonly command: string;
  readonly folder: string;
},): string {
  return command.split(folder,)
    .map(function guestPathsMoved(part,) {
      return part.replaceAll(
        GUEST_ROOT_PREFIX,
        `${join(
          folder,
          'root',
        )}/`,
      );
    },)
    .join(folder,);
}

/**
 Maps one guest path into this host's pretend guest folder: a path below `/root`
 or the login account's home moves under the folder, and a path already there
 stays as it is.

 @param guestPath - path the guest names

 @param folder - folder holding the guest

 @returns the host path

 @example
 ```ts
 standInGuestHostPath({ folder: '/g', guestPath: '/root/a' }); // '/g/root/a'
 ```
 */
export function standInGuestHostPath({
  folder,
  guestPath,
}: {
  readonly folder: string;
  readonly guestPath: string;
},): string {
  if (guestPath.startsWith(`${folder}/`,))
    return guestPath;
  if (guestPath.startsWith(GUEST_ROOT_PREFIX,)) {
    return join(
      folder,
      guestPath,
    );
  }
  if (guestPath.startsWith(GUEST_HOME_PREFIX,)) {
    return join(
      folder,
      'home',
      'ubuntu',
      guestPath.slice(GUEST_HOME_PREFIX.length,),
    );
  }
  return guestPath;
}

/**
 Runs one command in the pretend guest and answers its status and both streams.

 @param command - line the guest's shell reads

 @param folder - folder holding the guest

 @param input - text the command's standard input receives, when any

 @returns status and both streams

 @example
 ```ts
 await runStandInGuestCommand({ command: 'true', folder });
 ```
 */
export async function runStandInGuestCommand({
  command,
  folder,
  input,
}: {
  readonly command: string;
  readonly folder: string;
  readonly input?: string;
},): Promise<{
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string
}> {
  /**
   Where the guest's temporary files go.
   */
  const temporary = join(
    folder,
    'tmp',
  );
  /**
   The command's process.
   */
  const child = spawn(
    '/bin/sh',
    [
      '-c',
      onThisHost({
        command,
        folder,
      },),
    ],
    {
      cwd: temporary,
      env: {
        PATH: `${join(
          folder,
          'bin',
        )}:/usr/bin:/bin`,
        TMPDIR: temporary,
      },
      stdio: [
        (input === undefined) ? 'ignore' : 'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Chunks of standard output.
   */
  const out: Buffer[] = [];
  /**
   Chunks of standard error.
   */
  const err: Buffer[] = [];
  /**
   Standard output stream of the command.
   */
  const { stdout, } = child;
  stdout?.on(
    'data',
    function printed(chunk: Buffer,) {
      out.push(chunk,);
    },
  );
  /**
   Standard error stream of the command.
   */
  const { stderr, } = child;
  stderr?.on(
    'data',
    function complained(chunk: Buffer,) {
      err.push(chunk,);
    },
  );
  if (input !== undefined) {
    /**
     Standard input stream of the command.
     */
    const { stdin, } = child;
    stdin?.on(
      'error',
      function ignoreClosedInput() {
        // A command that reads nothing may have ended before its input is written.
      },
    );
    stdin?.end(input,);
  }
  /**
   What the close event carried.
   */
  const closed: unknown[] = await once(
    child,
    'close',
  );
  /**
   Exit status.
   */
  const [code,] = closed;
  /**
   Complete standard error bytes.
   */
  const stderrBytes = Buffer.concat(err,);
  /**
   Complete standard output bytes.
   */
  const stdoutBytes = Buffer.concat(out,);
  return {
    status: ((typeof code) === 'number') ? code : 1,
    stderr: stderrBytes.toString('utf8',),
    stdout: stdoutBytes.toString('utf8',),
  };
}

/**
 Makes a guest holding the named files below a folder of its `/root`.

 @param folder - folder to make the guest in

 @param repository - the guest's own path of the folder the files stand in

 @param files - contents of each file, by its name in that folder

 @param links - target of each symbolic link, by its name in that folder

 @param programs - shell lines of each program the guest has in place of the
 host's own, by the program's name

 @param gitDirectory - whether to make the empty `.git` folder, made when omitted

 @returns the guest

 @example
 ```ts
 await using guest = await prepareStandInGuest({ folder, repository: '/root/work', files: { a: Buffer.from('a') } });
 ```
 */
export async function prepareStandInGuest({
  folder,
  repository,
  files = {},
  gitDirectory = true,
  links = {},
  programs = {},
}: {
  readonly folder: string;
  readonly repository: string;
  readonly files?: Readonly<Record<string, Uint8Array>>;
  readonly gitDirectory?: boolean;
  readonly links?: Readonly<Record<string, string>>;
  readonly programs?: Readonly<Record<string, string>>;
},): Promise<StandInGuest> {
  /**
   The folder on this host that stands for the guest's repository.
   */
  const onHost = join(
    folder,
    repository,
  );
  /**
   Where the guest's temporary files go.
   */
  const temporary = join(
    folder,
    'tmp',
  );
  /**
   Where the stand-in `sudo` stands.
   */
  const sudo = join(
    folder,
    'bin',
    'sudo',
  );
  await Promise.all([
    mkdir(
      onHost,
      { recursive: true, },
    ),
    ...(gitDirectory
      ? [mkdir(
        join(
          onHost,
          '.git',
        ),
        { recursive: true, },
      ),]
      : []),
    mkdir(
      temporary,
      { recursive: true, },
    ),
    mkdir(
      dirname(sudo,),
      { recursive: true, },
    ),
  ],);
  await Promise.all([
    writeFile(
      sudo,
      sudoScriptOf(folder,),
      { mode: 0o755, },
    ),
    // A stand-in `systemd-run` that runs its command in the foreground, as
    // `--scope` does on a real guest.
    ...(Object.keys(programs,)
      .includes('systemd-run',)
      ? []
      : [writeFile(
        join(
          dirname(sudo,),
          'systemd-run',
        ),
        '#!/bin/sh\nwhile [ "$1" != "--" ] && [ $# -gt 0 ]; do shift; done\n[ "$1" = "--" ] && shift\nexec "$@"\n',
        { mode: 0o755, },
      ),]),
    // A stand-in `git` that remembers the commit the guest checkout asked for,
    // so a pretend guest needs no network to check out the run's commit.
    ...(Object.keys(programs,)
      .includes('git',)
      ? []
      : [writeFile(
        join(
          dirname(sudo,),
          'git',
        ),
        [
          '#!/bin/sh',
          'dir=.',
          'while [ "$1" = "-C" ]; do dir=$2; shift 2; done',
          'case "$1" in',
          '  rev-parse)',
          '    if [ -f "$dir/.git/stand-in-head" ]; then cat "$dir/.git/stand-in-head"; else exit 128; fi ;;',
          '  checkout|reset)',
          '    for last do :; done',
          String.raw`    printf "%s\n" "$last" > "$dir/.git/stand-in-head" ;;`,
          'esac',
          'exit 0',
          '',
        ].join('\n',),
        { mode: 0o755, },
      ),]),
    ...Object.entries(programs,)
      .map(async function install(entry: readonly [
        string,
        string,
      ],): Promise<void> {
        /**
         Name and shell lines of the program.
         */
        const [
          name,
          lines,
        ] = entry;
        await writeFile(
          join(
            dirname(sudo,),
            name,
          ),
          `#!/bin/sh\n${lines}\n`,
          { mode: 0o755, },
        );
      },),
    ...Object.entries(files,)
      .map(async function put([
        name,
        bytes,
      ],): Promise<void> {
        await writeFile(
          join(
            onHost,
            name,
          ),
          bytes,
        );
      },),
    ...Object.entries(links,)
      .map(async function link(entry: readonly [
        string,
        string,
      ],): Promise<void> {
        /**
         Name and target of the link.
         */
        const [
          name,
          target,
        ] = entry;
        await symlink(
          target,
          join(
            onHost,
            name,
          ),
        );
      },),
  ],);
  /**
   The login account's home on the guest.
   */
  await mkdir(
    join(
      folder,
      'home',
      'ubuntu',
    ),
    { recursive: true, },
  );
  /**
   The guest's closed folder.
   */
  const root = join(
    folder,
    'root',
  );
  await chmod(
    root,
    CLOSED,
  );
  return {
    folder,
    temporary,
    async [Symbol.asyncDispose](): Promise<void> {
      await chmod(
        root,
        OPEN,
      );
    },
  };
}

/**
 Reads a file below a pretend guest's `/root` as its stand-in root would, opening
 the closed folder for the read and closing it again.

 @param folder - folder holding the guest

 @param guestPath - guest path below `/root`

 @returns the file's bytes

 @example
 ```ts
 const bytes = await readStandInGuestFile({ folder, guestPath: '/root/work/out.bin' });
 ```
 */
export async function readStandInGuestFile({
  folder,
  guestPath,
}: {
  readonly folder: string;
  readonly guestPath: string;
},): Promise<Buffer> {
  /**
   The pretend guest's closed folder.
   */
  const root = join(
    folder,
    'root',
  );
  await chmod(
    root,
    OPEN,
  );
  /**
   Restores the closed folder once the read settles.
   */
  await using _closed = {
    async [Symbol.asyncDispose](): Promise<void> {
      await chmod(
        root,
        CLOSED,
      );
    },
  };
  return await readFile(join(
    folder,
    guestPath,
  ),);
}

/**
 Names in the guest's temporary folder other than a detached guest runner's own
 run folder, so a case checks that the copies a transfer made are gone without
 counting the runner's folder, which stays while a connection that comes back
 may read the command's status from it.

 @param folder - the guest's temporary folder

 @returns each entry that is not a runner's run folder

 @example
 ```ts
 await temporaryEntriesOtherThanRunnerFolders(guest.temporary); // []
 ```
 */
export async function temporaryEntriesOtherThanRunnerFolders(folder: string,): Promise<readonly string[]> {
  return (await readdir(folder,)).filter(function isNotRunnerFolder(name,) {
    return !isDetachedRunFolder(name,);
  },);
}

/**
 Runs one command line in the guest, as its login account, with this process's
 own output streams and exit status.

 @param command - line the guest's shell reads

 @param folder - folder holding the guest

 @example
 ```ts
 await answerStandInGuestCommand({ command: 'true', folder });
 ```
 */
export async function answerStandInGuestCommand({
  command,
  folder,
  input,
}: {
  readonly command: string;
  readonly folder: string;
  readonly input?: string;
},): Promise<void> {
  /**
   Where the guest's temporary files go.
   */
  const temporary = join(
    folder,
    'tmp',
  );
  /**
   The command's process.
   */
  const child = spawn(
    '/bin/sh',
    [
      '-c',
      onThisHost({
        command,
        folder,
      },),
    ],
    {
      cwd: temporary,
      env: {
        PATH: `${join(
          folder,
          'bin',
        )}:/usr/bin:/bin`,
        TMPDIR: temporary,
      },
      stdio: [
        (input === undefined) ? 'ignore' : 'pipe',
        'inherit',
        'inherit',
      ],
    },
  );
  if (input !== undefined) {
    child.stdin
      ?.on(
      'error',
      function ignoreClosedInput() {
          // A command that reads nothing may have ended before its input is
          // written, so the closed pipe's error event is expected.
      },
      );
    child.stdin
      ?.end(input,);
  }
  /**
   What the close event carried.
   */
  const closed: unknown[] = await once(
    child,
    'close',
  );
  /**
   Exit status.
   */
  const [code,] = closed;
  process.exitCode = ((typeof code) === 'number') ? code : 1;
}

/**
 Answers one copy from the guest, made as its login account.

 @param source - `account@machine:path` word of the copy

 @param destination - host path the file is written to

 @param folder - folder holding the guest

 @example
 ```ts
 await answerStandInGuestCopy({ source: 'ubuntu@mvm-dev:/tmp/a', destination: '/tmp/b', folder });
 ```
 */
export async function answerStandInGuestCopy({
  source,
  destination,
  folder,
}: {
  readonly source: string;
  readonly destination: string;
  readonly folder: string;
},): Promise<void> {
  /**
   Path asked for, after the colon that ends the machine's name.
   */
  const guestPath = source.slice(source.indexOf(':',) + 1,);
  /**
   What `scp` says of a path it cannot stat.
   */
  const refusal = `scp: ${guestPath}: No such file or directory\n`;
  if (guestPath.startsWith(GUEST_ROOT_PREFIX,) && (!guestPath.startsWith(`${folder}/`,))) {
    process.stderr
      .write(refusal,);
    process.exitCode = 1;
    return;
  }
  /**
   Host path the guest path names: the login home maps into the guest folder,
   and a path already inside the pretend guest's folder stays as it is.
   */
  const hostPath = (guestPath.startsWith(GUEST_HOME_PREFIX,)
    && (!guestPath.startsWith(`${folder}/`,)))
    ? join(
      folder,
      'home',
      'ubuntu',
      guestPath.slice(GUEST_HOME_PREFIX.length,),
    )
    : guestPath;
  try {
    await copyFile(
      hostPath,
      destination,
    );
  }
  catch (error: unknown) {
    process.stderr
      .write(`${refusal}stand-in: ${caughtValueText(error,)}\n`,);
    process.exitCode = 1;
  }
}

/**
 Answers one copy into the guest, made as its login account.

 @param source - host path the file is read from

 @param destination - `account@machine:path` word of the copy

 @param folder - folder holding the guest

 @example
 ```ts
 await answerStandInGuestPush({ source: '/tmp/a', destination: 'ubuntu@mvm-dev:/root/a', folder });
 ```
 */
export async function answerStandInGuestPush({
  source,
  destination,
  folder,
}: {
  readonly source: string;
  readonly destination: string;
  readonly folder: string;
},): Promise<void> {
  /**
   Path asked for, after the colon that ends the machine's name.
   */
  const guestPath = destination.slice(destination.indexOf(':',) + 1,);
  if (guestPath.startsWith(GUEST_ROOT_PREFIX,) && (!guestPath.startsWith(`${folder}/`,))) {
    process.stderr
      .write(`scp: dest open "${guestPath}": Permission denied\n`,);
    process.exitCode = 1;
    return;
  }
  /**
   Host path the guest path names: the login home maps into the guest folder,
   and a path already inside the pretend guest's folder stays as it is.
   */
  const hostPath = (guestPath.startsWith(GUEST_HOME_PREFIX,)
    && (!guestPath.startsWith(`${folder}/`,)))
    ? join(
      folder,
      'home',
      'ubuntu',
      guestPath.slice(GUEST_HOME_PREFIX.length,),
    )
    : guestPath;
  try {
    await copyFile(
      source,
      hostPath,
    );
  }
  catch (error: unknown) {
    process.stderr
      .write(`scp: ${guestPath}: ${caughtValueText(error,)} (stand-in)\n`,);
    process.exitCode = 1;
  }
}
