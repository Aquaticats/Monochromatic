/**
 What a review of a change reads: the range that names what changed, the diff of it under the reviewed source folder, the code
 files a reviewer is given, and the tests the change touched, which a review of a change to tests alone judges. Every git answer
 here is handed in by the test, so no checkout, worktree or process is involved.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type CommandOutput,
  ReviewGitError,
  codeFilesAmong,
  materialOfAReview,
  rangeOfABranch,
  testFilesAmong,
} from '../dist/final/node/index.mjs';

/**
 The branch under review, which the expectations are built from.

 @returns the branch's name

 @example
 ```ts
 const branch = aBranch();
 ```
 */
function aBranch(): string {
  return 'fix/rewrite-the-gate';
}

/**
 The integration branch a change is read against.

 @returns the branch's name

 @example
 ```ts
 const integration = anIntegrationBranch();
 ```
 */
function anIntegrationBranch(): string {
  return 'main';
}

/**
 The commit under review.

 @returns the commit's id

 @example
 ```ts
 const commit = aCommit();
 ```
 */
function aCommit(): string {
  return 'abc123';
}

/**
 The source folder whose changes are reviewed.

 @returns the folder's path

 @example
 ```ts
 const source = aSourceFolder();
 ```
 */
function aSourceFolder(): string {
  return 'package/a/src';
}

/**
 An answer from a stand-in git.

 @param stdout - what it prints

 @returns the answer

 @example
 ```ts
 const answered = answered('main');
 ```
 */
function answered(stdout: string,): CommandOutput {
  return {
    status: 0,
    stdout,
    stderr: '',
  };
}

/**
 The manifest of the package whose change is reviewed, which decides how that package is built and run.

 @returns the path, from the top of the checkout

 @example
 ```ts
 const manifest = aManifestPath();
 ```
 */
function aManifestPath(): string {
  return `${aSourceFolder()}/Cargo.toml`;
}

/**
 The note beside the code, which no build reads.

 @returns the path, from the top of the checkout

 @example
 ```ts
 const note = aNotePath();
 ```
 */
function aNotePath(): string {
  return `${aSourceFolder()}/notes.md`;
}

/**
 The path of a code file whose name holds a byte outside ASCII, exactly as the file system names it and as the reviewed commit
 holds it.

 @returns the path, from the top of the checkout

 @example
 ```ts
 const path = aPathWithAByteOutsideAscii();
 ```
 */
function aPathWithAByteOutsideAscii(): string {
  return `${aSourceFolder()}/café.ts`;
}

/**
 What this machine's git answers when it is asked for that path without `-z`: the whole path inside quotes, with the byte outside
 ASCII written as an octal escape. It is a real capture, not a made-up string: git 2.56.1 in a throwaway repository answered
 `"package/a/src/caf\303\251.ts"`, which `keep/logs/git-quoting-capture-2026-12-02.txt` holds byte for byte.

 @returns the name git prints for that path when it quotes it

 @example
 ```ts
 const shown = theQuotedFormOfThatPath();
 ```
 */
function theQuotedFormOfThatPath(): string {
  return String.raw`"package/a/src/caf\303\251.ts"`;
}

/**
 A stand-in git that answers about a code file whose name holds a byte outside ASCII the way this machine's real git does: the
 quoted name when the question carries no `-z`, and the name exactly as the file system holds it, ended by a zero byte, when it
 does. The two answers are the captures in `keep/logs/git-quoting-capture-2026-12-02.txt`, so a reading that takes a quoted name
 for a path fails here as it would against a real repository.

 @returns a git that answers the three questions one reading asks

 @example
 ```ts
 const git = gitAnsweringAboutAPathGitQuotes();
 ```
 */
function gitAnsweringAboutAPathGitQuotes(): (
  request: { readonly words: readonly string[] },
) => Promise<CommandOutput> {
  return async function git({ words, }: { readonly words: readonly string[] },): Promise<CommandOutput> {
    /**
     Whether the question asks for names, which are the answers a path is read from.
     */
    const asksForNames = (words[0] === 'ls-tree') || (words[1] === '--name-only');
    if (!asksForNames) {
      return answered('a diff of that file',);
    }
    /**
     Whether the question asks for the names unquoted, which is what `-z` makes git answer.
     */
    const unquoted = words.includes('-z',);
    // The plain file beside it, so the reading filters a change's files from the commit's own list rather than reading one entry.
    return answered((words[0] === 'ls-tree')
      ? (unquoted
        ? namesAsGitAnswersWithZ({ paths: [aPathWithAByteOutsideAscii(), `${aSourceFolder()}/plain.ts`], },)
        : `${theQuotedFormOfThatPath()}\n${aSourceFolder()}/plain.ts\n`)
      : (unquoted ? namesAsGitAnswersWithZ({ paths: [aPathWithAByteOutsideAscii(),], },) : `${theQuotedFormOfThatPath()}\n`));
  };
}

/**
 The answer a stand-in git gives a name-only question, in the shape this machine's git gives with `-z`: each name ended by a zero
 byte, so a name holding a line feed or a quote is one name too. `keep/logs/git-quoting-capture-2026-12-02.txt` holds that shape
 as git 2.56.1 printed it.

 @param paths - the paths git would name, each from the top of the checkout

 @returns the answer's text

 @example
 ```ts
 const shown = namesAsGitAnswersWithZ({ paths: ['package/a/src/gate.rs'], },);
 ```
 */
function namesAsGitAnswersWithZ({ paths, }: { readonly paths: readonly string[] },): string {
  return `${paths.join('\0',)}\0`;
}

/**
 A stand-in git whose change touches exactly the paths given, which the reviewed commit still holds.

 @param paths - the paths the change touched, each from the top of the checkout

 @returns a git that answers the three questions one reading asks

 @example
 ```ts
 const git = gitTouching({ paths: [`${aSourceFolder()}/Cargo.toml`], },);
 ```
 */
function gitTouching({ paths, }: { readonly paths: readonly string[] },): (
  request: { readonly words: readonly string[] },
) => Promise<CommandOutput> {
  return async function git({ words, }: { readonly words: readonly string[] },): Promise<CommandOutput> {
    /**
     The paths as git answers a name-only question with `-z`: each ended by a zero byte.
     */
    const listed = namesAsGitAnswersWithZ({ paths, },);
    return answered((words[0] === 'ls-tree') ? listed : ((words[1] === '--name-only') ? listed : 'a diff of them'),);
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: rangeOfABranch.name,
      children: [
        it({
          name: 'reads a branch the integration has not merged as the integration against its own branch, so the range excludes what both share',
          fn: async () => {
            expect(rangeOfABranch({
              branch: aBranch(),
              tip: aCommit(),
              integration: anIntegrationBranch(),
              merges: [],
            },),).toBe(`${anIntegrationBranch()}...${aBranch()}`,);
          },
        },),
        it({
          name: 'reads a branch a merge already took as that merge\'s first parent against the branch, because the integration range would be empty',
          fn: async () => {
            /**
             The merge that took the branch's tip.
             */
            const merge = 'def456';
            /**
             The merge's own parents, of which the second is the branch's tip.
             */
            const parents = '789abc';
            expect(rangeOfABranch({
              branch: aBranch(),
              tip: aCommit(),
              integration: anIntegrationBranch(),
              merges: [`${merge} ${parents} ${aCommit()}`,],
            },),).toBe(`${merge}^1...${aBranch()}`,);
          },
        },),
      ],
    },),
    describe({
      name: codeFilesAmong.name,
      children: [
        it({
          name: 'keeps the code a reviewer reads, and leaves out the tests, the fixtures and the notes beside it',
          fn: async () => {
            expect(codeFilesAmong({
              paths: [
                'package/a/src/gate.rs',
                'package/a/src/gate_tests.rs',
                'package/a/src/gate.unit.test.ts',
                'package/a/src/stand-in-git.ts',
                'package/a/test_support/fixture.rs',
                'package/a/test_support/Cargo.toml',
                'package/a/src/notes.md',
              ],
            },),).toEqual(['package/a/src/gate.rs',],);
          },
        },),
        it({
          name: 'keeps the manifest a change touched, and leaves out the lockfile a tool writes and the note beside it, because nobody reads a lockfile whole',
          fn: async () => {
            expect(codeFilesAmong({
              paths: [
                aManifestPath(),
                `${aSourceFolder()}/Cargo.lock`,
                aNotePath(),
              ],
            },),).toEqual([aManifestPath(),],);
          },
        },),
        it({
          name: 'keeps every variant of a manifest named for the tool it configures, whether the tool\'s word begins the name or ends it, because each variant decides the same build',
          fn: async () => {
            /**
             The variants, each a file this repository names the way it names that tool's other files.
             */
            const variants = [
              `${aSourceFolder()}/tsconfig.build.json`,
              `${aSourceFolder()}/nextest.windows-gnu.toml`,
              `${aSourceFolder()}/Containerfile.release`,
              `${aSourceFolder()}/native-test-base.Containerfile`,
              `${aSourceFolder()}/.cargo/config.toml`,
            ];
            expect(codeFilesAmong({ paths: variants, },),).toEqual(variants,);
          },
        },),
        it({
          name: 'leaves out a note that merely begins with a tool word, and a configuration inside a folder that only ends with the tool word, because neither is the build decision it looks like',
          fn: async () => {
            expect(codeFilesAmong({
              paths: [
                `${aSourceFolder()}/tsconfig-notes.md`,
                `${aSourceFolder()}/ContainerfileREADME.md`,
                `${aSourceFolder()}/foo.cargo/config.toml`,
              ],
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: testFilesAmong.name,
      children: [
        it({
          name: 'keeps the tests a change touched, which a review leaves out beside code and judges on their own when no code changed',
          fn: async () => {
            expect(testFilesAmong({
              paths: [
                'package/a/src/gate.rs',
                'package/a/src/gate_tests.rs',
                'package/a/src/gate.unit.test.ts',
                'package/a/src/stand-in-git.ts',
                'package/a/test_support/fixture.rs',
                'package/a/src/notes.md',
              ],
            },),).toEqual(['package/a/src/gate_tests.rs', 'package/a/src/gate.unit.test.ts',],);
          },
        },),
        it({
          name: 'keeps no fixture and no stand-in program, because no run of one says whether a test still catches anything',
          fn: async () => {
            expect(testFilesAmong({
              paths: [
                'package/a/src/stand-in-git.ts',
                'package/a/test_support/fixture.rs',
                `${aSourceFolder()}/stand-in-pi.ts`,
              ],
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: materialOfAReview.name,
      children: [
        it({
          name: 'reads each range\'s diff under the source folder, keeps only the code the reviewed commit still holds, and asks git for each with the words that filter them',
          fn: async () => {
            /**
             The git questions the reading asked, in order.
             */
            const asked: (readonly string[])[] = [];
            /**
             What the stand-in git answers, by the first word that tells the questions apart.
             */
            const answers = new Map<string, string>([
              ['diff', `diff --git a/${aSourceFolder()}/gate.rs b/${aSourceFolder()}/gate.rs`],
              ['ls-tree', namesAsGitAnswersWithZ({ paths: [`${aSourceFolder()}/gate.rs`,], },)],
            ],);
            /**
             A git that answers the reading's questions.
             */
            async function git({ words, }: { readonly words: readonly string[] }): Promise<CommandOutput> {
              asked.push(words,);
              if (words[0] === 'ls-tree') {
                return answered(answers.get('ls-tree') ?? '',);
              }
              return answered((words[1] === '--name-only')
                ? namesAsGitAnswersWithZ({ paths: [
                  `${aSourceFolder()}/gate.rs`,
                  `${aSourceFolder()}/gate_tests.rs`,
                  `${aSourceFolder()}/gone.rs`,
                ], },)
                : (answers.get('diff') ?? ''),);
            }
            /**
             The ranges the review reads.
             */
            const ranges = [`${anIntegrationBranch()}...${aBranch()}`,];
            /**
             What the reading answered.
             */
            const material = await materialOfAReview({
              git,
              checkoutFolder: '/repo',
              ranges,
              source: aSourceFolder(),
              commit: aCommit(),
            },);
            expect(material.diff,).toContain(aSourceFolder(),);
            expect(material.files,).toEqual([`${aSourceFolder()}/gate.rs`,],);
            expect(asked,).toContainEqual([
              'diff',
              ranges[0],
              '--',
              aSourceFolder(),
            ],);
            expect(asked,).toContainEqual([
              'diff',
              '--name-only',
              '--diff-filter=AM',
              '-z',
              ranges[0],
              '--',
              aSourceFolder(),
            ],);
            expect(asked,).toContainEqual([
              'ls-tree',
              '--name-only',
              '-r',
              '-z',
              aCommit(),
              '--',
              aSourceFolder(),
            ],);
          },
        },),
        it({
          name: 'refuses to answer when git did not answer with a success, naming the question and what git said',
          fn: async () => {
            /**
             A git that refuses every question.
             */
            async function git(): Promise<CommandOutput> {
              return {
                status: 128,
                stdout: '',
                stderr: 'not a git repository',
              };
            }
            try {
              await materialOfAReview({
                git,
                checkoutFolder: '/repo',
                ranges: [`${anIntegrationBranch()}...${aBranch()}`,],
                source: aSourceFolder(),
                commit: aCommit(),
              },);
            }
            catch (error) {
              expect(error,).toBeInstanceOf(ReviewGitError,);
              expect(String(error,),).toContain('not a git repository',);
              return;
            }
            throw new Error('a git that refused every question produced a review material',);
          },
        },),
        it({
          name: 'answers no file for a change that touches only tests under the source folder, and answers the test it touched, which is what a review of it judges',
          fn: async () => {
            /**
             A git whose change is one test file.
             */
            async function git({ words, }: { readonly words: readonly string[] }): Promise<CommandOutput> {
              /**
               The one name this change touched.
               */
              const listed = namesAsGitAnswersWithZ({ paths: [`${aSourceFolder()}/gate_tests.rs`,], },);
              return answered((words[0] === 'ls-tree')
                ? listed
                : (words[1] === '--name-only')
                  ? listed
                  : 'a diff of a test');
            }
            expect(await materialOfAReview({
              git,
              checkoutFolder: '/repo',
              ranges: [`${anIntegrationBranch()}...${aBranch()}`,],
              source: aSourceFolder(),
              commit: aCommit(),
            },),).toEqual({
              diff: 'a diff of a test',
              files: [],
              tests: [`${aSourceFolder()}/gate_tests.rs`,],
            },);
          },
        },),
        it({
          name: 'keeps a manifest a change touched beside a note, because a reviewer can say what a changed profile, feature, dependency or task does, so the change is reviewed instead of answered as nothing to review',
          fn: async () => {
            expect((await materialOfAReview({
              git: gitTouching({ paths: [aManifestPath(), aNotePath(),], },),
              checkoutFolder: '/repo',
              ranges: [`${anIntegrationBranch()}...${aBranch()}`,],
              source: aSourceFolder(),
              commit: aCommit(),
            },)).files,).toEqual([aManifestPath(),],);
          },
        },),
        it({
          name: 'keeps a manifest a change touched beside the lockfile a tool writes, and no lockfile with it, because nobody reads a lockfile whole',
          fn: async () => {
            expect((await materialOfAReview({
              git: gitTouching({ paths: [aManifestPath(), `${aSourceFolder()}/Cargo.lock`,], },),
              checkoutFolder: '/repo',
              ranges: [`${anIntegrationBranch()}...${aBranch()}`,],
              source: aSourceFolder(),
              commit: aCommit(),
            },)).files,).toEqual([aManifestPath(),],);
          },
        },),
        it({
          name: 'answers the tests a change touched beside a note, which is no file to read, and beside a code file, because a caller decides which of the two a review reads',
          fn: async () => {
            expect(await materialOfAReview({
              git: gitTouching({ paths: [aNotePath(), `${aSourceFolder()}/gate.unit.test.ts`,], },),
              checkoutFolder: '/repo',
              ranges: [`${anIntegrationBranch()}...${aBranch()}`,],
              source: aSourceFolder(),
              commit: aCommit(),
            },),).toEqual({
              diff: 'a diff of them',
              files: [],
              tests: [`${aSourceFolder()}/gate.unit.test.ts`,],
            },);
            expect(await materialOfAReview({
              git: gitTouching({ paths: [`${aSourceFolder()}/gate.rs`, `${aSourceFolder()}/gate_tests.rs`,], },),
              checkoutFolder: '/repo',
              ranges: [`${anIntegrationBranch()}...${aBranch()}`,],
              source: aSourceFolder(),
              commit: aCommit(),
            },),).toEqual({
              diff: 'a diff of them',
              files: [`${aSourceFolder()}/gate.rs`,],
              tests: [`${aSourceFolder()}/gate_tests.rs`,],
            },);
          },
        },),
        it({
          name: 'lists a changed code file whose name holds a byte outside ASCII exactly as the file system names it, rather than the quoted name git prints without -z',
          fn: async () => {
            /**
             What the reading answered about a change to that one file.
             */
            const material = await materialOfAReview({
              git: gitAnsweringAboutAPathGitQuotes(),
              checkoutFolder: '/repo',
              ranges: [`${anIntegrationBranch()}...${aBranch()}`,],
              source: aSourceFolder(),
              commit: aCommit(),
            },);
            // The brief a review is given names this list, so a name no file has is a file the reviewer is never told to read.
            expect(material.files,).toEqual([aPathWithAByteOutsideAscii(),],);
            expect(material.files,).not.toContain(theQuotedFormOfThatPath(),);
          },
        },),
        it({
          name: 'answers no test the reviewed commit no longer holds, so a reviewer is never asked to break a test that is gone',
          fn: async () => {
            /**
             A git whose change touched two tests, of which the commit holds one.
             */
            async function git({ words, }: { readonly words: readonly string[] }): Promise<CommandOutput> {
              return answered((words[0] === 'ls-tree')
                ? namesAsGitAnswersWithZ({ paths: [`${aSourceFolder()}/gate_tests.rs`,], },)
                : (words[1] === '--name-only')
                  ? namesAsGitAnswersWithZ({ paths: [`${aSourceFolder()}/gate_tests.rs`, `${aSourceFolder()}/gone_tests.rs`], },)
                  : 'a diff of two tests');
            }
            expect((await materialOfAReview({
              git,
              checkoutFolder: '/repo',
              ranges: [`${anIntegrationBranch()}...${aBranch()}`,],
              source: aSourceFolder(),
              commit: aCommit(),
            },)).tests,).toEqual([`${aSourceFolder()}/gate_tests.rs`,],);
          },
        },),
      ],
    },),
  ],
},);
