/**
 The tool releases a rented machine installs, read from the file that already owns them.

 A rented machine compiles this crate for a round, so it has to carry the compiler and the test runner this repository
 pins rather than whatever its distribution ships: the round's `check`, `clippy` and tests must mean the same thing on
 the machine as they mean here. Every release is a row of `chromapm.lock.json` (`tools.rust`,
 `tools.cargo:cargo-nextest`, `tools.pnpm`, `tools.node`, `tools.mise` and `tools.cargo:monochromatic-lint`), and mise hands this host
 exactly those, so the lock is read here and no version is typed into a script (`AGENTS.md` rule `OLR`: a version someone
 else owns is read from its owner).

 Unapproved and non-final: the owner declares completion.
 */
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { readFile, } from 'node:fs/promises';
import {
  resolve,
} from 'node:path';

import { RentedMachineError, } from './native-rented-machine-error.ts';

/**
 The lockfile that names the Rust toolchain and `cargo-nextest` this repository pins.

 `bin`, the package, `git-policy` and then `package`: the lock sits in the checkout's root, beside the root
 `mise.toml`.
 */
export const TOOLCHAIN_LOCK_PATH: string = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
  'chromapm.lock.json',
);

/**
 The releases and one program a rented machine installs.
 */
export type RentedMachinePins = {
  /**
   The Rust toolchain, spelled as rustup spells a toolchain such as `nightly-2026-11-30`.
   */
  readonly rust: string;
  /**
   The `cargo-nextest` release, spelled as its own releases are such as `0.9.152`.
   */
  readonly nextest: string;
  /**
   The `pnpm` release, its Linux tarball and that tarball's own digest, as the lock's `linux-x64` artifact row names
   them, which a repair control's real-tool search asks for.
   */
  readonly pnpm: {
    readonly release: string;
    readonly tarballUrl: string;
    readonly tarballSha256: string;
  };
  /**
   The Node release, its Linux tarball and that tarball's own digest, as the lock's `linux-x64` artifact row names them.

   A rented gate runs the package's own programs under this Node rather than the distribution's: the TypeScript checks a
   gate runs beside its suite are the workspace's, and the lock is what names the runtime they were written against.
   */
  readonly node: {
    readonly release: string;
    readonly tarballUrl: string;
    readonly tarballSha256: string;
  };
  /**
   The `mise` release, its Linux tarball and that tarball's own digest, as the lock's `linux-x64` artifact row names
   them.

   A task a merge runs through `mise run` is started by this task runner, and the release is the one this repository's
   lock names rather than one a distribution or the image ships. The tarball holds `bin/mise` at its root, which the
   preparation unpacks into the prefix and links by name.
   */
  readonly mise: {
    readonly release: string;
    readonly tarballUrl: string;
    readonly tarballSha256: string;
  };
  /**
   The repository linter's release, its Linux tarball and that tarball's own digest, as the lock's `linux-x64` row names
   them.

   `bin/the-crate-split-rounds-left-linter-reading.ts` starts the linter by the name `monochromatic-lint`, which this
   workstation resolves through the gitignored `.cache/toolchain-bin` its mise environment puts first on the search path.
   A rented machine carries neither that folder nor a distribution package of the program, so a gate installs the release
   this repository publishes rather than compiling one (`AGENTS.md` rule `CM7`).
   */
  readonly lint: {
    readonly release: string;
    readonly tarballUrl: string;
    readonly tarballSha256: string;
  };
};

/**
 The row of `chromapm.lock.json` that names `cargo-nextest`.
 */
const NEXTEST_ROW = 'cargo:cargo-nextest';

/**
 The row of `chromapm.lock.json` that names `pnpm`.
 */
const PNPM_ROW = 'pnpm';

/**
 The row of `chromapm.lock.json` that names Node.
 */
const NODE_ROW = 'node';

/**
 The row of `chromapm.lock.json` that names `mise`.
 */
const MISE_ROW = 'mise';

/**
 The row of `chromapm.lock.json` that names the repository linter.
 */
const LINT_ROW = 'cargo:monochromatic-lint';

/**
 The artifact row of `pnpm` a rented machine installs, which is the platform a `c3-16-flex` machine is.
 */
const PNPM_PLATFORM = 'linux-x64';

/**
 One field of a parsed JSON value, which is nothing when the value cannot hold fields.

 @param value - the value to read

 @param key - the field's name

 @returns what the field holds, or nothing when the value is not an object

 @example
 ```ts
 fieldOf({ value: { tools: {} }, key: 'tools' }); // {}
 fieldOf({ value: 'text', key: 'tools' }); // undefined
 ```
 */
function fieldOf({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): unknown {
  if (((typeof value) !== 'object') || (value === null))
    return undefined;
  return Reflect.get(
    value,
    key,
  );
}

/**
 The release one row of the lock names, walked to its own `version` field.

 @param lock - the parsed lock

 @param lockPath - the file being read, which a refusal names

 @param row - the row's path inside the lock, such as `tools.rust`

 @returns the release the row names

 @throws RentedMachineError when the path reaches no text, which is no release to install

 @example
 ```ts
 releaseOf({ lock, lockPath: TOOLCHAIN_LOCK_PATH, row: 'tools.rust' });
 ```
 */
function releaseOf({
  lock,
  lockPath,
  row,
}: {
  readonly lock: unknown;
  readonly lockPath: string;
  readonly row: string;
},): string {
  /**
   Every field name the walk meets, the `version` one included.
   */
  const names: readonly string[] = [
    ...row.split('.',),
    'version',
  ];
  /**
   What the walk found, which is no release unless the last field held text.
   */
  const found = names.reduce<unknown>(
    function step(
      value: unknown,
      name: string,
    ): unknown {
      return fieldOf({
        value,
        key: name,
      },);
    },
    lock,
  );
  if (((typeof found) !== 'string') || (found.length === 0)) {
    throw new RentedMachineError(
      `${lockPath} names no release for ${row}, and a rented machine installs only what this repository pins`,
    );
  }
  return found;
}

/**
 One text field of a row of the lock, refusing a row that names none.

 @param lock - the parsed lock

 @param lockPath - the file being read, which a refusal names

 @param row - the row's path inside the lock, such as `tools.pnpm.artifacts.linux-x64`

 @param field - the field's name inside that row

 @returns the text the field holds

 @throws RentedMachineError when the row holds no text in that field

 @example
 ```ts
 textOf({ lock, lockPath: TOOLCHAIN_LOCK_PATH, row: 'tools.pnpm.artifacts.linux-x64', field: 'url' });
 ```
 */
function textOf({
  lock,
  lockPath,
  row,
  field,
}: {
  readonly lock: unknown;
  readonly lockPath: string;
  readonly row: string;
  readonly field: string;
},): string {
  /**
   Every field name the walk meets, the named one last.
   */
  const names: readonly string[] = [
    ...row.split('.',),
    field,
  ];
  /**
   What the walk found, which is no text unless the last field held some.
   */
  const found = names.reduce<unknown>(
    function step(
      value: unknown,
      name: string,
    ): unknown {
      return fieldOf({
        value,
        key: name,
      },);
    },
    lock,
  );
  if (((typeof found) !== 'string') || (found.length === 0)) {
    throw new RentedMachineError(
      `${lockPath} names no ${field} for ${row}, and a rented machine installs only what this repository pins`,
    );
  }
  return found;
}

/**
 The parsed lock, refusing text that is not JSON.

 @param text - the file's own text

 @param lockPath - the file being read, which a refusal names

 @returns the lock as a parsed value

 @throws RentedMachineError when the text is not JSON

 @example
 ```ts
 lockOf({ text: '{"tools":{}}', lockPath: TOOLCHAIN_LOCK_PATH });
 ```
 */
function lockOf({
  text,
  lockPath,
}: {
  readonly text: string;
  readonly lockPath: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new RentedMachineError(
      `${lockPath} is not JSON (${caughtValueText(error,)}), so the releases a rented machine installs cannot be read`,
      { cause: error, },
    );
  }
}

/**
 The Rust toolchain and the `cargo-nextest` release this repository pins, as `chromapm.lock.json` names them.

 @param lockPath - the lock to read, which a control names to read its own fixture

 @returns the two releases a rented machine installs

 @throws RentedMachineError when the lock cannot be read, is not JSON, or names no release for either row

 @example
 ```ts
 const pins = await rentedMachinePins();
 ```
 */
export async function rentedMachinePins({
  lockPath = TOOLCHAIN_LOCK_PATH,
}: {
  readonly lockPath?: string;
} = {},): Promise<RentedMachinePins> {
  /**
   The lock's own text and the value it parses to.
   */
  const lock = lockOf({
    text: await readFile(
      lockPath,
      'utf8',
    ),
    lockPath,
  },);
  return {
    rust: releaseOf({
      lock,
      lockPath,
      row: 'tools.rust',
    },),
    nextest: releaseOf({
      lock,
      lockPath,
      row: `tools.${NEXTEST_ROW}`,
    },),
    pnpm: {
      release: releaseOf({
        lock,
        lockPath,
        row: `tools.${PNPM_ROW}`,
      },),
      tarballUrl: textOf({
        lock,
        lockPath,
        row: `tools.${PNPM_ROW}.artifacts.${PNPM_PLATFORM}`,
        field: 'url',
      },),
      tarballSha256: textOf({
        lock,
        lockPath,
        row: `tools.${PNPM_ROW}.artifacts.${PNPM_PLATFORM}`,
        field: 'sha256',
      },),
    },
    node: {
      release: releaseOf({
        lock,
        lockPath,
        row: `tools.${NODE_ROW}`,
      },),
      tarballUrl: textOf({
        lock,
        lockPath,
        row: `tools.${NODE_ROW}.artifacts.${PNPM_PLATFORM}`,
        field: 'url',
      },),
      tarballSha256: textOf({
        lock,
        lockPath,
        row: `tools.${NODE_ROW}.artifacts.${PNPM_PLATFORM}`,
        field: 'sha256',
      },),
    },
    mise: {
      release: releaseOf({
        lock,
        lockPath,
        row: `tools.${MISE_ROW}`,
      },),
      tarballUrl: textOf({
        lock,
        lockPath,
        row: `tools.${MISE_ROW}.artifacts.${PNPM_PLATFORM}`,
        field: 'url',
      },),
      tarballSha256: textOf({
        lock,
        lockPath,
        row: `tools.${MISE_ROW}.artifacts.${PNPM_PLATFORM}`,
        field: 'sha256',
      },),
    },
    lint: {
      release: releaseOf({
        lock,
        lockPath,
        row: `tools.${LINT_ROW}`,
      },),
      tarballUrl: textOf({
        lock,
        lockPath,
        row: `tools.${LINT_ROW}.artifacts.${PNPM_PLATFORM}`,
        field: 'url',
      },),
      tarballSha256: textOf({
        lock,
        lockPath,
        row: `tools.${LINT_ROW}.artifacts.${PNPM_PLATFORM}`,
        field: 'sha256',
      },),
    },
  };
}
