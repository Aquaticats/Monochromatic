/**
 Tests for the pi guardrail decision that refuses a command starting an interactive editor.

 The rule is for the state a command reaches, not against a program:
 an editor that ends by itself under this tool is allowed,
 and one that waits for ever is refused wherever the shell analysis sees it in command position.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  evaluateBashGuard,
  GUARDRAIL_NOT_BLOCKED,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Executable name that marks a path word as the real Git binary, injected so these fixtures need no host installation.
 */
const FIXTURE_REAL_GIT_BASENAME = 'git';

/**
 Options that keep every fixture command independent of the host and of the caller's working folder.
 */
const FIXTURE_OPTIONS = {
  realGitBasenames: [FIXTURE_REAL_GIT_BASENAME,],
  cwd: scratchRoot(),
};

/**
 One fixture command with the words a failing case prints.
 */
type CommandFixture = {
  /**
   What the command does, named in the test's own name.
   */
  readonly label: string;
  /**
   Shell command handed to the guard.
   */
  readonly command: string;
};

/**
 Commands that reach an editor which waits for ever, one per shape the analysis must see.

 The shapes are the ones the guard owes: a plain start, a start after `cd`, an assignment prefix,
 the `env` and `command` wrappers, an absolute path, command substitution, a pipeline, a newline,
 a shell's `-c` string, the other wrappers a command line writes, and a quoted or escaped word.
 */
const REFUSED_COMMANDS: readonly CommandFixture[] = [
  { label: 'a plain start on a file', command: 'vim notes.txt', },
  { label: 'a start after cd', command: 'cd doc && vim notes.txt', },
  { label: 'a start behind an assignment', command: 'X=1 vim notes.txt', },
  { label: 'a start behind env', command: 'env vim notes.txt', },
  { label: 'a start behind command', command: 'command vim notes.txt', },
  { label: 'a start behind command on the default search path', command: 'command -p vim notes.txt', },
  { label: 'a start by absolute path', command: '/usr/bin/vim notes.txt', },
  { label: 'a start inside command substitution', command: 'echo $(vim notes.txt)', },
  { label: 'a start at the end of a pipeline', command: 'cat notes.txt | vim', },
  { label: 'a start after a newline', command: 'echo hi\nvim notes.txt', },
  { label: 'a start inside a shell -c string', command: "bash -c 'vim notes.txt'", },
  { label: 'a start after a semicolon', command: 'echo hi; vim notes.txt', },
  { label: 'a start behind timeout', command: 'timeout 60 vim notes.txt', },
  { label: 'a start behind sudo', command: 'sudo vim notes.txt', },
  { label: 'a start behind xargs', command: 'printf notes.txt | xargs vim', },
  { label: 'a start behind eval', command: 'eval "vim notes.txt"', },
  { label: 'a start behind find -exec', command: String.raw`find . -name notes.txt -exec vim {} \;`, },
  { label: 'a start whose word is quoted', command: '"vim" notes.txt', },
  { label: 'a start whose word is escaped', command: String.raw`\vim notes.txt`, },
  { label: 'a start whose word is split by quotes', command: 'v"im" notes.txt', },
  { label: 'a start in a command the parser rejects', command: 'vim notes.txt "unterminated', },
];

/**
 Commands that name no editor start, because the word stands where no program runs.
 */
const ALLOWED_COMMANDS: readonly CommandFixture[] = [
  { label: 'an editor name printed by echo', command: 'echo vim', },
  { label: 'an editor name searched for', command: 'grep vim notes.txt', },
  { label: 'an editor name inside a commit message', command: 'git commit -m "fix the vim mode"', },
  { label: 'an editor name in a path', command: 'ls plugin/vim/', },
  { label: 'an editor name as a file operand', command: 'cat vimrc', },
  { label: 'an editor name inside quoted prose', command: 'printf %s "vim notes.txt"', },
  { label: 'an editor name in a here-document body', command: "cat <<'EOF'\nvim notes.txt\nEOF", },
  { label: 'an editor that ends by itself', command: 'nano notes.txt', },
  { label: 'another editor that ends by itself', command: 'helix notes.txt', },
  { label: 'a scripted change a command makes', command: "sed --in-place='' 's/one/two/g' notes.txt", },
  { label: 'a commit message taken from a file', command: 'git commit --file message.txt', },
  { label: 'a shell that only prints an editor word', command: "printf bash -c vim", },
  //region A lookup with `command` asks where a name is found and runs nothing
  { label: 'a lookup with command -v', command: 'command -v vi', },
  { label: 'a verbose lookup with command -V', command: 'command -V view', },
  { label: 'a lookup with command -pv', command: 'command -pv vi', },
  { label: 'a lookup of vim', command: 'command -v vim', },
  { label: 'a lookup whose answer decides the next command', command: 'command -v nvim >/dev/null 2>&1 && echo have', },
  { label: 'a lookup in an if condition', command: 'if command -v vim >/dev/null; then echo yes; fi', },
  { label: 'a lookup inside a test', command: '[ -x "$(command -v vim)" ] && echo yes', },
  { label: 'a lookup inside a shell -c string', command: "sh -c 'command -v vim'", },
  { label: 'a lookup in a command the parser rejects', command: 'command -v vi "unterminated', },
  //endregion A lookup with `command` asks where a name is found and runs nothing

  //region A relative path is a project's own program, not the system's editor
  { label: 'a project program named view, run by relative path', command: './view notes.txt', },
  { label: 'a project program named edit, run from a folder', command: 'bin/edit notes.txt', },
  { label: 'a project program named vi, run from a folder', command: 'tools/vi notes.txt', },
  { label: 'a project program named vim, run one folder up', command: '../vim notes.txt', },
  //endregion A relative path is a project's own program, not the system's editor
];

/**
 Every name this tool was measured to hang on, each with the editor word the refusal must name.
 */
const REFUSED_NAMES: readonly CommandFixture[] = [
  { label: 'vim', command: 'vim notes.txt', },
  { label: 'ex', command: 'ex notes.txt', },
  { label: 'view', command: 'view notes.txt', },
  { label: 'vimdiff', command: 'vimdiff a.txt b.txt', },
  { label: 'rvim', command: 'rvim notes.txt', },
  { label: 'vi', command: 'vi notes.txt', },
  { label: 'edit', command: 'edit notes.txt', },
  { label: 'nvim', command: 'nvim notes.txt', },
  { label: 'rview', command: 'rview notes.txt', },
  { label: 'vedit', command: 'vedit notes.txt', },
  { label: 'vimtutor', command: 'vimtutor', },
];

//region The refusal's words, copied from a real call

/**
 The whole refusal the built guard printed for `vim notes.txt`, copied from
 `keep/logs/the-refusals-for-one-two-and-three-editors.log` of the round that measured it.

 It is one line because it is a quotation: a broken line would be other words.
 */
const ONE_EDITOR_REFUSAL = "Blocked: this command starts the interactive editor `vim`, and a call that starts one under this tool never ends. The tool gives every command the null device as its standard input, so the editor's input has already ended before it reads a key; an editor that reaches the end of its input reads its standard error instead, the tool never writes a byte there, so the editor waits for ever, no answer reaches you, and that call stands open until someone ends the run. An agent has no use for an interactive editor: change files with your own tools. The `read` tool shows a file's lines, the `edit` tool replaces the exact text you name, and the `write` tool writes a whole file. For a change a command should make, run a program that ends by itself, such as `sed --in-place='' 's/<pattern>/<replacement>/g' <file>`. To give a commit its message, pass it on the command line (`git commit --message \"<message>\"`) or from a file (`git commit --file <path>`). Every form of this name is refused, scripted forms included, because a form that ends and one that waits are told apart only by reading that editor's own options and commands.";

/**
 The same refusal for `vim a.txt && nvim b.txt`, which starts two editors.
 */
const TWO_EDITOR_REFUSAL = "Blocked: this command starts the interactive editors `vim` and `nvim`, and a call that starts one under this tool never ends. The tool gives every command the null device as its standard input, so the editor's input has already ended before it reads a key; an editor that reaches the end of its input reads its standard error instead, the tool never writes a byte there, so the editor waits for ever, no answer reaches you, and that call stands open until someone ends the run. An agent has no use for an interactive editor: change files with your own tools. The `read` tool shows a file's lines, the `edit` tool replaces the exact text you name, and the `write` tool writes a whole file. For a change a command should make, run a program that ends by itself, such as `sed --in-place='' 's/<pattern>/<replacement>/g' <file>`. To give a commit its message, pass it on the command line (`git commit --message \"<message>\"`) or from a file (`git commit --file <path>`). Every form of these names is refused, scripted forms included, because a form that ends and one that waits are told apart only by reading that editor's own options and commands.";

/**
 The same refusal for `vim a.txt; ex b.txt; view c.txt`, which starts three.
 */
const THREE_EDITOR_REFUSAL = "Blocked: this command starts the interactive editors `vim`, `ex` and `view`, and a call that starts one under this tool never ends. The tool gives every command the null device as its standard input, so the editor's input has already ended before it reads a key; an editor that reaches the end of its input reads its standard error instead, the tool never writes a byte there, so the editor waits for ever, no answer reaches you, and that call stands open until someone ends the run. An agent has no use for an interactive editor: change files with your own tools. The `read` tool shows a file's lines, the `edit` tool replaces the exact text you name, and the `write` tool writes a whole file. For a change a command should make, run a program that ends by itself, such as `sed --in-place='' 's/<pattern>/<replacement>/g' <file>`. To give a commit its message, pass it on the command line (`git commit --message \"<message>\"`) or from a file (`git commit --file <path>`). Every form of these names is refused, scripted forms included, because a form that ends and one that waits are told apart only by reading that editor's own options and commands.";

//endregion The refusal's words, copied from a real call

//endregion Fixtures

//region Assertions

/**
 Reads the refusal of one command, failing the test when the guard allowed it.
 
 @param command - shell command handed to the guard
 
 @returns the refusal reason
 
 @throws when the guard allows the command
 
 @example
 ```typescript
 await refusalOf('vim notes.txt');
 ```
 */
async function refusalOf(command: string,): Promise<string> {
  /**
   Decision the guard reaches for the command.
   */
  const decision = await evaluateBashGuard({
    input: { command, },
    ...FIXTURE_OPTIONS,
  },);
  if (decision === GUARDRAIL_NOT_BLOCKED)
    throw new Error(`Expected ${JSON.stringify(command,)} to be refused`,);
  expect(decision.block,).toBe(true,);
  return decision.reason;
}

//endregion Assertions

await describe({
  name: evaluateBashGuard.name,
  children: [
    describe({
      name: 'editor that would wait for ever',
      children: [
        //region Every shape the analysis must see
        ...REFUSED_COMMANDS.map(function refusedShape(fixture,) {
          return it({
            name: `refuses ${fixture.label}`,
            fn: async function testRefusesShape() {
              /**
               Refusal the guard returned.
               */
              const reason = await refusalOf(fixture.command,);
              expect(reason.includes('never ends',),).toBe(true,);
            },
          },);
        },),
        //endregion Every shape the analysis must see

        //region Every name measured to wait
        ...REFUSED_NAMES.map(function refusedName(fixture,) {
          return it({
            name: `names the editor ${fixture.label} in its refusal`,
            fn: async function testNamesTheEditor() {
              /**
               Refusal the guard returned.
               */
              const reason = await refusalOf(fixture.command,);
              expect(reason.includes(`the interactive editor \`${fixture.label}\``,),).toBe(true,);
            },
          },);
        },),
        it({
          name: 'refuses one editor with the whole sentence that names it',
          fn: async function testOneNameWhole() {
            /**
             Refusal of a command that starts one editor.
             */
            const reason = await refusalOf('vim notes.txt',);
            expect(reason,).toBe(ONE_EDITOR_REFUSAL,);
          },
        },),
        it({
          name: 'refuses two editors with the whole sentence that names both',
          fn: async function testTwoNamesWhole() {
            /**
             Refusal of a command that starts one editor and then another.
             */
            const reason = await refusalOf('vim a.txt && nvim b.txt',);
            expect(reason,).toBe(TWO_EDITOR_REFUSAL,);
          },
        },),
        it({
          name: 'refuses three editors with the whole sentence that names all three',
          fn: async function testThreeNamesWhole() {
            /**
             Refusal of a command that starts three editors in turn.
             */
            const reason = await refusalOf('vim a.txt; ex b.txt; view c.txt',);
            expect(reason,).toBe(THREE_EDITOR_REFUSAL,);
          },
        },),
        //endregion Every name measured to wait

        //region The advice the agent reads
        it({
          name: 'says why the call never ends',
          fn: async function testSaysWhy() {
            /**
             Refusal of one editor start.
             */
            const reason = await refusalOf('vim notes.txt',);
            expect(reason.includes('standard input',),).toBe(true,);
            expect(reason.includes('standard error',),).toBe(true,);
          },
        },),
        it({
          name: 'names the tools and the command forms to use instead',
          fn: async function testSaysWhatToUse() {
            /**
             Refusal of one editor start.
             */
            const reason = await refusalOf('vim notes.txt',);
            expect(reason.includes('`read`',),).toBe(true,);
            expect(reason.includes('`edit`',),).toBe(true,);
            expect(reason.includes('`write`',),).toBe(true,);
            expect(reason.includes('sed --in-place',),).toBe(true,);
            expect(reason.includes('git commit --message',),).toBe(true,);
            expect(reason.includes('git commit --file',),).toBe(true,);
            expect(reason.startsWith('Blocked:',),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a scripted form of a refused name',
          fn: async function testRefusesScriptedForm() {
            /**
             Refusal of the form that ends by itself, which a reading of the options cannot tell apart safely.
             */
            const reason = await refusalOf("vim -es -c 'qa!' notes.txt",);
            expect(reason.includes('`vim`',),).toBe(true,);
            expect(reason.includes('scripted forms included',),).toBe(true,);
          },
        },),
        //endregion The advice the agent reads
      ],
    },),
    describe({
      name: 'commands that name no editor start',
      children: ALLOWED_COMMANDS.map(function allowedShape(fixture,) {
        return it({
          name: `allows ${fixture.label}`,
          fn: async function testAllowsShape() {
            expect(
              await evaluateBashGuard({
                input: { command: fixture.command, },
                ...FIXTURE_OPTIONS,
              },),
            ).toBe(GUARDRAIL_NOT_BLOCKED,);
          },
        },);
      },),
    },),
  ],
},);
