import {
  ok,
  strictEqual,
} from 'node:assert/strict';

import { readlink, } from 'node:fs/promises';

import { join, } from 'node:path';

import { runShell, } from './fixture.prepare-the-ubuntu-guest-check-stand-ins.ts';

import {
  BASE_SCENARIO,
  folders,
  makeTrees,
  type Scenario,
  type ScenarioTrees,
} from './fixture.prepare-the-ubuntu-guest-check-trees.ts';

import {
  writeDevToolsImageFiles,
  writeDevToolsManifest,
} from './fixture.prepare-the-ubuntu-guest-dev-tools-check-trees.ts';

import {
  NEXTEST_VERSION,
  RUST_TOOLCHAIN,
  guestRustAccountEnvironmentLines,
} from './fixture.rust-tools-for-guest-builds.ts';

import { pathExists, } from './fixture.the-check-fixture-removes-its-folders.ts';

/**
 Check that one account builds with the shared image toolchain and writes only its own Cargo folder.

 @param accountHome - the account home whose Cargo folder holds the links

 @param trees - the scenario's trees

 @param scenario - the scenario's settings

 @param toolchainBin - the stand-in image toolchain bin folder

 @throws Error when the account did not use the shared toolchain or wrote into the image folder

 @example
 ```ts
 await holdsForAccount({ accountHome: '/root', trees, scenario, toolchainBin });
 ```
 */
async function holdsForAccount({
  accountHome,
  trees,
  scenario,
  toolchainBin,
}: {
  readonly accountHome: string;
  readonly trees: ScenarioTrees;
  readonly scenario: Scenario;
  readonly toolchainBin: string;
},): Promise<void> {
  /**
   Answer the phase shell gave this account.
   */
  const result = await runShell({
    trees,
    scenario,
    body: [
      ...guestRustAccountEnvironmentLines({
        accountHome,
        devToolsRoot: trees.devToolsRoot,
      },),
      `printf 'rustup_home=%s\\n' "$account_rustup_home"`,
      `CARGO_HOME=${accountHome}/.cargo RUSTUP_HOME=$account_rustup_home ${accountHome}/.cargo/bin/cargo build`,
      `CARGO_HOME=${accountHome}/.cargo RUSTUP_HOME=$account_rustup_home ${accountHome}/.cargo/bin/cargo nextest --version`,
    ],
  });
  strictEqual(
    result.status,
    0,
    result.err,
  );
  ok(
    result.out
      .includes(`rustup_home=${trees.devToolsRoot}/rustup`),
    `the shared toolchain is used for ${accountHome}`,
  );
  strictEqual(
    await readlink(join(
      accountHome,
      '.cargo',
      'bin',
      'cargo',
    )),
    join(
      toolchainBin,
      'cargo',
    ),
  );
  ok(
    await pathExists(join(
      accountHome,
      '.cargo',
      'build-touch',
    )),
    `cargo wrote only ${accountHome}'s Cargo folder`,
  );
  ok(
    !await pathExists(join(
      trees.devToolsRoot,
      'build-touch',
    )),
    'the image folder is not written',
  );
}

/**
 Checks that root and the Ubuntu account both build with the shared image toolchain.

 @example
 ```ts
 await holdsRustAccountClaims();
 ```
 */
export async function holdsRustAccountClaims(): Promise<void> {
  /**
   Scenario that fixes what this case's trees and stand-ins answer.
   */
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'rust-image-both-accounts',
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
  await holdsForAccount({
    accountHome: trees.root,
    trees,
    scenario,
    toolchainBin,
  },);
  await holdsForAccount({
    accountHome: join(
      trees.work,
      'home',
      'ubuntu',
    ),
    trees,
    scenario,
    toolchainBin,
  },);
}
