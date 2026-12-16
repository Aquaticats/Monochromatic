import {
  mkdir,
  mkdtempDisposable,
  readFile,
  stat,
} from 'node:fs/promises';
import { connect } from 'node:net';
import { homedir } from 'node:os';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  instanceOf,
  SERVICE_MODE_WORDS,
} from '../e2e/service-launch-fixture.ts';
import {
  assertServiceAnswers,
  makeService,
} from './native-perf-service.ts';
import { writeStandInNodePrograms } from './stand-in-node-program-files-for-tests.ts';

/**
 Private scratch parent shared with the benchmark itself, outside the repository, for the fixture trees of these
 controls: the programs, the journals and the Git directories. It holds no socket, because its length is the home
 folder's plus a part, and a socket's path must fit one socket address.
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

//region A folder a service's socket fits in

/**
 The bytes a socket address carries in its path name: `sun_path` holds 108 bytes, with the zero that ends the name
 (`src/native/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_socket_paths_and_unit_names_of_one_service_instance/service_instance.rs`, `SOCKET_ADDRESS_BYTES`, whose control binds both sides of the boundary).
 */
const SOCKET_ADDRESS_BYTES = 108;

/**
 The longest path a socket can bind, in bytes: the address less the zero that ends the name.
 */
const LONGEST_SOCKET_PATH_BYTES = SOCKET_ADDRESS_BYTES - 1;

/**
 The bytes a service's socket path takes below the folder a control makes for it: `makeService` puts the runtime
 directory at `r` and mkdtemp's six characters below that folder, which is eight bytes with the separator, and the
 socket at `monochromatic-git-policy-cli/<32-digit instance>.sock` below the runtime directory, which
 `socket_path_suffix_bytes` counts as 67 bytes for an instance this program names.
 */
const SOCKET_BYTES_BELOW_THE_FOLDER = 8 + 67;

/**
 The longest path of the folder a service's runtime directory stands in, in bytes.
 */
const LONGEST_SOCKET_FOLDER_BYTES = LONGEST_SOCKET_PATH_BYTES - SOCKET_BYTES_BELOW_THE_FOLDER;

/**
 The start of the folder's own name; mkdtemp replaces the six characters after it.
 */
const SOCKET_FOLDER_PREFIX = 'ps-';

/**
 The bytes of mkdtemp's random part of the folder's name.
 */
const MKDTEMP_RANDOM_BYTES = 6;

/**
 The places this account offers for the folder a service's runtime directory stands in, the longest first: the folder
 this package's fixtures keep their sockets in, the same place without the two segments the package adds, and the
 directory the wrapper itself serves a session's sockets in, which is the shortest place an account has
 (`src/native/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/runtime_directory_folders.rs`, `places_this_account_offers`).

 @returns the places, as spelled for this account
 */
function placesForASocketFolder(): readonly string[] {
  /**
   The places this account names and the package's own two.
   */
  const places: string[] = [
    scratchParent,
    join(
      homedir(),
      'temp',
    ),
  ];
  /**
   The session's runtime directory, where a session has one.
   */
  const runtime = process.env.XDG_RUNTIME_DIR;
  if (runtime !== undefined)
    places.push(runtime);
  return places;
}

/**
 The bytes the folder mkdtemp makes in a place takes: the place, a separator, the start of the name and mkdtemp's six
 random characters.

 @param place - the place the folder is made in

 @returns the folder's path in bytes
 */
function socketFolderBytesIn(place: string): number {
  return Buffer.byteLength(place) + 1 + SOCKET_FOLDER_PREFIX.length + MKDTEMP_RANDOM_BYTES;
}

/**
 Make the folder a service's runtime directory stands in, in the longest place this account offers that holds the
 socket's path, and remove it however the control ends.

 A socket path holds a number of bytes the kernel fixes, and the account's scratch folder under the home folder leaves
 room for it only while the home folder's name is short, which a system lets a person make any length. The places are
 tried from the package's own folder to the shortest this account has, and a place that leaves too little is named
 rather than assumed away (`src/native/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/runtime_directory_folders.rs`, `runtime_directory_parent`).

 @returns the folder, which removes itself when the caller's scope ends, so a failing assertion leaves none behind

 @throws Error naming the longest folder it needs and each place with its length when no place leaves room
 */
async function socketFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The places that hold the folder's name and the socket below it, longest first.
   */
  const fitting = placesForASocketFolder()
    .filter(function leavesRoom(place) {
      return socketFolderBytesIn(place) <= LONGEST_SOCKET_FOLDER_BYTES;
    });
  if (fitting.length === 0) {
    throw new Error(
      `no place this account offers leaves room for a folder a service's runtime directory stands in: the folder may take ${
        String(LONGEST_SOCKET_FOLDER_BYTES)
      } bytes, and the places are ${
        placesForASocketFolder()
          .map(function withItsLength(place) {
            return `${place} (${String(socketFolderBytesIn(place))} bytes)`;
          })
          .join(', ')
      }`,
    );
  }
  /**
   The longest place that fits, which is the one a control asks for.
   */
  const place = fitting[0] as string;
  await mkdir(
    place,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  return await mkdtempDisposable(join(
    place,
    SOCKET_FOLDER_PREFIX,
  ));
}

//endregion A folder a service's socket fits in

/**
 A fake service program: it records its arguments next to its socket and listens on the `--path` it is given, as the
 real service mode (`monochromatic-git-policy-cli service run`) does.
 */
const FAKE_SERVICE = `const { createServer } = require('node:net');
const { writeFileSync } = require('node:fs');
const arguments_ = process.argv.slice(2);
const socket = arguments_[arguments_.indexOf('--path') + 1];
writeFileSync(socket + '.arguments', JSON.stringify(arguments_));
createServer().listen(socket);
`;

/**
 A fake service program that ends at once, without listening.
 */
const FAILING_SERVICE = `process.exit(3);
`;

/**
 Make a scratch tree with the fake programs in it.

 @returns the tree, the fake service and the failing service; the tree removes itself when the caller's scope ends, so
   a failing assertion leaves no directory behind
 */
async function scratchTree(): Promise<{
  readonly root: string;
  readonly fake: string;
  readonly failing: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The new tree.
   */
  const directory = await mkdtempDisposable(join(
    scratchParent,
    'ps-',
  ));
  /**
   Path of the tree, which the fixture paths are built from.
   */
  const root = directory.path;
  /**
   Path of the fake service.
   */
  const fake = join(
    root,
    'fake-service',
  );
  /**
   Path of the failing service.
   */
  const failing = join(
    root,
    'failing-service',
  );
  await writeStandInNodePrograms({
    folder: root,
    programs: {
      'fake-service': FAKE_SERVICE,
      'failing-service': FAILING_SERVICE,
    },
  },);
  return {
    root,
    fake,
    failing,
    [Symbol.asyncDispose]: async function removeScratchTree(): Promise<void> {
      await directory.remove();
    },
  };
}

/**
 Whether something accepts connections on a socket path.

 @param socket - path of the unix socket

 @returns true when a connection was made
 */
async function accepts(socket: string): Promise<boolean> {
  return await new Promise<boolean>(function attempt(resolve) {
    /**
     The connection attempt.
     */
    const connection = connect(socket);
    connection.once(
      'connect',
      function connected() {
        connection.destroy();
        resolve(true);
      },
    );
    connection.once(
      'error',
      function refused() {
        resolve(false);
      },
    );
  });
}

/**
 Put a fake `git` into `root/bin` that stands for the wrapper's answer to `git monochromatic-git-policy-cli service status`.

 @param root - scratch root that holds `bin`

 @param status - exit status the fake wrapper ends with

 @param stderr - words it prints
 */
async function fakeWrapper({
  root,
  status,
  stderr,
}: {
  readonly root: string;
  readonly status: number;
  readonly stderr: string;
}): Promise<void> {
  /**
   Path of the fake wrapper, whose name `PATH` looks up.
   */
  const program = join(
    root,
    'bin',
    'git',
  );
  await writeStandInNodePrograms({
    folder: join(
      root,
      'bin',
    ),
    programs: {
      git: `if (process.argv.slice(2).join(' ') !== 'monochromatic-git-policy-cli service status') process.exit(99);
if (!process.env.XDG_RUNTIME_DIR) process.exit(98);
process.stderr.write(${JSON.stringify(stderr)});
process.exit(${String(status)});
`,
    },
  },);
}

await describe({
  name: makeService.name,
  children: [
    it({
      name: 'serves each worktree under the instance name and socket the wrapper derives, and stops them all',
      fn: async () => {
        await using tree = await scratchTree();
        await using sockets = await socketFolder();
        const { root, fake, } = tree;
        await mkdir(join(
          root,
          'home',
        ));
        const first = join(
          root,
          'first',
          '.git',
        );
        const second = join(
          root,
          'second',
          '.git',
        );
        await mkdir(
          first,
          { recursive: true, },
        );
        await mkdir(
          second,
          { recursive: true, },
        );
        const service = await makeService({
          program: fake,
          root,
          scratchParent: sockets.path,
        });
        await service.serve(first);
        await service.serve(second);
        const names = await Promise.all([
          first,
          second,
        ].map(function nameOf(gitDir) {
          return instanceOf(gitDir);
        }));
        expect(names[0]).not.toBe(names[1]);
        await Promise.all(names.map(async function checkServed(name) {
          const socket = join(
            service.runtime,
            'monochromatic-git-policy-cli',
            `${name}.sock`,
          );
          expect(await accepts(socket)).toBe(true);
          const recorded: unknown = JSON.parse(await readFile(
            `${socket}.arguments`,
            'utf8',
          ));
          expect(recorded).toEqual([
            ...SERVICE_MODE_WORDS,
            '--journal',
            join(
              root,
              'journal',
            ),
            '--path',
            socket,
            '--instance',
            name,
          ]);
        }));
        await service.stop();
        await expect(stat(service.runtime)).rejects.toThrow();
      },
    }),
    it({
      name: 'fails naming the worktree when its service ends without listening',
      fn: async () => {
        await using tree = await scratchTree();
        await using sockets = await socketFolder();
        const { root, failing, } = tree;
        const gitDir = join(
          root,
          'repo',
          '.git',
        );
        await mkdir(
          gitDir,
          { recursive: true, },
        );
        const service = await makeService({
          program: failing,
          root,
          scratchParent: sockets.path,
        });
        await expect(service.serve(gitDir)).rejects.toThrow(gitDir);
        await service.stop();
      },
    }),
    it({
      name: 'fails before starting a service whose socket path a socket cannot bind',
      fn: async () => {
        await using tree = await scratchTree();
        const { root, fake, } = tree;
        const deep = join(
          root,
          'x'.repeat(100),
        );
        await mkdir(deep);
        const service = await makeService({
          program: fake,
          root,
          scratchParent: deep,
        });
        const gitDir = join(
          root,
          'repo',
          '.git',
        );
        await expect(service.serve(gitDir)).rejects.toThrow('longer than');
        await service.stop();
      },
    }),
  ],
});

await describe({
  name: assertServiceAnswers.name,
  children: [
    it({
      name: 'passes when the wrapper reports that the worktree service answers, and asks with the run runtime directory',
      fn: async () => {
        await using tree = await scratchTree();
        const { root, } = tree;
        await mkdir(join(
          root,
          'home',
        ));
        await fakeWrapper({
          root,
          status: 0,
          stderr: '',
        });
        await assertServiceAnswers({
          root,
          runtime: join(
            root,
            'rt',
          ),
          directory: root,
        });
      },
    }),
    it({
      name: 'fails naming the repository and the wrapper words when the service does not answer',
      fn: async () => {
        await using tree = await scratchTree();
        const { root, } = tree;
        await mkdir(join(
          root,
          'home',
        ));
        await fakeWrapper({
          root,
          status: 1,
          stderr: 'does not answer here',
        });
        /**
         Failure the refused answer raised, and nothing when it was accepted.
         */
        let failure: unknown;
        try {
          await assertServiceAnswers({
            root,
            runtime: join(
              root,
              'rt',
            ),
            directory: root,
          });
        } catch (error: unknown) {
          failure = error;
        }
        expect(failure).toBeInstanceOf(Error);
        expect((failure as Error).message).toContain(root);
        expect((failure as Error).message).toContain('does not answer here');
      },
    }),
  ],
});
