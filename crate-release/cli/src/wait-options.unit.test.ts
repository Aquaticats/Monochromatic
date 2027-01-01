import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  defaultAssetTemplates,
  defaultAttempts,
  defaultCurlMaxTimeSeconds,
  defaultFollowAttempts,
  defaultPollIntervalSeconds,
  secondsPerMinute,
  defaultRunListLimit,
  defaultTagTemplate,
  defaultUserAgent,
  defaultWorkflow,
  sourcePackageAssetTemplate,
} from './constants.ts';
import { parseCrateRegistry } from './crate-registry.ts';
import { CrateReleaseError } from './error.ts';
import { olderVersionsRuleOf } from './older-versions-on-crates-io.ts';
import { parseWaitArguments } from './wait-options.ts';

/**
 Required option of the usual crate.
 */
const requiredOptions: readonly string[] = ['--crate-name', 'monochromatic-git-policy-cli'];

/**
 Short commit hash used by the cases.
 */
const sha = 'abcdef0';

/**
 Parse with a fixed repository root.

 @param argv - arguments after the script path
 @returns the parsed options
 */
async function parse(argv: readonly string[]) {
  return await parseWaitArguments({ argv, root: '/repo' });
}

/**
 Run a parse that must throw and return what it threw.

 @param argv - arguments after the script path
 @returns the thrown value
 */
async function thrownBy(argv: readonly string[]): Promise<unknown> {
  try {
    await parse(argv);
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Expect a parse to refuse its input with a message that holds the given text.

 @param argv - arguments after the script path
 @param mention - text the message must hold
 */
async function expectRefusal({
  argv,
  mention,
}: {
  readonly argv: readonly string[];
  readonly mention: string;
}): Promise<void> {
  const caught = await thrownBy(argv);
  expect(caught).toBeInstanceOf(CrateReleaseError);
  expect((caught as Error).message).toContain(mention);
}

/**
 How long the wait looks for a run and follows one, as it did with shorter looks.
 */
const minutesToFindARun = 15;
const minutesToFollowARun = 40;

await describe({
  name: '',
  children: [
    describe({
      name: parseWaitArguments.name,
      children: [
        it({
          name: 'reads the crate name and the two positional arguments with the defaults',
          fn: async () => {
            expect(await parse([...requiredOptions, sha, '0.4.10'])).toEqual({
              root: '/repo',
              crateName: 'monochromatic-git-policy-cli',
              sha,
              version: '0.4.10',
              workflow: defaultWorkflow,
              attempts: defaultAttempts,
              pollIntervalSeconds: defaultPollIntervalSeconds,
              followAttempts: defaultFollowAttempts,
              runLimit: defaultRunListLimit,
              tagTemplate: defaultTagTemplate,
              assetTemplates: defaultAssetTemplates,
              userAgent: defaultUserAgent,
              maxTimeSeconds: defaultCurlMaxTimeSeconds,
              shipsReleaseArchives: true,
              olderVersions: olderVersionsRuleOf({ crateName: 'monochromatic-git-policy-cli' }),
            });
          },
        }),
        it({
          name: 'looks once a minute unless told otherwise, and follows a run no longer than before',
          fn: async () => {
            const options = await parse([...requiredOptions, sha, '0.4.10']);
            expect(options.pollIntervalSeconds).toBe(secondsPerMinute);
            expect(options.attempts * options.pollIntervalSeconds).toBe(minutesToFindARun * secondsPerMinute);
            expect(options.followAttempts * options.pollIntervalSeconds).toBe(minutesToFollowARun * secondsPerMinute);
          },
        }),
        it({
          name: 'leaves the release assets out for a registry entry that names no GitHub release, and keeps them for one it does not list',
          fn: async () => {
            const registry = parseCrateRegistry(JSON.stringify({
              'monochromatic-file-enforcer': {
                crateDir: 'package/file-enforcer/core-rust',
                scope: 'file-enforcer/core-rust',
              },
              'forbidden-strings': {
                crateDir: 'package/forbidden-strings/cli',
                scope: 'forbidden-strings/cli',
                checkBins: ['forbidden-strings'],
                githubRelease: { sourcePackage: true, builds: { 'x86_64-unknown-linux-gnu': 'ubuntu-24.04' } },
              },
            }));
            expect((await parseWaitArguments({
              argv: ['--crate-name', 'monochromatic-file-enforcer', sha, '0.1.3-alpha.1'],
              root: '/repo',
              registry: () => registry,
            })).shipsReleaseArchives).toBe(false);
            expect((await parseWaitArguments({
              argv: ['--crate-name', 'forbidden-strings', sha, '0.6.1'],
              root: '/repo',
              registry: () => registry,
            })).shipsReleaseArchives).toBe(true);
            expect((await parseWaitArguments({
              argv: ['--crate-name', 'forbidden-strings', sha, '0.6.1'],
              root: '/repo',
              registry: () => registry,
            })).assetTemplates).toEqual([...defaultAssetTemplates, sourcePackageAssetTemplate]);
            expect((await parseWaitArguments({
              argv: ['--crate-name', 'unlisted-crate', sha, '1.0.0'],
              root: '/repo',
              registry: () => registry,
            })).shipsReleaseArchives).toBe(true);
          },
        }),
        it({
          name: 'expects the x86_64 and aarch64 linux tarballs by default',
          fn: async () => {
            expect(defaultAssetTemplates).toEqual([
              '{crate}-{version}-x86_64-unknown-linux-gnu.tar.gz',
              '{crate}-{version}-aarch64-unknown-linux-gnu.tar.gz',
            ]);
          },
        }),
        it({
          name: 'reads every optional option and keeps repeated asset templates in order',
          fn: async () => {
            expect(await parse([
              ...requiredOptions,
              '--root',
              '/other',
              '--workflow',
              'publish.yml',
              '--repo',
              'owner/name',
              '--attempts',
              '3',
              '--poll-interval',
              '5',
              '--run-limit',
              '20',
              '--tag-template',
              'v{version}',
              '--asset-template',
              '{crate}-{version}.tar.gz',
              '--asset-template',
              '{crate}-{version}-sha256sums.txt',
              '--user-agent',
              'my-check',
              '--max-time',
              '9',
              sha,
              '1.0.0-rc.1',
            ])).toEqual({
              root: '/other',
              crateName: 'monochromatic-git-policy-cli',
              sha,
              version: '1.0.0-rc.1',
              workflow: 'publish.yml',
              repo: 'owner/name',
              attempts: 3,
              pollIntervalSeconds: 5,
              followAttempts: defaultFollowAttempts,
              runLimit: 20,
              tagTemplate: 'v{version}',
              assetTemplates: ['{crate}-{version}.tar.gz', '{crate}-{version}-sha256sums.txt'],
              userAgent: 'my-check',
              maxTimeSeconds: 9,
              shipsReleaseArchives: true,
              olderVersions: olderVersionsRuleOf({ crateName: 'monochromatic-git-policy-cli' }),
            });
          },
        }),
        it({
          name: 'lowercases an upper-case hash',
          fn: async () => {
            expect((await parse([...requiredOptions, 'ABCDEF0', '1.0.0'])).sha).toBe('abcdef0');
          },
        }),
        it({
          name: 'refuses a missing crate name',
          fn: async () => {
            await expectRefusal({ argv: [sha, '1.0.0'], mention: '--crate-name' });
          },
        }),
        it({
          name: 'refuses the wrong number of positional arguments and says what they are',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, sha], mention: '<sha> <version>' });
            await expectRefusal({ argv: [...requiredOptions, sha, '1.0.0', 'extra'], mention: '<sha> <version>' });
          },
        }),
        it({
          name: 'refuses a hash that would change the meaning of a query',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, '")) | .databaseId, ("', '1.0.0'], mention: '<sha>' });
          },
        }),
        it({
          name: 'refuses a hash that is too short to identify a commit',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, 'abc', '1.0.0'], mention: '<sha>' });
          },
        }),
        it({
          name: 'refuses a version that would change the meaning of a URL',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, sha, '1.0.0/../../x'], mention: '<version>' });
          },
        }),
        it({
          name: 'refuses a workflow name that gh would read as an option',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, '--workflow=-x', sha, '1.0.0'], mention: '--workflow' });
          },
        }),
        it({
          name: 'refuses a repository that is not owner/name',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, '--repo', 'owner', sha, '1.0.0'], mention: '--repo' });
            await expectRefusal({ argv: [...requiredOptions, '--repo', 'a/b/c', sha, '1.0.0'], mention: '--repo' });
            await expectRefusal({ argv: [...requiredOptions, '--repo', 'a b/c', sha, '1.0.0'], mention: '--repo' });
          },
        }),
        it({
          name: 'refuses attempts, interval, limit and time that are not positive whole numbers',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, '--attempts', '0', sha, '1.0.0'], mention: '--attempts' });
            await expectRefusal({ argv: [...requiredOptions, '--poll-interval', '1.5', sha, '1.0.0'], mention: '--poll-interval' });
            await expectRefusal({ argv: [...requiredOptions, '--run-limit', '-1', sha, '1.0.0'], mention: '--run-limit' });
            await expectRefusal({ argv: [...requiredOptions, '--max-time', 'x', sha, '1.0.0'], mention: '--max-time' });
          },
        }),
        it({
          name: 'refuses a tag template without the version placeholder',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, '--tag-template', 'release', sha, '1.0.0'], mention: '--tag-template' });
          },
        }),
        it({
          name: 'refuses an asset template without the version placeholder',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, '--asset-template', 'a.tar.gz', sha, '1.0.0'], mention: '--asset-template' });
          },
        }),
        it({
          name: 'refuses a user agent with a line break',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, '--user-agent', 'a\nb', sha, '1.0.0'], mention: '--user-agent' });
          },
        }),
        it({
          name: 'refuses an unknown option and names it',
          fn: async () => {
            await expectRefusal({ argv: [...requiredOptions, '--bogus', sha, '1.0.0'], mention: '--bogus' });
          },
        }),
      ],
    }),
  ],
});
