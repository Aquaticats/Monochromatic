import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { curlDownloadRetryFlags, } from '@monochromatic-dev/download-retry-core/ts';

import {
  cratesIoApiBase,
  releaseWorkflow,
  releaseWorkflowInputs,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  buildAwaitCommandLine,
  buildCratesIoArguments,
  buildGraphqlInputArguments,
  buildReleaseAssetsArguments,
  buildReleaseDispatchArguments,
  buildJobAnnotationsArguments,
  cratesIoUrl,
} from './service-arguments.ts';
import { buildManifestContentsArguments } from './contents-arguments.ts';

/**
 Run a builder that must throw and return what it threw.

 @param action - builder call under test
 @returns the thrown value
 */
function thrownBy(action: () => unknown): unknown {
  try {
    action();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 A manifest path and a commit hash that the contents builder accepts.
 */
const manifestPath = 'package/forbidden-strings/cli/Cargo.toml';
const sha = 'b0d0b14a01'.padEnd(40, '0');

await describe({
  name: '',
  children: [
    describe({
      name: buildManifestContentsArguments.name,
      children: [
        it({
          name: 'reads the file at the commit as raw text, leaving the repository to gh when none is named',
          fn: async () => {
            const args = buildManifestContentsArguments({ manifestPath, sha });
            expect(args[0]).toBe('api');
            expect(args[1]).toBe(`repos/{owner}/{repo}/contents/${manifestPath}?ref=${sha}`);
            expect(args[2]).toBe('--header=Accept: application/vnd.github.raw+json');
            expect(args).toHaveLength(3);
          },
        }),
        it({
          name: 'writes a named repository into the endpoint, because gh api has no repository option',
          fn: async () => {
            const args = buildManifestContentsArguments({ manifestPath, sha, repo: 'o/n' });
            expect(args[1]).toBe(`repos/o/n/contents/${manifestPath}?ref=${sha}`);
            expect(args.some(function namesRepoOption(arg) {
              return arg.startsWith('--repo');
            })).toBe(false);
          },
        }),
        it({
          name: 'lower-cases the commit as the API writes it',
          fn: async () => {
            expect(buildManifestContentsArguments({ manifestPath, sha: sha.toUpperCase() })[1]).toContain(`?ref=${sha}`);
          },
        }),
        it({
          name: 'percent-encodes a path segment so it cannot add a query parameter or a fragment',
          fn: async () => {
            const args = buildManifestContentsArguments({ manifestPath: 'package/a?b#c d/Cargo.toml', sha });
            expect(args[1]).toBe(`repos/{owner}/{repo}/contents/package/a%3Fb%23c%20d/Cargo.toml?ref=${sha}`);
          },
        }),
        ...[
          `${sha}&per_page=1`,
          `${sha}\n`,
          `${sha}?x=1`,
          '../x',
          'main',
          '',
          'abc',
          `${sha}0`,
        ].map(function rejectSha(badSha) {
          return it({
            name: `rejects the commit ${JSON.stringify(badSha)}`,
            fn: async () => {
              expect(thrownBy(() => buildManifestContentsArguments({ manifestPath, sha: badSha }))).toBeInstanceOf(CrateReleaseError);
            },
          });
        }),
        ...[
          '',
          '../Cargo.toml',
          '/Cargo.toml',
          'package/a/../Cargo.toml',
          'package/a/README.md',
          String.raw`package/a\Cargo.toml`,
        ].map(function rejectPath(badPath) {
          return it({
            name: `rejects the manifest path ${JSON.stringify(badPath)}`,
            fn: async () => {
              expect(thrownBy(() => buildManifestContentsArguments({ manifestPath: badPath, sha }))).toBeInstanceOf(CrateReleaseError);
            },
          });
        }),
        ...['o', 'o/n/x', '-o/n', 'o/n?x=1', '../n', 'o /n'].map(function rejectRepo(repo) {
          return it({
            name: `rejects the repository ${JSON.stringify(repo)}`,
            fn: async () => {
              expect(thrownBy(() => buildManifestContentsArguments({ manifestPath, sha, repo }))).toBeInstanceOf(CrateReleaseError);
            },
          });
        }),
      ],
    }),
    describe({
      name: buildAwaitCommandLine.name,
      children: [
        it({
          name: 'builds the wait command with the crate, run and version, and the repository when one is named',
          fn: async () => {
            expect(buildAwaitCommandLine({ crate: 'c', version: '1.0.0', runId: '42' })).toBe(
              'crate-release-await --crate c 42 1.0.0',
            );
            expect(buildAwaitCommandLine({ crate: 'c', version: '1.0.0', runId: '<run>', repo: 'o/r' })).toBe(
              'crate-release-await --crate c --repo o/r <run> 1.0.0',
            );
          },
        }),
      ],
    }),
    describe({
      name: buildReleaseDispatchArguments.name,
      children: [
        it({
          name: 'starts the release workflow with its inputs, the commit to release among them, each as one raw-field argument',
          fn: async () => {
            expect(buildReleaseDispatchArguments({
              crate: 'forbidden-strings',
              from: '0.6.0',
              to: '0.6.1',
              note: 'Skip the generated rule sources.',
              dryRun: false,
              commit: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
            })).toEqual([
              'workflow',
              'run',
              'crate-release.yml',
              '--raw-field=crate=forbidden-strings',
              '--raw-field=from=0.6.0',
              '--raw-field=to=0.6.1',
              '--raw-field=commit=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
              '--raw-field=note=Skip the generated rule sources.',
            ]);
          },
        }),
        it({
          name: 'adds the dry-run input only for a dry run, and names the branch to start on only when one is given',
          fn: async () => {
            const input = { crate: 'c', from: '0.1.0', to: '0.1.1', note: 'n', commit: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' };
            expect(buildReleaseDispatchArguments({ ...input, dryRun: true })).toContain(`--raw-field=${releaseWorkflowInputs.dryRun}=true`);
            expect(buildReleaseDispatchArguments({ ...input, dryRun: false }).join(' ')).not.toContain('dry-run');
            expect(buildReleaseDispatchArguments({ ...input, dryRun: false }).join(' ')).not.toContain('--ref');
            expect(buildReleaseDispatchArguments({ ...input, dryRun: true, ref: 'feat/a' })).toContain('--ref=feat/a');
          },
        }),
        it({
          name: 'passes the build-and-test-only input only when asked, on a dry run',
          fn: async () => {
            const input = {
              crate: 'c',
              from: '0.1.0',
              to: '0.1.1',
              note: 'n',
              dryRun: true,
              commit: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
            };
            expect(buildReleaseDispatchArguments({ ...input, buildAndTestOnly: true })).toContain(`--raw-field=${releaseWorkflowInputs.buildAndTestOnly}=true`);
            expect(buildReleaseDispatchArguments(input).join(' ')).not.toContain('build-and-test-only');
          },
        }),
        it({
          name: 'adds the repository when one is named',
          fn: async () => {
            const args = buildReleaseDispatchArguments({ crate: 'c', from: '0.1.0', to: '0.1.1', note: 'n', dryRun: false, commit: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', repo: 'o/r' });
            expect(args.at(-1)).toBe('--repo=o/r');
          },
        }),
        it({
          name: 'keeps a note that starts with a hyphen or holds shell syntax inside its own argument',
          fn: async () => {
            for (const note of ['-x', '--looks-like-an-option', "it's \"q\"; $(id) && `id`", 'a=b=c']) {
              const args = buildReleaseDispatchArguments({ crate: 'c', from: '0.1.0', to: '0.1.1', note, dryRun: false, commit: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' });
              expect(args).toContain(`--raw-field=note=${note}`);
              expect(args).not.toContain(note);
              expect(args).toHaveLength(8);
            }
          },
        }),
      ],
    }),
    describe({
      name: buildJobAnnotationsArguments.name,
      children: ['', 'abc', '1/2', '-1'].map(function badJob(jobId) {
        return it({
          name: `rejects the job id ${JSON.stringify(jobId)}`,
          fn: async () => {
            expect(thrownBy(() => buildJobAnnotationsArguments({ jobId }))).toBeInstanceOf(CrateReleaseError);
          },
        });
      }),
    }),
    describe({
      name: buildGraphqlInputArguments.name,
      children: [
        it({
          name: 'sends the request body kept in the file, with the path inside its option',
          fn: async () => {
            expect(buildGraphqlInputArguments('/runner/temp/request.json')).toEqual([
              'api',
              'graphql',
              '--input=/runner/temp/request.json',
            ]);
          },
        }),
        ...['', 'relative.json', '-x', '/a\0b'].map(function badPath(path) {
          return it({
            name: `rejects the request file ${JSON.stringify(path)}`,
            fn: async () => {
              expect(thrownBy(() => buildGraphqlInputArguments(path))).toBeInstanceOf(CrateReleaseError);
            },
          });
        }),
      ],
    }),
    describe({
      name: buildReleaseAssetsArguments.name,
      children: [
        it({
          name: 'reads the release by tag through the REST route, leaving the repository to gh when none is named',
          fn: async () => {
            expect(buildReleaseAssetsArguments({ tag: 'monochromatic-git-policy-cli-v0.4.10' })).toEqual([
              'api',
              'repos/{owner}/{repo}/releases/tags/monochromatic-git-policy-cli-v0.4.10',
            ]);
          },
        }),
        it({
          name: 'writes a named repository into the endpoint, because gh api has no repository option',
          fn: async () => {
            const args = buildReleaseAssetsArguments({ tag: 't', repo: 'o/n' });
            expect(args[1]).toBe('repos/o/n/releases/tags/t');
            expect(args.some(function namesRepoOption(arg) {
              return arg.startsWith('--repo');
            })).toBe(false);
          },
        }),
        it({
          name: 'encodes a tag with shell syntax inside the endpoint so it cannot change the request',
          fn: async () => {
            const args = buildReleaseAssetsArguments({ tag: `a b;'$(x)` });
            expect(args).toHaveLength(2);
            expect(args[1]).toBe(`repos/{owner}/{repo}/releases/tags/a%20b%3B'%24(x)`);
          },
        }),
        it({
          name: 'refuses a repository that could leave the endpoint',
          fn: async () => {
            expect(thrownBy(() => buildReleaseAssetsArguments({ tag: 't', repo: '../x' }))).toBeInstanceOf(CrateReleaseError);
          },
        }),
        ...['', '-x', '--json', 'a\0b'].map(function rejectCase(tag) {
          return it({
            name: `rejects the tag ${JSON.stringify(tag)}`,
            fn: async () => {
              expect(thrownBy(() => buildReleaseAssetsArguments({ tag }))).toBeInstanceOf(CrateReleaseError);
            },
          });
        }),
      ],
    }),
    describe({
      name: cratesIoUrl.name,
      children: [
        it({
          name: 'addresses one version of one crate',
          fn: async () => {
            expect(cratesIoUrl({ crateName: 'monochromatic-git-policy-cli', version: '0.4.10' }))
              .toBe(`${cratesIoApiBase}/monochromatic-git-policy-cli/0.4.10`);
          },
        }),
        it({
          name: 'encodes the plus sign of a build version',
          fn: async () => {
            expect(cratesIoUrl({ crateName: 'c', version: '1.0.0+build.5' })).toBe(`${cratesIoApiBase}/c/1.0.0%2Bbuild.5`);
          },
        }),
        ...['../x', 'a?b', 'a#b', 'a b', 'a/b', '', '1.0'].map(function rejectVersion(version) {
          return it({
            name: `rejects the version ${JSON.stringify(version)}`,
            fn: async () => {
              expect(thrownBy(() => cratesIoUrl({ crateName: 'c', version }))).toBeInstanceOf(CrateReleaseError);
            },
          });
        }),
        ...['../x', 'a?b', 'a#b', 'a b', 'a/b', ''].map(function rejectName(crateName) {
          return it({
            name: `rejects the crate name ${JSON.stringify(crateName)}`,
            fn: async () => {
              expect(thrownBy(() => cratesIoUrl({ crateName, version: '1.0.0' }))).toBeInstanceOf(CrateReleaseError);
            },
          });
        }),
      ],
    }),
    describe({
      name: buildCratesIoArguments.name,
      children: [
        it({
          name: 'sends a quiet bounded request that names the caller, as crates.io requires',
          fn: async () => {
            expect(buildCratesIoArguments({
              crateName: 'c',
              version: '1.0.0',
              userAgent: 'crate-release-check',
              maxTimeSeconds: 30,
            })).toEqual([
              '--silent',
              '--show-error',
              '--max-time',
              '30',
              '--user-agent',
              'crate-release-check',
              ...curlDownloadRetryFlags(),
              `${cratesIoApiBase}/c/1.0.0`,
            ]);
          },
        }),
        it({
          name: 'passes a user agent with shell syntax as one argument',
          fn: async () => {
            const args = buildCratesIoArguments({
              crateName: 'c',
              version: '1.0.0',
              userAgent: `a b;'$(x)`,
              maxTimeSeconds: 1,
            });
            expect(args[5]).toBe(`a b;'$(x)`);
          },
        }),
      ],
    }),
  ],
});
