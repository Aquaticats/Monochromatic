import {
  ok,
  strictEqual,
} from 'node:assert/strict';

import {
  lstat,
  readlink,
} from 'node:fs/promises';

import { join, } from 'node:path';

import { runShell, } from './fixture.prepare-the-ubuntu-guest-check-stand-ins.ts';

import {
  BASE_SCENARIO,
  type Scenario,
  makeTrees,
  readText,
} from './fixture.prepare-the-ubuntu-guest-check-trees.ts';

import {
  writeDevToolsImageFiles,
  writeDevToolsManifest,
} from './fixture.prepare-the-ubuntu-guest-dev-tools-check-trees.ts';

import {
  NEXTEST_VERSION,
  RUST_TOOLCHAIN,
  guestRustInstallScript,
} from './fixture.rust-tools-for-guest-builds.ts';

import { pathExists, } from './fixture.the-check-fixture-removes-its-folders.ts';

/**
 Checks Rust toolchain and nextest linking against every image marker state.

 @example
 ```ts
 await holdsRustToolClaims();
 ```
 */
export async function holdsRustToolClaims(): Promise<void> {
  // Matching image Rust and nextest releases: link the shared toolchain and install nothing.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'rust-image-marker',
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    await writeDevToolsManifest({
      trees,
      releases: {
        rust: RUST_TOOLCHAIN,
        'cargo-nextest': NEXTEST_VERSION,
      },
    });
    /**
     Folder holding the stand-in image toolchain executables.
     */
    const toolchainBin = await writeDevToolsImageFiles(trees,);
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: [guestRustInstallScript({
        retries: 2,
        downloadTimeoutSeconds: 300,
        devToolsRoot: trees.devToolsRoot,
        rootDirectory: trees.root,
      },)],
    });
    strictEqual(
      result.status,
      0,
      result.err,
    );
    /**
     Calls the stand-in programs logged for this case.
     */
    const calls = await readText(trees.calls,);
    ok(
      !calls.includes('curl '),
      'no installer download runs',
    );
    ok(
      !calls.includes('tar '),
      'no archive extraction runs',
    );
    strictEqual(
      await readlink(join(
        trees.root,
        '.cargo',
        'bin',
        'cargo',
      )),
      join(
        toolchainBin,
        'cargo',
      ),
    );
    strictEqual(
      await readlink(join(
        trees.root,
        '.cargo',
        'bin',
        'cargo-nextest',
      )),
      join(
        trees.devToolsRoot,
        'cargo-nextest',
        'cargo-nextest',
      ),
    );
    strictEqual(
      await readlink(join(
        trees.root,
        '.cargo',
        'bin',
        'rustup',
      )),
      join(
        trees.devToolsRoot,
        'rustup-cargo',
        'bin',
        'rustup',
      ),
    );
    ok(
      !await pathExists(join(
        trees.root,
        '.rustup',
      )),
      'no account Rust home is needed for the shared toolchain',
    );
    ok(
      result.out
        .includes(`used from image: rust cargo-nextest`),
      'the log names the image toolchain and nextest',
    );
    ok(
      result.out
        .includes('installed: none'),
      'the log names nothing installed',
    );
  }

  // A marker naming another Rust release must install the wanted toolchain.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'rust-image-marker-other-release',
      acceptAnyChecksum: true,
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    await writeDevToolsManifest({
      trees,
      releases: {
        rust: '9.9.9',
        'cargo-nextest': '0.0.0',
      },
    });
    await writeDevToolsImageFiles(trees,);
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: [guestRustInstallScript({
        retries: 2,
        downloadTimeoutSeconds: 300,
        devToolsRoot: trees.devToolsRoot,
        rootDirectory: trees.root,
      },)],
    });
    strictEqual(
      result.status,
      0,
      result.err,
    );
    /**
     Calls the stand-in programs logged for this case.
     */
    const calls = await readText(trees.calls,);
    ok(
      calls.includes('/root/rustup-init'),
      'another Rust release installs rustup',
    );
    ok(
      calls.includes('cargo-nextest-0.9.152'),
      'another nextest release downloads its archive',
    );
    ok(
      !(await lstat(join(
        trees.root,
        '.cargo',
        'bin',
        'cargo',
      )))
        .isSymbolicLink(),
      'the installed cargo is the job\'s own file',
    );
    ok(
      result.out
        .includes('installed: rust cargo-nextest'),
      'the log names what it installed',
    );
  }

  // Without a marker the Rust tools install as before.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'rust-no-marker',
      acceptAnyChecksum: true,
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: [guestRustInstallScript({
        retries: 2,
        downloadTimeoutSeconds: 300,
        devToolsRoot: trees.devToolsRoot,
        rootDirectory: trees.root,
      },)],
    });
    strictEqual(
      result.status,
      0,
      result.err,
    );
    ok(
      (await readText(trees.calls,))
        .includes('/root/rustup-init'),
      'without a marker rustup installs',
    );
    ok(
      result.out
        .includes('installed: rust cargo-nextest'),
      'without a marker both tools are recorded installed',
    );
  }
}
