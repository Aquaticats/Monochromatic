import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { parseCrateRegistry } from './crate-registry.ts';
import { CrateReleaseError } from './error.ts';
import { parseReleaseArguments } from './release-options.ts';
import { readRepositoryReleaseFiles } from './repository-release-files.ts';

/**
 Write one file of a made-up repository, creating its folders.

 @param root - absolute repository root

 @param path - repository-relative path

 @param text - file contents
 */
async function writeFileIn({
  root,
  path,
  text,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
}): Promise<void> {
  const target = join(
    root,
    ...path.split('/')
  );
  await mkdir(
    dirname(target),
    { recursive: true }
  );
  await writeFile(
    target,
    text
  );
}

/**
 Text of a crate manifest at a plain version.

 @param name - package name

 @param version - package version

 @returns the manifest text
 */
function manifestText({
  name,
  version,
}: {
  readonly name: string;
  readonly version: string;
}): string {
  return `[package]\nname = "${name}"\nversion = "${version}"\n`;
}

/**
 Text of a lockfile whose package block reaches a crate as a path dependency.

 @param name - package name the block names

 @param source - `source` line of the block, absent for a path dependency

 @returns the lockfile text
 */
function lockText({
  name,
  source,
}: {
  readonly name: string;
  readonly source?: string;
}): string {
  return `version = 4\n\n[[package]]\nname = "${name}"\nversion = "1.0.0"\n${
    source === undefined ? '' : `${source}\n`
  }`;
}

await describe({
  name: '',
  children: [
    describe({
      name: readRepositoryReleaseFiles.name,
      children: [
        it({
          name: 'finds both the pin file and the lock directory after a made-up repository gains a crate with a path dependency',
          fn: async () => {
            await using fixture = await usingTempDirectory({ prefix: 'crate-release-files-' });
            await writeFileIn({
              root: fixture.path,
              path: 'package/shared/core-rust/Cargo.toml',
              text: manifestText({
                name: 'shared',
                version: '1.0.0'
              }),
            });
            await writeFileIn({
              root: fixture.path,
              path: 'package/shared/core-rust/Cargo.lock',
              text: lockText({ name: 'shared' }),
            });
            const before = await readRepositoryReleaseFiles({ root: fixture.path });
            expect(before.filesOf({
              crateName: 'shared',
              crateDirectory: 'package/shared/core-rust',
            })).toEqual({
              pinFiles: [],
              lockDirectories: [],
            });

            await writeFileIn({
              root: fixture.path,
              path: 'package/consumer/cli/Cargo.toml',
              text: `${manifestText({
                name: 'consumer',
                version: '0.1.0'
              })}\n[dependencies]\nshared = { path = "../../shared/core-rust", version = "=1.0.0" }\n`,
            });
            await writeFileIn({
              root: fixture.path,
              path: 'package/consumer/cli/Cargo.lock',
              text: lockText({ name: 'shared' }),
            });
            const after = await readRepositoryReleaseFiles({ root: fixture.path });
            expect(after.filesOf({
              crateName: 'shared',
              crateDirectory: 'package/shared/core-rust',
            })).toEqual({
              pinFiles: ['package/consumer/cli/Cargo.toml'],
              lockDirectories: ['package/consumer/cli'],
            });
          },
        }),
        it({
          name: 'names a manifest that pins the crate at another version than the crate holds',
          fn: async () => {
            await using fixture = await usingTempDirectory({ prefix: 'crate-release-files-' });
            await writeFileIn({
              root: fixture.path,
              path: 'package/shared/core-rust/Cargo.toml',
              text: manifestText({
                name: 'shared',
                version: '1.0.0'
              }),
            });
            await writeFileIn({
              root: fixture.path,
              path: 'package/stale/cli/Cargo.toml',
              text: `${manifestText({
                name: 'stale',
                version: '0.1.0'
              })}\n[dependencies]\nshared = { path = "../../shared/core-rust", version = "=0.9.0" }\n`,
            });
            const repositoryFiles = await readRepositoryReleaseFiles({ root: fixture.path });
            let caught: unknown;
            try {
              repositoryFiles.filesOf({
                crateName: 'shared',
                crateDirectory: 'package/shared/core-rust',
              });
            }
            catch (error) {
              caught = error;
            }
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect((caught as Error).message).toContain('package/stale/cli/Cargo.toml');
            expect((caught as Error).message).toContain('=0.9.0');
            expect((caught as Error).message).toContain('=1.0.0');
          },
        }),
        it({
          name: 'leaves out the crate\'s own lockfile and a lockfile package taken from a registry',
          fn: async () => {
            await using fixture = await usingTempDirectory({ prefix: 'crate-release-files-' });
            await writeFileIn({
              root: fixture.path,
              path: 'package/shared/core-rust/Cargo.toml',
              text: manifestText({
                name: 'shared',
                version: '1.0.0'
              }),
            });
            await writeFileIn({
              root: fixture.path,
              path: 'package/shared/core-rust/Cargo.lock',
              text: lockText({ name: 'shared' }),
            });
            await writeFileIn({
              root: fixture.path,
              path: 'package/from-registry/Cargo.toml',
              text: manifestText({
                name: 'from-registry',
                version: '0.1.0'
              }),
            });
            await writeFileIn({
              root: fixture.path,
              path: 'package/from-registry/Cargo.lock',
              text: lockText({
                name: 'shared',
                source: 'source = "registry+https://github.com/rust-lang/crates.io-index"'
              }),
            });
            const repositoryFiles = await readRepositoryReleaseFiles({ root: fixture.path });
            expect(repositoryFiles.filesOf({
              crateName: 'shared',
              crateDirectory: 'package/shared/core-rust',
            })).toEqual({
              pinFiles: [],
              lockDirectories: [],
            });
          },
        }),
        it({
          name: 'lets the release command read both answers from the repository instead of the registry',
          fn: async () => {
            await using fixture = await usingTempDirectory({ prefix: 'crate-release-files-' });
            await writeFileIn({
              root: fixture.path,
              path: 'package/shared/core-rust/Cargo.toml',
              text: manifestText({
                name: 'shared',
                version: '1.0.0'
              }),
            });
            await writeFileIn({
              root: fixture.path,
              path: 'package/consumer/cli/Cargo.toml',
              text: `${manifestText({
                name: 'consumer',
                version: '0.1.0'
              })}\n[dependencies]\nshared = { path = "../../shared/core-rust", version = "=1.0.0" }\n`,
            });
            await writeFileIn({
              root: fixture.path,
              path: 'package/consumer/cli/Cargo.lock',
              text: lockText({ name: 'shared' }),
            });
            const registry = parseCrateRegistry(JSON.stringify({
              shared: {
                crateDir: 'package/shared/core-rust',
                scope: 'shared/core-rust',
              },
            }));
            const options = await parseReleaseArguments({
              argv: [
                '--crate',
                'shared',
                '--host',
                'runner',
                '1.0.0',
                '1.0.1',
                'n',
              ],
              root: fixture.path,
              registry: function knownRegistry() {
                return registry;
              },
            });
            expect(options.pinFiles).toEqual(['package/consumer/cli/Cargo.toml']);
            expect(options.lockDirectories).toEqual(['package/consumer/cli']);
          },
        }),
      ],
    }),
  ],
});
