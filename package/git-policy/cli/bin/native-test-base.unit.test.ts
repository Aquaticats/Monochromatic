import { createHash, } from 'node:crypto';
import { readdir, readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  baseImageInstructions,
  baseImageNameProblem,
  containerfileBaseProblem,
  holdsABareImageId,
  NO_PROBLEM,
} from './native-fuzz-base-image.ts';
import { testBaseTag, browserslistDataLockPath, } from './native-test-base.ts';

/**
 Lock keys that hold something other than a pinned npm package: the format version and the Firefox ESR value, which
 `DataLock::from_json` in `package/browserslist/core-rust/src/lock.rs` reads beside the packages.
 */
const lockKeysThatHoldNoPackage: ReadonlySet<string> = new Set([
  'lockVersion',
  'firefoxEsr',
],);

/**
 Digits of a hash kept in an image tag, which these tests compute independently of the module they check.
 */
const tagHashDigits = 12;

/**
 Names of the npm packages a lock lists, derived from the lock so an added or renamed package is checked without an edit
 here.

 @param lock - parsed text of the repository's browserslist data lock

 @returns every key that is not one of the lock's own non-package keys
 */
function pinnedPackageNames(lock: Readonly<Record<string, unknown>>,): readonly string[] {
  return Object.keys(lock,)
    .filter(function holdsPackage(name) {
      return !lockKeysThatHoldNoPackage.has(name,);
    },);
}

/**
 Image ID of a CachyOS image, as `podman image inspect` prints it.
 */
const imageId = '4872c09919c69a45df3b604ebb2792bb6c5e67ba9004e948bbf40626b1235d78';

/**
 Repository the tags of these tests belong to.
 */
const repository = 'localhost/example';

/**
 Containerfiles of the two derived bases, relative to the package root.
 */
const derivedContainerfiles = [
  'native-test-base.Containerfile',
  join(
    'e2e',
    'concurrent-commits.Containerfile',
  ),
] as const;

/**
 The base image the fuzz sidecars used to pin by ID, copied from the issue that found both campaigns unable to build
 (issue 6694): a Debian Rust image no repository code builds, which left this host's store.
 */
const pinnedFuzzBaseImage = '62ba2f7ce22ba9bc501110d3452c7ae814fba367c46f7eea3629a79286353884';

/**
 `bin` folders of the Rust fuzz sidecars, relative to the package root: the modules that write their Containerfiles.
 */
const fuzzSidecarBinFolders = [
  join(
    '..',
    'cli.fuzz',
    'bin',
  ),
  join(
    '..',
    '..',
    'linter',
    'monochromatic-lint.fuzz',
    'bin',
  ),
] as const;

/**
 Spellings of a pinned base image, and what each one is, as the fuzz sidecars must never hold one.

 Each reading is a predicate rather than a pattern: `no-restricted-syntax/no-regex` refuses a regular expression outside a
 scoped disable, and every spelling here is a substring test or the image ID scan the naming rules already read a reference
 with, so a sidecar is held to the same reading the release code applies.
 */
const pinnedBaseSpellings: readonly { readonly holds: (line: string,) => boolean; readonly what: string; }[] = [
  {
    holds: function holdsABareId(line: string,): boolean {
      return holdsABareImageId(line,);
    },
    what: 'a bare image ID',
  },
  {
    holds: function holdsADigest(line: string,): boolean {
      return line.includes('@sha256:',);
    },
    what: 'a digest',
  },
  {
    holds: function holdsABaseInstruction(line: string,): boolean {
      return line.includes('FROM ',);
    },
    what: 'a base instruction of its own',
  },
];

/**
 Lines of a module that are prose rather than code: comments, in TypeScript or in a Containerfile the module writes.

 @param line - one line of a source module

 @returns true for a line whose first character starts a comment
 */
function isComment(line: string,): boolean {
  /**
   The line without the indentation before its first token.
   */
  const trimmed = line.trimStart();
  return trimmed.startsWith('//') || trimmed.startsWith('*') || trimmed.startsWith('/*');
}

/**
 A Containerfile text of the shape the record asks for, with one more instruction added.

 @param extra - lines a test adds after the base instructions

 @returns the Containerfile text, ending in a newline
 */
function containerfileWith(extra: readonly string[],): string {
  return [
    ...baseImageInstructions(),
    ...extra,
    '',
  ].join('\n');
}

await describe({
  name: testBaseTag.name,
  children: [
    it({
      name: 'names the same inputs by the same tag, with or without the digest prefix',
      fn: async () => {
        expect(testBaseTag({
          repository,
          cachyosImageId: `sha256:${imageId}`,
          containerfileText: 'FROM x\n',
        })).toBe(testBaseTag({
          repository,
          cachyosImageId: imageId,
          containerfileText: 'FROM x\n',
        }));
      },
    }),
    it({
      name: 'starts with the repository and the first digits of the image ID',
      fn: async () => {
        expect(testBaseTag({
          repository,
          cachyosImageId: imageId,
          containerfileText: 'FROM x\n',
        })
          .startsWith(`${repository}:${imageId.slice(
            0,
            12,
          )}-`)).toBe(true);
      },
    }),
    it({
      name: 'changes when the pulled CachyOS image changes',
      fn: async () => {
        expect(testBaseTag({
          repository,
          cachyosImageId: imageId,
          containerfileText: 'FROM x\n',
        })).not.toBe(testBaseTag({
          repository,
          cachyosImageId: `0${imageId.slice(1)}`,
          containerfileText: 'FROM x\n',
        }));
      },
    }),
    it({
      name: 'changes when the Containerfile text changes',
      fn: async () => {
        expect(testBaseTag({
          repository,
          cachyosImageId: imageId,
          containerfileText: 'FROM x\n',
        })).not.toBe(testBaseTag({
          repository,
          cachyosImageId: imageId,
          containerfileText: 'FROM y\n',
        }));
      },
    }),
    it({
      name: 'keeps the tag of a build that takes no arguments the one its Containerfile text alone produces',
      fn: async () => {
        /**
         Text of a Containerfile the end-to-end base is built from.
         */
        const containerfileText = 'FROM x\n';
        /**
         Full SHA-256 hex digest of the Containerfile text, computed here instead of through the module, so a changed
         composition of the hashed text shows up as a failure.
         */
        const containerfileDigest = createHash('sha256',)
          .update(containerfileText,)
          .digest('hex',);
        /**
         The Containerfile's own hash, as the module's tags keep it.
         */
        const containerfileOnlyHash = containerfileDigest.slice(0, tagHashDigits);
        /**
         Tag of a build that is given no arguments: the end-to-end base's tag, which must not move for a Containerfile
         and image that did not change.
         */
        const expected = `${repository}:${imageId.slice(0, tagHashDigits)}-${containerfileOnlyHash}`;
        expect(testBaseTag({
          repository,
          cachyosImageId: imageId,
          containerfileText,
        },)).toBe(expected,);
        expect(testBaseTag({
          repository,
          cachyosImageId: imageId,
          containerfileText,
          buildArgumentsText: '',
        },)).toBe(expected,);
      },
    }),
    it({
      name: 'changes when the build arguments change',
      fn: async () => {
        expect(testBaseTag({
          repository,
          cachyosImageId: imageId,
          containerfileText: 'FROM x\n',
          buildArgumentsText: 'A=1',
        })).not.toBe(testBaseTag({
          repository,
          cachyosImageId: imageId,
          containerfileText: 'FROM x\n',
          buildArgumentsText: 'A=2',
        }));
      },
    }),
    it({
      name: 'native-test-base.Containerfile reads the pinned browserslist data from the lock through a build argument, typing none of its values',
      fn: async () => {
        /**
         Text of the gate base's Containerfile.
         */
        const text = await readFile(
          join(
            import.meta.dirname,
            '..',
            'native-test-base.Containerfile',
          ),
          'utf8',
        );
        /**
         The lock the build script passes to it, which stays the one source of the versions and digests.
         */
        const lock = JSON.parse(await readFile(
          browserslistDataLockPath,
          'utf8',
        )) as Record<string, unknown>;
        /**
         The lock's packages, which the Containerfile takes from the lock rather than naming itself.
         */
        const pinnedDataPackages = pinnedPackageNames(lock,);
        expect(text.includes('ARG BROWSERSLIST_DATA_LOCK',)).toBe(true,);
        expect(pinnedDataPackages.length,).toBeGreaterThan(0,);
        for (const name of pinnedDataPackages) {
          /**
           The pinned entry of one npm package.
           */
          const pinned = lock[name] as {
            readonly version: string;
            readonly integrity: string;
          };
          expect(text.includes(name,),).toBe(false,);
          expect(text.includes(pinned.version,),).toBe(false,);
          expect(text.includes(pinned.integrity,),).toBe(false,);
        }
      },
    }),
    ...derivedContainerfiles.map(function baseRuleTest(path) {
      return it({
        name: `${path} takes its base from the CACHYOS_IMAGE argument on the latest tag, with no version or digest`,
        fn: async () => {
          /**
           Text of the Containerfile.
           */
          const text = await readFile(
            join(
              import.meta.dirname,
              '..',
              path,
            ),
            'utf8',
          );
          /**
           Instructions that start a stage or declare the base argument.
           */
          const instructions = text.split('\n')
            .filter(function startsStage(line) {
              return line.startsWith('FROM ') || line.startsWith('ARG CACHYOS_IMAGE');
            });
          expect(instructions[0]).toBe('ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest');
          expect(instructions[1]?.startsWith(`FROM \${CACHYOS_IMAGE}`,),).toBe(true,);
          expect(text.includes('@sha256:')).toBe(false);
        },
      });
    }),
  ],
});

await describe({
  name: 'fuzz sidecar base image naming',
  children: [
    it({
      name: `${baseImageInstructions.name} is the ARG and FROM pair the container base decision writes`,
      fn: async () => {
        expect(baseImageInstructions()).toEqual([
          'ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest',
          `FROM \${CACHYOS_IMAGE}`,
        ]);
      },
    }),
    describe({
      name: holdsABareImageId.name,
      children: [
        it({
          name: 'finds the pinned ID wherever a Containerfile or a source writes it',
          fn: async () => {
            expect(holdsABareImageId(`COPY ${pinnedFuzzBaseImage} /fuzz/bin/base`,),).toBe(true,);
            expect(holdsABareImageId(`RUN ["echo", "${pinnedFuzzBaseImage}"]`,),).toBe(true,);
          },
        }),
        it({
          name: 'refuses a run of another length, and a run touching a word of its own',
          fn: async () => {
            // One digit short and one digit long, so a run that is not an image ID names nothing either.
            /**
             The pinned ID with a digit taken off its end, which is one digit short of an image ID.
             */
            const oneDigitShort = pinnedFuzzBaseImage.slice(1,);
            expect(holdsABareImageId(oneDigitShort,),).toBe(false,);
            expect(holdsABareImageId(`${pinnedFuzzBaseImage}0`,),).toBe(false,);
            // A run touching another word character is part of that word, which the ID it wrote is not.
            expect(holdsABareImageId(`x${pinnedFuzzBaseImage}`,),).toBe(false,);
            expect(holdsABareImageId(`${pinnedFuzzBaseImage}z`,),).toBe(false,);
            expect(holdsABareImageId('COPY bin /fuzz/bin',),).toBe(false,);
          },
        }),
      ],
    }),
    describe({
      name: baseImageNameProblem.name,
      children: [
        it({
          name: 'accepts every CachyOS reference the resolver may return, on its latest tag',
          fn: async () => {
            for (const base of [
              'docker.io/cachyos/cachyos-v4:latest',
              'docker.io/cachyos/cachyos-v3:latest',
              'docker.io/cachyos/cachyos:latest',
            ])
              expect(baseImageNameProblem({ base, })).toBe(NO_PROBLEM,);
          },
        }),
        it({
          name: 'refuses the bare image ID both fuzz campaigns pinned, and says it is an ID',
          fn: async () => {
            expect(baseImageNameProblem({ base: pinnedFuzzBaseImage, }))
              .toContain('is a bare image ID');
          },
        }),
        it({
          name: 'refuses a tag other than latest, another registry, and a digest',
          fn: async () => {
            expect(baseImageNameProblem({ base: 'docker.io/cachyos/cachyos:1.0', }))
              .toContain('is not one of the CachyOS images the resolver names on the latest tag');
            expect(baseImageNameProblem({ base: 'docker.io/library/ubuntu:24.04', }))
              .toContain('is not one of the CachyOS images the resolver names on the latest tag');
            expect(baseImageNameProblem({
              base: `docker.io/cachyos/cachyos-v4@sha256:${pinnedFuzzBaseImage}`,
            })).toContain('carries a digest');
          },
        }),
      ],
    }),
    describe({
      name: containerfileBaseProblem.name,
      children: [
        it({
          name: 'accepts a Containerfile that names its base through the argument alone',
          fn: async () => {
            expect(containerfileBaseProblem({
              containerfile: 'Containerfile',
              text: containerfileWith(['COPY bin /fuzz/bin',]),
            })).toBe(NO_PROBLEM,);
          },
        }),
        it({
          name: 'refuses the pinned ID as a stage base, as the issue wrote it',
          fn: async () => {
            expect(containerfileBaseProblem({
              containerfile: 'Containerfile',
              text: `FROM ${pinnedFuzzBaseImage}\nCOPY bin /fuzz/bin\n`,
            })).toContain('does not name its base with ARG CACHYOS_IMAGE');
          },
        }),
        it({
          name: 'refuses a second stage whose base is written out',
          fn: async () => {
            expect(containerfileBaseProblem({
              containerfile: 'Containerfile',
              text: containerfileWith([
                'FROM docker.io/cachyos/cachyos:latest',
                'COPY bin /fuzz/bin',
              ],),
            })).toContain('base instructions');
          },
        }),
        it({
          name: 'refuses a digest and a bare ID anywhere else in the file',
          fn: async () => {
            expect(containerfileBaseProblem({
              containerfile: 'Containerfile',
              text: containerfileWith([
                'COPY bin /fuzz/bin',
                `RUN ["echo", "docker.io/cachyos/cachyos-v4@sha256:${pinnedFuzzBaseImage}"]`,
              ],),
            })).toContain('carries a digest');
            expect(containerfileBaseProblem({
              containerfile: 'Containerfile',
              text: containerfileWith([
                'COPY bin /fuzz/bin',
                `COPY ${pinnedFuzzBaseImage} /fuzz/bin/base`,
              ],),
            })).toContain('holds a bare image ID');
          },
        }),
      ],
    }),
    it({
      name: 'every block of a fuzz sidecar that writes a Containerfile takes the base from the shared module, and none pins one',
      fn: async () => {
        /**
         Every sidecar's scripts, read once so the claims below read text alone.
         */
        const sidecars = await Promise.all(fuzzSidecarBinFolders.map(async function readOneSidecar(folder,): Promise<{
          readonly folder: string;
          readonly scripts: readonly { readonly name: string; readonly text: string; }[];
        }> {
          /**
           Directory of one sidecar's verification scripts.
           */
          const directory = join(
            import.meta.dirname,
            '..',
            folder,
          );
          /**
           The sidecar's script file names, in the directory's own order.
           */
          const names = await readdir(directory,);
          /**
           Text of every script the sidecar holds, by its own name.
           */
          const scripts = await Promise.all(names
            .filter(function isScript(name,): boolean {
              return name.endsWith('.ts',);
            },)
            .map(async function readOneScript(name,): Promise<{ readonly name: string; readonly text: string; }> {
              return {
                name,
                text: await readFile(
                  join(
                    directory,
                    name,
                  ),
                  'utf8',
                ),
              };
            },),);
          return {
            folder,
            scripts,
          };
        },),);
        for (const { folder, scripts, } of sidecars) {
          expect(scripts.length,).toBeGreaterThan(0,);
          // A sidecar that lost the import writes its own base, so a sidecar with no importer fails here.
          expect(scripts.filter(function namesTheBaseModule(script,): boolean {
            return script.text.includes('native-fuzz-base-image.ts',);
          },).length,).toBeGreaterThan(0,);
          for (const script of scripts) {
            for (const { holds, what, } of pinnedBaseSpellings) {
              for (const line of script.text.split('\n')) {
                if (isComment(line,))
                  continue;
                expect(
                  holds(line,)
                    ? `${folder}/${script.name}: ${what}: ${line.trim()}`
                    : undefined,
                ).toBeUndefined();
              }
            }
          }
        }
      },
    }),
  ],
});
