import {
  chmod,
  mkdir,
  realpath,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  answerSubject,
  buildRuleSet,
  type RuleAnswer,
} from '../dist/final/node/opensnitch-rule-answer.mjs';
import { checkOpenSnitchRules, } from '../dist/final/node/opensnitch-rule-check.mjs';
import {
  applyToolchainRules,
  readRuleDirectory,
} from '../dist/final/node/opensnitch-toolchain-rules.mjs';
import {
  createRulesFixture,
  createScratch,
  type FixtureRule,
  NOW,
  ROOTS,
  withStandInSync,
  writeDaemonRule,
} from './fixture.toolchain-rules.ts';

/**
 A node installation path covered by the generated toolchain allowance.
 */
const COVERED_NODE = '/var/home/tester/.local/share/monochromatic-dev/toolchain/node/26.13.0/bin/node';

/**
 One rule fixture with the name the daemon keys it by.
 */
type NamedRule = FixtureRule & { readonly name: string; };

/**
 Escapes text so it stands for itself inside a regular expression.

 @param text - Text to escape.

 @returns Escaped text.
 */
function regexpText({ text, }: { readonly text: string; },): string {
  const special = ['.', '*', '+', '?', '^', '$', '{', '}', '(', ')', '|', '[', ']', '\\',].join('',);
  return Array.from(text,)
    .map(function escape(character,): string {
      return special.includes(character,) ? `\\${character}` : character;
    },)
    .join('',);
}

/**
 Builds a simple operator comparing one operand literally.

 @param operand - Operand name such as `process.path`.

 @param data - Compare text.

 @param sensitive - Whether case matters.

 @returns Operator object.

 @example
 ```ts
 simpleOperator({ operand: 'process.path', data: '/usr/bin/x', sensitive: true });
 ```
 */
function simpleOperator(
  {
    operand,
    data,
    sensitive,
  }: {
    readonly operand: string;
    readonly data: string;
    readonly sensitive: boolean;
  },
): FixtureRule {
  return {
    operand,
    data,
    type: 'simple',
    list: [],
    sensitive,
  };
}

/**
 Builds a regular expression operator comparing one operand.

 @param operand - Operand name such as `process.path`.

 @param data - Regular expression text.

 @param sensitive - Whether case matters.

 @returns Operator object.

 @example
 ```ts
 regexpOperator({ operand: 'process.path', data: '^/opt/', sensitive: true });
 ```
 */
function regexpOperator(
  {
    operand,
    data,
    sensitive,
  }: {
    readonly operand: string;
    readonly data: string;
    readonly sensitive: boolean;
  },
): FixtureRule {
  return {
    operand,
    data,
    type: 'regexp',
    list: [],
    sensitive,
  };
}

/**
 Builds an allow rule whose operator the caller chooses.

 @param name - Rule name and file stem.

 @param operator - Operator object.

 @param precedence - Whether a match ends the walk.

 @returns Named rule fixture.

 @example
 ```ts
 allowRule({ name: 'allow-x', operator: simpleOperator({ operand: 'process.path', data: '/usr/bin/x', sensitive: true }), precedence: false });
 ```
 */
function allowRule(
  {
    name,
    operator,
    precedence = false,
  }: {
    readonly name: string;
    readonly operator: FixtureRule;
    readonly precedence?: boolean;
  },
): NamedRule {
  return {
    name,
    action: 'allow',
    enabled: true,
    precedence,
    operator,
  };
}

/**
 Builds a reject rule whose operator the caller chooses.

 @param name - Rule name and file stem.

 @param operator - Operator object.

 @returns Named rule fixture.

 @example
 ```ts
 rejectRule({ name: 'reject-x', operator: simpleOperator({ operand: 'process.path', data: '/usr/bin/x', sensitive: true }) });
 ```
 */
function rejectRule(
  {
    name,
    operator,
  }: {
    readonly name: string;
    readonly operator: FixtureRule;
  },
): NamedRule {
  return {
    name,
    action: 'reject',
    enabled: true,
    precedence: false,
    operator,
  };
}

/**
 Builds a deny rule whose operator the caller chooses.

 @param name - Rule name and file stem.

 @param operator - Operator object.

 @returns Named rule fixture.

 @example
 ```ts
 denyRule({ name: 'deny-x', operator: simpleOperator({ operand: 'process.path', data: '/usr/bin/x', sensitive: true }) });
 ```
 */
function denyRule(
  {
    name,
    operator,
  }: {
    readonly name: string;
    readonly operator: FixtureRule;
  },
): NamedRule {
  return {
    name,
    action: 'deny',
    enabled: true,
    precedence: false,
    operator,
  };
}

/**
 Answers one path against a fresh fixture rules directory.

 @param rules - Rules written to the directory.

 @param processPath - Program path to answer.

 @param commandLine - Command line to answer with, absent for a program only.

 @returns What the walk answers.

 @example
 ```ts
 await answerRules({ rules: [allowRule({ name: 'allow-x', operator: simpleOperator({ operand: 'process.path', data: '/usr/bin/x', sensitive: true }) })], processPath: '/usr/bin/x' });
 ```
 */
async function answerRules(
  {
    rules,
    processPath,
    commandLine,
  }: {
    readonly rules: readonly NamedRule[];
    readonly processPath: string;
    readonly commandLine?: string;
  },
): Promise<RuleAnswer> {
  await using fixture = await createRulesFixture();
  await Promise.all(rules.map(function writeOne(rule,): Promise<string> {
    return writeDaemonRule({
      directory: fixture.directory,
      rule,
    },);
  },),);
  /**
   Rule files read from the fixture directory.
   */
  const entries = await readRuleDirectory({ rulesDirectory: fixture.directory, },);
  return answerSubject({
    ruleSet: buildRuleSet({ entries, },),
    subject: {
      ...DEFAULT_CONNECTION,
      processPath,
      ...(commandLine === undefined ? {} : { commandLine, }),
    },
  },);
}

/**
 Path a precedence allow and a later reject both match.
 */
const PRECEDENCE_PATH = '/opt/prec/rejected';

/**
 Connection fields used by answer tests that do not ask about the destination.
 */
const DEFAULT_CONNECTION = {
  protocols: ['tcp4',],
  destPort: 443,
  destHost: '',
  userId: '1000',
  accountName: 'tester',
} as const;

await describe({
  name: answerSubject.name,
  concurrency: 1,
  children: [
    it({
      name: 'answers a simple allow rule with the rule that gave it',
      fn: async () => {
        /**
         Answer for the path the exact simple rule names.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: 'allow-simple',
              operator: simpleOperator({
                operand: 'process.path',
                data: '/usr/bin/curl',
                sensitive: true,
              },),
            },),
          ],
          processPath: '/usr/bin/curl',
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('allow-simple',);
      },
    },),
    it({
      name: 'answers a path only a regular expression allows',
      fn: async () => {
        /**
         Answer for a path matching the pattern.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: 'allow-pattern',
              operator: regexpOperator({
                operand: 'process.path',
                data: '^/opt/node/[^/]+/bin/node$',
                sensitive: true,
              },),
            },),
          ],
          processPath: '/opt/node/22.11.0/bin/node',
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('allow-pattern',);
      },
    },),
    it({
      name: 'answers a path a reject rule names with reject',
      fn: async () => {
        /**
         Answer for the rejected path.
         */
        const answer = await answerRules({
          rules: [
            rejectRule({
              name: 'reject-named',
              operator: simpleOperator({
                operand: 'process.path',
                data: '/usr/bin/rsync',
                sensitive: true,
              },),
            },),
          ],
          processPath: '/usr/bin/rsync',
        },);
        expect(answer.verdict,).toBe('reject',);
        expect(answer.rule?.displayName,).toBe('reject-named',);
      },
    },),
    it({
      name: 'lets a precedence allow beat a matching reject that sorts after it',
      fn: async () => {
        /**
         Answer for a path both rules match.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: '000-allow-precedence',
              precedence: true,
              operator: regexpOperator({
                operand: 'process.path',
                data: '^/opt/prec/',
                sensitive: true,
              },),
            },),
            rejectRule({
              name: 'reject-always-simple-prec',
              operator: simpleOperator({
                operand: 'process.path',
                data: PRECEDENCE_PATH,
                sensitive: true,
              },),
            },),
          ],
          processPath: PRECEDENCE_PATH,
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('000-allow-precedence',);
      },
    },),
    it({
      name: 'answers ask when no rule matches',
      fn: async () => {
        /**
         Answer for a path no rule names.
         */
        const answer = await answerRules({
          rules: [],
          processPath: '/opt/nothing/here',
        },);
        expect(answer.verdict,).toBe('ask',);
        expect(answer.reason,).toBe('no rule matches',);
      },
    },),
    it({
      name: 'lets a reject sorting before a precedence allow win',
      fn: async () => {
        /**
         Answer for a path both rules match where the reject sorts first.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: 'zzz-allow-precedence',
              precedence: true,
              operator: regexpOperator({
                operand: 'process.path',
                data: '^/opt/prec/',
                sensitive: true,
              },),
            },),
            rejectRule({
              name: '000-reject-first',
              operator: simpleOperator({
                operand: 'process.path',
                data: PRECEDENCE_PATH,
                sensitive: true,
              },),
            },),
          ],
          processPath: PRECEDENCE_PATH,
        },);
        expect(answer.verdict,).toBe('reject',);
        expect(answer.rule?.displayName,).toBe('000-reject-first',);
      },
    },),
    it({
      name: 'lets a matching reject beat an earlier non-precedence allow',
      fn: async () => {
        /**
         Answer where a non-precedence allow matches before a reject.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: '000-allow-plain',
              operator: regexpOperator({
                operand: 'process.path',
                data: '^/opt/x/',
                sensitive: true,
              },),
            },),
            rejectRule({
              name: 'reject-after',
              operator: simpleOperator({
                operand: 'process.path',
                data: '/opt/x/y',
                sensitive: true,
              },),
            },),
          ],
          processPath: '/opt/x/y',
        },);
        expect(answer.verdict,).toBe('reject',);
        expect(answer.rule?.displayName,).toBe('reject-after',);
      },
    },),
    it({
      name: 'lets the last matching non-precedence allow win',
      fn: async () => {
        /**
         Answer where two plain allows both match.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: 'allow-a',
              operator: regexpOperator({
                operand: 'process.path',
                data: '^/opt/',
                sensitive: true,
              },),
            },),
            allowRule({
              name: 'allow-b',
              operator: simpleOperator({
                operand: 'process.path',
                data: '/opt/z',
                sensitive: true,
              },),
            },),
          ],
          processPath: '/opt/z',
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('allow-b',);
      },
    },),
    it({
      name: 'lets a matching deny end the walk even with a later allow',
      fn: async () => {
        /**
         Answer where a deny sorts before a later allow.
         */
        const answer = await answerRules({
          rules: [
            denyRule({
              name: 'allow-a',
              operator: simpleOperator({
                operand: 'process.path',
                data: '/opt/deny',
                sensitive: true,
              },),
            },),
            allowRule({
              name: 'zz-allow-late',
              operator: simpleOperator({
                operand: 'process.path',
                data: '/opt/deny',
                sensitive: true,
              },),
            },),
          ],
          processPath: '/opt/deny',
        },);
        expect(answer.verdict,).toBe('deny',);
        expect(answer.rule?.displayName,).toBe('allow-a',);
      },
    },),
    it({
      name: 'ignores a disabled rule',
      fn: async () => {
        /**
         Answer where the only matching rule is disabled.
         */
        const answer = await answerRules({
          rules: [
            {
              ...rejectRule({
                name: 'reject-disabled',
                operator: simpleOperator({
                  operand: 'process.path',
                  data: '/opt/off',
                  sensitive: true,
                },),
              },),
              enabled: false,
            },
          ],
          processPath: '/opt/off',
        },);
        expect(answer.verdict,).toBe('ask',);
      },
    },),
    it({
      name: 'orders rules by their JSON name, not their file name',
      fn: async () => {
        await using fixture = await createRulesFixture();
        await writeFile(
          join(fixture.directory, 'a.json',),
          JSON.stringify({
            name: 'zzz-reject',
            action: 'reject',
            enabled: true,
            precedence: false,
            operator: simpleOperator({
              operand: 'process.path',
              data: '/opt/sorted',
              sensitive: true,
            },),
          },),
        );
        await writeFile(
          join(fixture.directory, 'b.json',),
          JSON.stringify({
            name: '000-allow',
            action: 'allow',
            enabled: true,
            precedence: true,
            operator: simpleOperator({
              operand: 'process.path',
              data: '/opt/sorted',
              sensitive: true,
            },),
          },),
        );
        /**
         Rule files read from the fixture directory.
         */
        const entries = await readRuleDirectory({ rulesDirectory: fixture.directory, },);
        /**
         Answer for the path both rules match.
         */
        const answer = answerSubject({
          ruleSet: buildRuleSet({ entries, },),
          subject: {
            ...DEFAULT_CONNECTION,
            processPath: '/opt/sorted',
          },
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('000-allow',);
      },
    },),
    it({
      name: 'answers allow for a path covered by the generated toolchain allowance',
      fn: async () => {
        await using fixture = await createRulesFixture();
        await withStandInSync({
          body: () => applyToolchainRules({
            rulesDirectory: fixture.directory,
            roots: ROOTS,
            now: NOW,
          },),
        },);
        /**
         Rule files read back from the applied allowance.
         */
        const entries = await readRuleDirectory({ rulesDirectory: fixture.directory, },);
        /**
         Answer for a path below the install roots.
         */
        const answer = answerSubject({
          ruleSet: buildRuleSet({ entries, },),
          subject: {
            ...DEFAULT_CONNECTION,
            processPath: COVERED_NODE,
          },
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('000-allow-monochromatic-toolchain-install-roots',);
        /**
         Answer for a path below no allowance.
         */
        const uncovered = answerSubject({
          ruleSet: buildRuleSet({ entries, },),
          subject: {
            ...DEFAULT_CONNECTION,
            processPath: '/var/home/tester/.local/share/mise/installs/zig/0.15.2/zig',
          },
        },);
        expect(uncovered.verdict,).toBe('ask',);
      },
    },),
    it({
      name: 'answers not known for an operand the question does not supply, never allow',
      fn: async () => {
        /**
         Answer where a precedence allow compares a source port.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: '000-allow-source-port',
              precedence: true,
              operator: simpleOperator({
                operand: 'source.port',
                data: '443',
                sensitive: false,
              },),
            },),
          ],
          processPath: '/usr/bin/curl',
        },);
        expect(answer.verdict,).toBe('not known',);
        expect(answer.reason,).toContain('source.port',);
      },
    },),
    it({
      name: 'answers not known for an operator type this command does not model',
      fn: async () => {
        /**
         Answer where the only rule uses an unmodelled lists operator.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: '000-allow-lists',
              precedence: true,
              operator: {
                operand: 'lists.domains',
                data: '/opt/made-up/domains.txt',
                type: 'lists',
                list: [],
                sensitive: false,
              },
            },),
          ],
          processPath: '/usr/bin/curl',
        },);
        expect(answer.verdict,).toBe('not known',);
        expect(answer.reason,).toContain('lists',);
      },
    },),
    it({
      name: 'skips a rule whose operator type the daemon cannot compile',
      fn: async () => {
        /**
         Answer where the only rule has an unknown operator type.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: '000-allow-complex',
              precedence: true,
              operator: {
                operand: 'process.path',
                data: '/usr/bin/curl',
                type: 'complex',
                list: [],
                sensitive: false,
              },
            },),
          ],
          processPath: '/usr/bin/curl',
        },);
        expect(answer.verdict,).toBe('ask',);
      },
    },),
    it({
      name: 'keeps a list with a definite false child as no match and an undecidable child as not known',
      fn: async () => {
        /**
         Path the path child names.
         */
        const path = '/usr/bin/python3';
        /**
         List operator whose path child matches and whose source port child is undecidable.
         */
        const uncertainList: FixtureRule = {
          operand: 'list',
          data: '',
          type: 'list',
          sensitive: false,
          list: [
            simpleOperator({
              operand: 'process.path',
              data: path,
              sensitive: true,
            },),
            simpleOperator({
              operand: 'source.port',
              data: '443',
              sensitive: false,
            },),
          ],
        };
        /**
         Answer where the undecidable child leaves the list undecidable.
         */
        const uncertain = await answerRules({
          rules: [
            allowRule({
              name: 'allow-uncertain-list',
              operator: uncertainList,
            },),
          ],
          processPath: path,
        },);
        expect(uncertain.verdict,).toBe('not known',);
        /**
         List operator whose path child definitely does not match.
         */
        const falseList: FixtureRule = {
          ...uncertainList,
          list: [
            simpleOperator({
              operand: 'process.path',
              data: '/usr/bin/other',
              sensitive: true,
            },),
            simpleOperator({
              operand: 'source.port',
              data: '443',
              sensitive: false,
            },),
          ],
        };
        /**
         Answer where the false child settles the list.
         */
        const definite = await answerRules({
          rules: [
            allowRule({
              name: 'allow-false-list',
              operator: falseList,
            },),
          ],
          processPath: path,
        },);
        expect(definite.verdict,).toBe('ask',);
      },
    },),
    it({
      name: 'matches a list only when both process path and command line match',
      fn: async () => {
        /**
         List operator matching the interpreter and its script command line.
         */
        const launcherList: FixtureRule = {
          operand: 'list',
          data: '',
          type: 'list',
          sensitive: false,
          list: [
            simpleOperator({
              operand: 'process.path',
              data: '/usr/bin/python3',
              sensitive: true,
            },),
            regexpOperator({
              operand: 'process.command',
              data: '^/usr/bin/python3 /usr/bin/torbrowser-launcher$',
              sensitive: true,
            },),
          ],
        };
        /**
         Answer with the matching command line.
         */
        const matched = await answerRules({
          rules: [
            allowRule({
              name: 'allow-torbrowser-launcher',
              operator: launcherList,
            },),
          ],
          processPath: '/usr/bin/python3',
          commandLine: '/usr/bin/python3 /usr/bin/torbrowser-launcher',
        },);
        expect(matched.verdict,).toBe('allow',);
        /**
         Answer where only the program path was given.
         */
        const unknown = await answerRules({
          rules: [
            allowRule({
              name: 'allow-torbrowser-launcher',
              operator: launcherList,
            },),
          ],
          processPath: '/usr/bin/python3',
        },);
        expect(unknown.verdict,).toBe('not known',);
        expect(unknown.reason,).toContain('process.command',);
      },
    },),
    it({
      name: 'compares case-insensitively when sensitive is false',
      fn: async () => {
        /**
         Answer for simple and regexp rules whose letter case differs.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: 'allow-case-fold',
              operator: simpleOperator({
                operand: 'process.path',
                data: '/USR/BIN/CURL',
                sensitive: false,
              },),
            },),
            allowRule({
              name: 'allow-case-regexp',
              operator: regexpOperator({
                operand: 'process.path',
                data: '^/USR/BIN/',
                sensitive: false,
              },),
            },),
          ],
          processPath: '/usr/bin/curl',
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('allow-case-regexp',);
        /**
         Answer where a case-sensitive rule must not match.
         */
        const caseSensitive = await answerRules({
          rules: [
            allowRule({
              name: 'allow-upper-only',
              operator: simpleOperator({
                operand: 'process.path',
                data: '/USR/BIN/CURL',
                sensitive: true,
              },),
            },),
          ],
          processPath: '/usr/bin/curl',
        },);
        expect(caseSensitive.verdict,).toBe('ask',);
      },
    },),
    it({
      name: 'matches every subject for the true operand',
      fn: async () => {
        /**
         Answer for a precedence allow with the true operand.
         */
        const answer = await answerRules({
          rules: [
            allowRule({
              name: '000-allow-everything',
              precedence: true,
              operator: {
                operand: 'true',
                data: '',
                type: 'simple',
                list: [],
                sensitive: false,
              },
            },),
          ],
          processPath: '/opt/anything',
        },);
        expect(answer.verdict,).toBe('allow',);
      },
    },),
    it({
      name: 'skips a malformed rule file as the daemon does',
      fn: async () => {
        await using fixture = await createRulesFixture();
        await writeFile(join(fixture.directory, 'broken.json',), '{',);
        await writeDaemonRule({
          directory: fixture.directory,
          rule: allowRule({
            name: 'allow-simple',
            operator: simpleOperator({
              operand: 'process.path',
              data: '/usr/bin/curl',
              sensitive: true,
            },),
          },),
        },);
        /**
         Rule files read from the fixture directory.
         */
        const entries = await readRuleDirectory({ rulesDirectory: fixture.directory, },);
        /**
         Answer for the path the valid rule names.
         */
        const answer = answerSubject({
          ruleSet: buildRuleSet({ entries, },),
          subject: {
            ...DEFAULT_CONNECTION,
            processPath: '/usr/bin/curl',
          },
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('allow-simple',);
      },
    },),
    it({
      name: 'answers not known when a rule file cannot be read',
      skip: process.getuid?.() === 0 ? 'root reads a mode 000 file' : false,
      fn: async () => {
        await using fixture = await createRulesFixture();
        /**
         Rule file the run cannot read.
         */
        const path = join(fixture.directory, 'unreadable.json',);
        await writeFile(path, '{}',);
        await chmod(path, 0o000,);
        /**
         Rule files read from the fixture directory.
         */
        const entries = await readRuleDirectory({ rulesDirectory: fixture.directory, },);
        /**
         Answer for any path while one rule file is unreadable.
         */
        const answer = answerSubject({
          ruleSet: buildRuleSet({ entries, },),
          subject: {
            ...DEFAULT_CONNECTION,
            processPath: '/usr/bin/curl',
          },
        },);
        expect(answer.verdict,).toBe('not known',);
        expect(answer.reason,).toContain('could not read',);
        expect(answer.reason,).toContain('as root',);
      },
    },),
  ],
},);

await describe({
  name: checkOpenSnitchRules.name,
  concurrency: 1,
  children: [
    it({
      name: 'answers a program path under the home directory and shows home as a tilde',
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-answer-home-', },);
        /**
         Rules directory for the fixture.
         */
        const rulesDirectory = join(root.path, 'rules',);
        await mkdir(rulesDirectory, { recursive: true, },);
        /**
         Executable file the answer describes.
         */
        const program = join(root.path, 'tool',);
        await writeFile(program, 'not a script\n', { mode: 0o700, },);
        /**
         Resolved program path the daemon would read.
         */
        const processPath = await realpath(program,);
        await writeDaemonRule({
          directory: rulesDirectory,
          rule: allowRule({
            name: 'allow-tool',
            operator: simpleOperator({
              operand: 'process.path',
              data: processPath,
              sensitive: true,
            },),
          },),
        },);
        /**
         Lines printed by the check.
         */
        const lines: string[] = [];
        /**
         Result of the check.
         */
        const result = await checkOpenSnitchRules({
          rulesDirectory,
          programs: [program,],
          commandLines: [],
          home: root.path,
          question: {
            userId: '1000',
            accountName: 'tester',
          },
          write: function collect(line,): void {
            lines.push(line,);
          },
        },);
        expect(result.allAllowed,).toBe(true,);
        expect(lines,).toHaveLength(2,);
        expect(lines[0],).toBe('question: tcp4 to 203.0.113.10:443 as uid 1000',);
        expect(lines[1],).toContain('allow\t~/tool\tallow-tool\t',);
        expect(lines[1],).not.toContain(processPath,);
      },
    },),
    it({
      name: 'answers a command line through the script interpreter and reports a missing rule as not allowed',
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-answer-command-', },);
        /**
         Rules directory for the fixture.
         */
        const rulesDirectory = join(root.path, 'rules',);
        await mkdir(rulesDirectory, { recursive: true, },);
        /**
         Stand-in interpreter executable, so the test needs no shell of the computer.
         */
        const interpreterPath = join(root.path, 'interpreter',);
        await writeFile(interpreterPath, 'stand-in interpreter the test never runs\n', { mode: 0o700, },);
        /**
         Script file with a direct interpreter shebang.
         */
        const script = join(root.path, 'script.sh',);
        await writeFile(script, `#!${interpreterPath}\necho hello\n`, { mode: 0o700, },);
        /**
         Interpreter path OpenSnitch reads from `/proc/<pid>/exe`.
         */
        const interpreter = await realpath(interpreterPath,);
        await writeDaemonRule({
          directory: rulesDirectory,
          rule: allowRule({
            name: 'allow-script',
            operator: {
              operand: 'list',
              data: '',
              type: 'list',
              sensitive: false,
              list: [
                simpleOperator({
                  operand: 'process.path',
                  data: interpreter,
                  sensitive: true,
                },),
                regexpOperator({
                  operand: 'process.command',
                  data: `^${regexpText({ text: interpreterPath, },)} ${regexpText({ text: script, },)} arg$`,
                  sensitive: true,
                },),
              ],
            },
          },),
        },);
        /**
         Lines printed by the check.
         */
        const lines: string[] = [];
        /**
         Result of checking the matching command line.
         */
        const allowed = await checkOpenSnitchRules({
          rulesDirectory,
          programs: [],
          commandLines: [`${script} arg`,],
          home: root.path,
          question: {
            userId: '1000',
            accountName: 'tester',
          },
          write: function collect(line,): void {
            lines.push(line,);
          },
        },);
        expect(allowed.allAllowed,).toBe(true,);
        expect(lines[0],).toBe('question: tcp4 to 203.0.113.10:443 as uid 1000',);
        expect(lines[1],).toContain('allow\t',);
        expect(lines[1],).toContain('~');
        /**
         Lines printed by the check with something no rule matches.
         */
        const noMatchLines: string[] = [];
        /**
         Result of checking a command line no rule matches.
         */
        const denied = await checkOpenSnitchRules({
          rulesDirectory,
          programs: [],
          commandLines: [`${script} other`,],
          home: root.path,
          question: {
            userId: '1000',
            accountName: 'tester',
          },
          write: function collect(line,): void {
            noMatchLines.push(line,);
          },
        },);
        expect(denied.allAllowed,).toBe(false,);
        expect(noMatchLines[1],).toContain('ask\t');
        expect(noMatchLines[1],).toContain('no rule matches',);
      },
    },),
  ],
},);
