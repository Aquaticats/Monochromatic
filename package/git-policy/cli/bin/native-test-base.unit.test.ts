import { createHash, } from 'node:crypto';
import { readdir, readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME } from '@monochromatic-dev/test-harness-core-matrix/ts/locked-rust-toolchain.ts';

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

//region The Rust toolchain the gate base compiles with

/**
 Name of the build argument the gate base's Containerfile reads the Rust toolchain's name from, taken from the module the
 Containerfiles of this repository share rather than typed here.
 */
const rustToolchainArgument = RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME;

/**
 Distribution packages that carry a Rust compiler, its package manager or its formatters, whose Rust is whatever the
 distribution released and never the dated name the lock records.

 The installer is not one of them: pacman has no dated nightly at all, so the image takes pacman's `rustup` and gives it
 the lock's name. What it must not take from the distribution is a compiler.
 */
const distributionRustPackages = [
  'rust',
  'cargo',
  'rustfmt',
  'rust-src',
] as const;

/**
 Packages the base image installs for the tools the tests start, which are not the Rust toolchain's business.
 */
const toolsTheTestsStart = [
  'git',
  'git-lfs',
  'cargo-nextest',
  'nodejs',
  'pnpm',
  'strace',
  'mise',
] as const;

/**
 The text of one `pacman` instruction of a Containerfile: the line that names the program and every line its backslash
 continuation reaches.

 @param text - whole text of a Containerfile

 @returns one entry per instruction, each the instruction's lines joined by a space

 @example
 ```ts
 pacmanInstructions('RUN ["pacman", \\\n     "git", "rust"]'); // ['RUN ["pacman",      "git", "rust"]']
 ```
 */
function pacmanInstructions(text: string,): readonly string[] {
  /**
   The file's lines, which an instruction may continue with a backslash.
   */
  const lines = text.split('\n',);
  /**
   Where each `pacman` instruction starts.
   */
  const starts = lines.flatMap(function startsAnInstruction(line, index,) {
    return line.includes('"pacman"',) ? [index] : [];
  },);
  return starts.map(function wholeInstruction(start,) {
    /**
     The instruction's lines, gathered while the line before the next one ends in a continuation.
     */
    const gathered: string[] = [];
    for (let index = start; index < lines.length; index++) {
      /**
       The line added to the instruction.
       */
      const line = lines[index] ?? '';
      gathered.push(line,);
      if (!line.trimEnd()
        .endsWith('\\',))
        break;
    }
    return gathered.join(' ',);
  },);
}

/**
 Words of a `pacman` instruction that name no package: the program itself, the array's two brackets, and the comma
 between two entries.
 */
const notAPackageName: ReadonlySet<string> = new Set([
  'pacman',
  ',',
  '[',
  ']',
],);

/**
 Whether one quoted word of a `pacman` instruction is a package the build asks for.

 @param word - one word of the instruction, already trimmed

 @returns whether the word is a package name rather than a flag, a bracket or the program

 @example
 ```ts
 isPackageName('git'); // true
 isPackageName('--needed'); // false
 ```
 */
function isPackageName(word: string,): boolean {
  if (word === '')
    return false;
  if (notAPackageName.has(word,))
    return false;
  // A flag of the program is a word that starts with a hyphen, which no package name does.
  return !word.startsWith('-',);
}

/**
 The package names one `pacman --sync` instruction of a Containerfile installs.

 The instruction is a JSON array of quoted words, so a quoted word that does not start with `-` and that is not the
 program's own name or a bracket is a package the build asks for.

 @param text - whole text of a Containerfile

 @returns the package names, in the order the instruction lists them, and nothing when the text installs none

 @example
 ```ts
 installedPackages('RUN ["pacman", "--needed", "git", "nodejs"]'); // ['git', 'nodejs']
 ```
 */
function installedPackages(text: string,): readonly string[] {
  return pacmanInstructions(text,)
    .flatMap(function quotedWords(instruction,) {
      return instruction.split('"',);
    },)
    .map(function trimmed(word,) {
      return word.trim();
    },)
    .filter(isPackageName,);
}

/**
 What a Containerfile does wrong about the Rust toolchain it compiles with, as one sentence per problem.

 @param text - whole text of a Containerfile

 @returns the problems, empty when the file takes its compiler from the lock's name through the argument

 @example
 ```ts
 rustToolchainProblems('RUN ["pacman", "--needed", "rust"]'); // ['the distribution's `rust` is installed']
 ```
 */
function rustToolchainProblems(text: string,): readonly string[] {
  /**
   The distribution's Rust packages the instruction installs.
   */
  const installed = installedPackages(text,);
  /**
   One sentence per such package, which the base must not install: pacman has no dated nightly, and a floating name
   is the compiler the lock has to govern.
   */
  const distributionRust = distributionRustPackages.filter(function listed(name,) {
    return installed.includes(name,);
  },)
    .map(function named(name,) {
      return `the distribution's \`${name}\` is installed`;
    },);
  /**
   The problems with the toolchain's own handling, each named by the word the file lacks.
   */
  const missing = [
    { word: `ARG ${rustToolchainArgument}`, says: `no \`ARG ${rustToolchainArgument}\` says which toolchain to install` },
    {
      word: `rustup toolchain install "$${rustToolchainArgument}"`,
      says: `the toolchain the argument names is never installed`,
    },
    { word: 'rustc --version --verbose', says: 'the build never prints the compiler it got' },
  ].filter(function absent(requirement,) {
    return !text.includes(requirement.word,);
  },)
    .map(function named(requirement,) {
      return requirement.says;
    },);
  return [
    ...distributionRust,
    ...missing,
  ];
}

//endregion The Rust toolchain the gate base compiles with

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
    //region The Rust toolchain the gate base compiles with

    it({
      name: 'native-test-base.Containerfile compiles with the Rust toolchain the lock names, installed from the argument rather than from pacman',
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
        expect(rustToolchainProblems(text,),).toEqual([],);
      },
    }),
    it({
      name: 'reports a distribution Rust package and an untyped install in a Containerfile that has them, so the check above cannot pass by reading nothing',
      fn: async () => {
        /**
         A Containerfile that installs pacman's `rust` and never names a toolchain, which is what the gate base held
         until 2026-12-02.
         */
        const distribution = [
          'FROM x',
          'RUN ["pacman", "--sync", "--needed", "base-devel", "rust", "git"]',
          '',
        ].join('\n',);
        /**
         The same file taking the compiler from the argument, which is the shape the check asks for.
         */
        const throughTheArgument = [
          'FROM x',
          'ARG RUST_TOOLCHAIN',
          'RUN ["pacman", "--sync", "--needed", "base-devel", "rustup", "git"]',
          'RUN rustup toolchain install "$RUST_TOOLCHAIN" --profile minimal --no-self-update',
          'RUN ["sh", "-c", "rustc --version --verbose"]',
          '',
        ].join('\n',);
        expect(rustToolchainProblems(distribution,),).toContain('the distribution\'s `rust` is installed',);
        expect(rustToolchainProblems(throughTheArgument,),).toEqual([],);
      },
    }),
    it({
      name: 'still installs the tools the tests start, so a rewritten package list does not quietly drop one',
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
         The packages the instruction installs.
         */
        const installed = installedPackages(text,);
        for (const name of toolsTheTestsStart) expect(installed,).toContain(name,);
      },
    }),
    it({
      name: 'bin/native-test-base.ts gives the gate base the version chromapm.lock.json records, so no date stands in the module',
      fn: async () => {
        /**
         Text of the module that builds the gate base.
         */
        const text = await readFile(
          join(
            import.meta.dirname,
            'native-test-base.ts',
          ),
          'utf8',
        );
        expect(text,).toContain('readLockedRustToolchain',);
        expect(text,).toContain(`${rustToolchainArgument}_BUILD_ARGUMENT_NAME}=`,);
      },
    }),

    //endregion The Rust toolchain the gate base compiles with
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
