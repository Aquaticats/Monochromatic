import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { parseAwaitArguments } from './await-options.ts';
import {
  defaultAssetTemplates,
  defaultAttempts,
  defaultCurlMaxTimeSeconds,
  defaultFollowAttempts,
  defaultPollIntervalSeconds,
  defaultRunListLimit,
  defaultTagTemplate,
  defaultUserAgent,
  defaultWorkflow,
  manifestFileName,
  sourcePackageAssetTemplate,
} from './constants.ts';
import { parseCrateRegistry } from './crate-registry.ts';
import { CrateReleaseError } from './error.ts';
import { olderVersionsRuleOf } from './older-versions-on-crates-io.ts';
import { readRepositoryReleaseFiles } from './repository-release-files.ts';

/**
 Registry the tests read.
 */
const registry = parseCrateRegistry(JSON.stringify({
  'forbidden-strings': {
    crateDir: 'package/forbidden-strings/cli',
    scope: 'forbidden-strings/cli',
    checkBins: ['forbidden-strings'],
    githubRelease: { builds: { 'x86_64-unknown-linux-gnu': 'ubuntu-24.04' } },
  },
}));

/**
 Parse with a fixed root and the test registry.

 @param argv - arguments after the script path
 @returns the parsed options
 */
async function parse(argv: readonly string[]) {
  return await parseAwaitArguments({ argv, root: '/repo', registry: () => registry });
}

/**
 Run an action that must throw and return what it threw.

 @param action - call under test
 @returns the thrown value
 */
async function thrownBy(action: () => Promise<unknown>): Promise<unknown> {
  try {
    await action();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Expect a parse to be refused with a message that holds the given text.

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
  const caught = await thrownBy(async function runParse() {
    return await parse(argv);
  });
  expect(caught).toBeInstanceOf(CrateReleaseError);
  expect((caught as Error).message).toContain(mention);
}

await describe({
  name: '',
  children: [
    describe({
      name: parseAwaitArguments.name,
      children: [
        it({
          name: 'reads the crate, the run and the version with the publish check defaults',
          fn: async () => {
            expect(await parse(['--crate', 'forbidden-strings', '123456789', '0.6.1'])).toEqual({
              root: '/repo',
              crateName: 'forbidden-strings',
              manifestPath: `${registry.get('forbidden-strings')?.crateDirectory}/${manifestFileName}`,
              releaseRunId: '123456789',
              version: '0.6.1',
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
              waitForChecks: false,
              olderVersions: olderVersionsRuleOf({
                registry,
                crateName: 'forbidden-strings',
                repositoryFiles: await readRepositoryReleaseFiles({ root: '/repo' }),
              }),
            });
          },
        }),
        it({
          name: 'waits for the long checks too only when --wait-for-checks is given',
          fn: async () => {
            expect((await parse(['--crate', 'forbidden-strings', '123456789', '0.6.1'])).waitForChecks).toBe(false);
            expect((await parse(['--crate', 'forbidden-strings', '--wait-for-checks', '123456789', '0.6.1'])).waitForChecks).toBe(true);
          },
        }),
        it({
          name: 'reads --build-and-test-only as a rehearsal wait that expects no checks, and refuses it without --dry-run',
          fn: async () => {
            const parsed = await parse([
              '--crate',
              'forbidden-strings',
              '--dry-run',
              '--build-and-test-only',
              '123456789',
              '0.6.1',
            ]);
            expect(parsed.rehearsal).toBe(true);
            expect(parsed.buildAndTestOnly).toBe(true);
            await expectRefusal({
              argv: [
                '--crate',
                'forbidden-strings',
                '--build-and-test-only',
                '123456789',
                '0.6.1',
              ],
              mention: 'published version keeps all its checks',
            });
          },
        }),
        it({
          name: 'reads --no-wait-for-checks and --dry-run for a rehearsal wait',
          fn: async () => {
            const parsed = await parse([
              '--crate',
              'forbidden-strings',
              '--no-wait-for-checks',
              '--dry-run',
              '123456789',
              '0.6.1',
            ]);
            expect(parsed.noWaitForChecks).toBe(true);
            expect(parsed.rehearsal).toBe(true);
          },
        }),
        it({
          name: 'expects the source package alone of a library whose entry names it, unless the command line names assets',
          fn: async () => {
            const libraryRegistry = parseCrateRegistry(JSON.stringify({
              library: { crateDir: 'package/library', scope: 'library', githubRelease: { sourcePackage: true } },
            }));
            const argv = ['--crate', 'library', '123', '0.1.0-alpha.1'];
            const byDefault = await parseAwaitArguments({ argv, root: '/repo', registry: () => libraryRegistry });
            expect(byDefault.shipsReleaseArchives).toBe(true);
            expect(byDefault.assetTemplates).toEqual([sourcePackageAssetTemplate]);
            const named = await parseAwaitArguments({ argv: ['--asset-template', '{version}.txt', ...argv], root: '/repo', registry: () => libraryRegistry });
            expect(named.assetTemplates).toEqual(['{version}.txt']);
          },
        }),
        it({
          name: 'leaves the release assets out for a registry entry that names no GitHub release',
          fn: async () => {
            const libraryRegistry = parseCrateRegistry(JSON.stringify({
              'monochromatic-file-enforcer': {
                crateDir: 'package/file-enforcer/core-rust',
                scope: 'file-enforcer/core-rust',
              },
            }));
            const options = await parseAwaitArguments({
              argv: ['--crate', 'monochromatic-file-enforcer', '123', '0.1.3-alpha.1'],
              root: '/repo',
              registry: () => libraryRegistry,
            });
            expect(options.shipsReleaseArchives).toBe(false);
          },
        }),
        it({
          name: 'reads the run out of the address that the dispatch command printed',
          fn: async () => {
            const options = await parse(['--crate', 'forbidden-strings', 'https://github.com/o/r/actions/runs/987', '0.6.1']);
            expect(options.releaseRunId).toBe('987');
          },
        }),
        it({
          name: 'names the manifest of the crate that the registry lists, which holds the version a publish run must carry',
          fn: async () => {
            const options = await parse(['--crate', 'forbidden-strings', '987', '0.6.1']);
            expect(options.manifestPath).toBe(`${registry.get('forbidden-strings')?.crateDirectory}/${manifestFileName}`);
          },
        }),
        it({
          name: 'reads every publish check option, as the wait command does',
          fn: async () => {
            const options = await parse([
              '--crate',
              'forbidden-strings',
              '--workflow',
              'other.yml',
              '--repo',
              'o/r',
              '--attempts',
              '3',
              '--poll-interval',
              '1',
              '--run-limit',
              '5',
              '--tag-template',
              't-{version}',
              '--asset-template',
              'a-{version}.tgz',
              '--user-agent',
              'ua',
              '--max-time',
              '9',
              '--root',
              '/other',
              '123',
              '0.6.1',
            ]);
            expect(options.workflow).toBe('other.yml');
            expect(options.repo).toBe('o/r');
            expect(options.attempts).toBe(3);
            expect(options.pollIntervalSeconds).toBe(1);
            expect(options.runLimit).toBe(5);
            expect(options.tagTemplate).toBe('t-{version}');
            expect(options.assetTemplates).toEqual(['a-{version}.tgz']);
            expect(options.userAgent).toBe('ua');
            expect(options.maxTimeSeconds).toBe(9);
            expect(options.root).toBe('/other');
          },
        }),
        it({
          name: 'refuses a missing crate and a crate the registry does not list',
          fn: async () => {
            await expectRefusal({ argv: ['123', '0.6.1'], mention: '--crate' });
            await expectRefusal({ argv: ['--crate', 'nope', '123', '0.6.1'], mention: 'forbidden-strings' });
          },
        }),
        it({
          name: 'refuses a run that is neither digits nor a run address, naming the argument',
          fn: async () => {
            await expectRefusal({ argv: ['--crate', 'forbidden-strings', 'abc', '0.6.1'], mention: '<run>' });
            await expectRefusal({ argv: ['--crate', 'forbidden-strings', 'https://github.com/o/r/pull/9', '0.6.1'], mention: '<run>' });
          },
        }),
        it({
          name: 'refuses a version that would change the meaning of a URL',
          fn: async () => {
            await expectRefusal({ argv: ['--crate', 'forbidden-strings', '123', '0.6.1/../x'], mention: '<version>' });
          },
        }),
        it({
          name: 'refuses the wrong number of positional arguments and says what they are',
          fn: async () => {
            await expectRefusal({ argv: ['--crate', 'forbidden-strings', '123'], mention: '<run> <version>' });
            await expectRefusal({ argv: ['--crate', 'forbidden-strings', '123', '0.6.1', 'x'], mention: '<run> <version>' });
          },
        }),
        it({
          name: 'refuses the options of the wait command that name a crate by its crates.io name',
          fn: async () => {
            await expectRefusal({ argv: ['--crate', 'forbidden-strings', '--crate-name', 'x', '123', '0.6.1'], mention: '--crate-name' });
          },
        }),
      ],
    }),
  ],
});
