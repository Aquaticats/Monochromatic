import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  parseNetworkAliases,
  readNetworkAliases,
} from '../dist/final/node/opensnitch-network-aliases.mjs';
import {
  buildConnectionQuestion,
  connectionSubjectFields,
  type QuestionOptions,
} from '../dist/final/node/opensnitch-question.mjs';
import {
  answerSubject,
  buildRuleSet,
  type RuleAnswer,
} from '../dist/final/node/opensnitch-rule-answer.mjs';
import { readRuleDirectory, } from '../dist/final/node/opensnitch-toolchain-rules.mjs';
import {
  createRulesFixture,
  createScratch,
  type FixtureRule,
  writeDaemonRule,
} from './fixture.toolchain-rules.ts';

/**
 Rule fixture with the name the daemon keys it by.
 */
type NamedRule = FixtureRule & { readonly name: string; };

/**
 Made-up connection asking as uid 1000 with account name tester.
 */
const TEST_QUESTION: QuestionOptions = {
  userId: '1000',
  accountName: 'tester',
};

/**
 Built-in default public address the default question uses.
 */
const PUBLIC_ADDRESS = '203.0.113.10';

/**
 Builds a simple operator comparing one operand literally.

 @param operand - Operand name such as `dest.port`.

 @param data - Compare text.

 @param sensitive - Whether case matters.

 @returns Operator object.

 @example
 ```ts
 simple({ operand: 'dest.port', data: '443', sensitive: false });
 ```
 */
function simple(
  {
    operand,
    data,
    sensitive = false,
  }: {
    readonly operand: string;
    readonly data: string;
    readonly sensitive?: boolean;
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
 Builds a rule fixture with the chosen action.

 @param name - Rule name and file stem.

 @param action - Action text.

 @param operator - Operator object.

 @param precedence - Whether a match ends the walk.

 @returns Named rule fixture.

 @example
 ```ts
 rule({ name: '000-allow', action: 'allow', operator: simple({ operand: 'true', data: '' }) });
 ```
 */
function rule(
  {
    name,
    action,
    operator,
    precedence = false,
  }: {
    readonly name: string;
    readonly action: string;
    readonly operator: FixtureRule;
    readonly precedence?: boolean;
  },
): NamedRule {
  return {
    name,
    action,
    enabled: true,
    precedence,
    operator,
  };
}

/**
 Answers one target against rules in a fresh directory.

 @param rules - Rules written to the directory.

 @param target - Process path and optional command line.

 @param question - Question words; defaults to the built-in connection.

 @param networkAliases - Alias table for network operators.

 @returns What the walk answers.

 @example
 ```ts
 await answerRules({ rules: [], target: { processPath: '/usr/bin/curl' } });
 ```
 */
async function answerRules(
  {
    rules,
    target,
    question = {},
    networkAliases,
  }: {
    readonly rules: readonly NamedRule[];
    readonly target: {
      readonly processPath: string;
      readonly commandLine?: string;
    };
    readonly question?: QuestionOptions;
    readonly networkAliases?: ReturnType<typeof parseNetworkAliases>;
  },
): Promise<RuleAnswer> {
  await using fixture = await createRulesFixture();
  await Promise.all(rules.map(function writeOne(entry,): Promise<string> {
    return writeDaemonRule({
      directory: fixture.directory,
      rule: entry,
    },);
  },),);
  /**
   Rule files read from the fixture directory.
   */
  const entries = await readRuleDirectory({ rulesDirectory: fixture.directory, },);
  /**
   Effective connection question.
   */
  const connection = buildConnectionQuestion({
    options: {
      ...TEST_QUESTION,
      ...question,
    },
  },);
  return answerSubject({
    ruleSet: buildRuleSet({
      entries,
      ...(networkAliases === undefined ? {} : { networkAliases, }),
    },),
    subject: {
      ...connectionSubjectFields({ question: connection, },),
      processPath: target.processPath,
      ...(target.commandLine === undefined ? {} : { commandLine: target.commandLine, }),
    },
  },);
}

/**
 Builds one subject for the made-up fixture rules from a program path and question words.

 @param processPath - Program path to answer.

 @param options - Question words beyond the test account.

 @returns Subject with the connection fields and command line the CLI would build.

 @example
 ```ts
 fixtureSubject({ processPath: '/usr/bin/curl', options: { port: 8443 } });
 ```
 */
function fixtureSubject(
  {
    processPath,
    options = {},
  }: {
    readonly processPath: string;
    readonly options?: QuestionOptions;
  },
) {
  /**
   Effective question.
   */
  const question = buildConnectionQuestion({
    options: {
      ...TEST_QUESTION,
      ...options,
    },
  },);
  return {
    ...connectionSubjectFields({ question, },),
    processPath,
    commandLine: processPath,
  };
}

await describe({
  name: 'OpenSnitch destination, protocol and account conditions',
  concurrency: 1,
  children: [
    it({
      name: 'answers allow from a localhost network rule for every program at the loopback address',
      fn: async () => {
        /**
         Answer for curl at the loopback address.
         */
        const answer = await answerRules({
          rules: [
            rule({
              name: '000-allow-localhost',
              action: 'allow',
              precedence: true,
              operator: {
                operand: 'dest.network',
                data: '127.0.0.0/8',
                type: 'network',
                list: [],
                sensitive: false,
              },
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
          question: { address: '127.0.0.1', },
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('000-allow-localhost',);
      },
    },),
    it({
      name: 'does not match the localhost rule at the default public address',
      fn: async () => {
        /**
         Answer for curl at the default public address.
         */
        const answer = await answerRules({
          rules: [
            rule({
              name: '000-allow-localhost',
              action: 'allow',
              precedence: true,
              operator: {
                operand: 'dest.network',
                data: '127.0.0.0/8',
                type: 'network',
                list: [],
                sensitive: false,
              },
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
        },);
        expect(answer.verdict,).toBe('ask',);
      },
    },),
    it({
      name: 'matches a network alias loaded as the daemon loads it',
      fn: async () => {
        /**
         Alias table with the LAN name the daemon's alias file uses.
         */
        const aliases = parseNetworkAliases({
          text: JSON.stringify({
            LAN: ['127.0.0.0/8', '10.0.0.0/8',],
            BROKEN: ['not-a-cidr',],
          },),
        },);
        expect(aliases.get('LAN',),).toHaveLength(2,);
        expect(aliases.get('BROKEN',),).toEqual([],);
        expect(parseNetworkAliases({ text: 'not json', },).size,).toBe(0,);
        expect(parseNetworkAliases({ text: '{"A": "127.0.0.0/8"}', },).size,).toBe(0,);
        /**
         Answer for curl at a LAN address through the alias.
         */
        const answer = await answerRules({
          rules: [
            rule({
              name: '000-allow-lan',
              action: 'allow',
              precedence: true,
              operator: {
                operand: 'dest.network',
                data: 'LAN',
                type: 'network',
                list: [],
                sensitive: false,
              },
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
          question: { address: '10.20.30.40', },
          networkAliases: aliases,
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('000-allow-lan',);
      },
    },),
    it({
      name: 'skips a network rule whose data is neither an alias nor a CIDR',
      fn: async () => {
        /**
         Answer where the alias name has no alias table entry.
         */
        const answer = await answerRules({
          rules: [
            rule({
              name: '000-allow-missing-alias',
              action: 'allow',
              precedence: true,
              operator: {
                operand: 'dest.network',
                data: 'LAN',
                type: 'network',
                list: [],
                sensitive: false,
              },
            },),
            rule({
              name: 'allow-curl',
              action: 'allow',
              operator: simple({
                operand: 'process.path',
                data: '/usr/bin/curl',
                sensitive: true,
              },),
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('allow-curl',);
        expect((await readNetworkAliases({ path: '/nonexistent/made-up-aliases.json', },)).size,)
          .toBe(0,);
      },
    },),
    it({
      name: 'evaluates destination address, host and port conditions',
      fn: async () => {
        /**
         Answer for a rule naming the default public port.
         */
        const port = await answerRules({
          rules: [
            rule({
              name: '000-allow-443',
              action: 'allow',
              precedence: true,
              operator: simple({
                operand: 'dest.port',
                data: '443',
              },),
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
        },);
        expect(port.verdict,).toBe('allow',);
        /**
         Answer at another port where the rule does not match.
         */
        const otherPort = await answerRules({
          rules: [
            rule({
              name: '000-allow-443',
              action: 'allow',
              precedence: true,
              operator: simple({
                operand: 'dest.port',
                data: '443',
              },),
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
          question: { port: 8_443, },
        },);
        expect(otherPort.verdict,).toBe('ask',);
        /**
         Answer for a destination address rule.
         */
        const address = await answerRules({
          rules: [
            rule({
              name: '000-allow-ip',
              action: 'allow',
              precedence: true,
              operator: simple({
                operand: 'dest.ip',
                data: '2001:db8::1',
                sensitive: true,
              },),
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
          question: { address: '2001:0db8::1', },
        },);
        expect(address.verdict,).toBe('allow',);
        /**
         Empty dest.host matches a bare IP destination.
         */
        const emptyHost = await answerRules({
          rules: [
            rule({
              name: '000-allow-bare-ip',
              action: 'allow',
              precedence: true,
              operator: simple({
                operand: 'dest.host',
                data: '',
                sensitive: true,
              },),
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
        },);
        expect(emptyHost.verdict,).toBe('allow',);
        /**
         Named host matches dest.host and leaves the address unresolved.
         */
        const namedHost = await answerRules({
          rules: [
            rule({
              name: '000-allow-host',
              action: 'allow',
              precedence: true,
              operator: simple({
                operand: 'dest.host',
                data: 'example.test',
              },),
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
          question: { host: 'example.test', },
        },);
        expect(namedHost.verdict,).toBe('allow',);
      },
    },),
    it({
      name: 'evaluates protocol for the address family and leaves it unknown for a host only',
      fn: async () => {
        /**
         IPv4 protocol rule.
         */
        const protocolRule = rule({
          name: '000-allow-tcp4',
          action: 'allow',
          precedence: true,
          operator: simple({
            operand: 'protocol',
            data: 'tcp4',
            sensitive: true,
          },),
        },);
        expect(
          (await answerRules({
            rules: [protocolRule,],
            target: { processPath: '/usr/bin/curl', },
          },)).verdict,
        ).toBe('allow',);
        expect(
          (await answerRules({
            rules: [protocolRule,],
            target: { processPath: '/usr/bin/curl', },
            question: { address: '2001:db8::1', },
          },)).verdict,
        ).toBe('ask',);
        /**
         Host-only question leaves tcp4 and tcp6 possible, so a tcp4 rule is not known.
         */
        expect(
          (await answerRules({
            rules: [
              protocolRule,
              rule({
                name: 'deny-rest',
                action: 'deny',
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
            target: { processPath: '/usr/bin/curl', },
            question: { host: 'example.test', },
          },)).verdict,
        ).toBe('not known',);
        /**
         Regexp matching both possible protocols still matches.
         */
        expect(
          (await answerRules({
            rules: [
              rule({
                name: '000-allow-inet',
                action: 'allow',
                precedence: true,
                operator: {
                  operand: 'protocol',
                  data: '^tcp[46]$',
                  type: 'regexp',
                  list: [],
                  sensitive: true,
                },
              },),
            ],
            target: { processPath: '/usr/bin/curl', },
            question: { host: 'example.test', },
          },)).verdict,
        ).toBe('allow',);
      },
    },),
    it({
      name: 'evaluates the asking account on user.id and user.name',
      fn: async () => {
        /**
         Rule by numeric uid.
         */
        const byId = await answerRules({
          rules: [
            rule({
              name: '000-allow-uid',
              action: 'allow',
              precedence: true,
              operator: simple({
                operand: 'user.id',
                data: '1000',
              },),
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
        },);
        expect(byId.verdict,).toBe('allow',);
        expect(
          (await answerRules({
            rules: [
              rule({
                name: '000-allow-uid',
                action: 'allow',
                precedence: true,
                operator: simple({
                  operand: 'user.id',
                  data: '1000',
                },),
              },),
            ],
            target: { processPath: '/usr/bin/curl', },
            question: { userId: '0', accountName: 'root', },
          },)).verdict,
        ).toBe('ask',);
        /**
         Simple user.name rule names the account.
         */
        const byName = await answerRules({
          rules: [
            rule({
              name: '000-allow-name',
              action: 'allow',
              precedence: true,
              operator: simple({
                operand: 'user.name',
                data: 'tester',
                sensitive: true,
              },),
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
        },);
        expect(byName.verdict,).toBe('allow',);
        expect(
          (await answerRules({
            rules: [
              rule({
                name: '000-allow-name',
                action: 'allow',
                precedence: true,
                operator: simple({
                  operand: 'user.name',
                  data: 'other',
                  sensitive: true,
                },),
              },),
            ],
            target: { processPath: '/usr/bin/curl', },
          },)).verdict,
        ).toBe('ask',);
        /**
         Regexp user.name compares the uid string as Operator.Match does.
         */
        expect(
          (await answerRules({
            rules: [
              rule({
                name: '000-allow-uid-regexp',
                action: 'allow',
                precedence: true,
                operator: {
                  operand: 'user.name',
                  data: String.raw`^10\d\d$`,
                  type: 'regexp',
                  list: [],
                  sensitive: true,
                },
              },),
            ],
            target: { processPath: '/usr/bin/curl', },
          },)).verdict,
        ).toBe('allow',);
      },
    },),
    it({
      name: 'ignores an uncertain condition when every branch gives the same answer',
      fn: async () => {
        /**
         Answer where a host-only question leaves a source.port rule unknown before a definite allow.
         */
        const answer = await answerRules({
          rules: [
            rule({
              name: 'maybe-allow',
              action: 'allow',
              operator: simple({
                operand: 'source.port',
                data: '1234',
              },),
            },),
            rule({
              name: '000-allow-all',
              action: 'allow',
              precedence: true,
              operator: simple({
                operand: 'process.path',
                data: '/usr/bin/curl',
                sensitive: true,
              },),
            },),
          ],
          target: { processPath: '/usr/bin/curl', },
        },);
        expect(answer.verdict,).toBe('allow',);
        expect(answer.rule?.displayName,).toBe('000-allow-all',);
      },
    },),
    it({
      name: 'answers not known when an uncertain condition could change the answer',
      fn: async () => {
        /**
         Answer where a host-only question leaves dest.ip unknown before a deny.
         */
        const answer = await answerRules({
          rules: [
            rule({
              name: '000-allow-address',
              action: 'allow',
              precedence: true,
              operator: simple({
                operand: 'dest.ip',
                data: PUBLIC_ADDRESS,
                sensitive: true,
              },),
            },),
            rule({
              name: 'deny-rest',
              action: 'deny',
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
          target: { processPath: '/usr/bin/curl', },
          question: { host: 'example.test', },
        },);
        expect(answer.verdict,).toBe('not known',);
        expect(answer.rule?.displayName,).toBe('000-allow-address',);
        expect(answer.reason,).toContain('dest.ip',);
        expect(answer.reason,).toContain('possible answers: deny, allow',);
      },
    },),
    it({
      name: 'answers the made-up 207-rule-shaped fixture folder',
      fn: async () => {
        /**
         Path of the made-up fixture rules folder.
         */
        const rulesDirectory = new URL(
          '../fixtures/opensnitch-rules-made-up',
          import.meta.url,
        ).pathname;
        /**
         Rule files read from the fixture folder.
         */
        const entries = await readRuleDirectory({ rulesDirectory, },);
        /**
         Rule set built from the fixture folder.
         */
        const ruleSet = buildRuleSet({ entries, },);
        expect(ruleSet.rules,).toHaveLength(10,);
        expect(answerSubject({
          ruleSet,
          subject: fixtureSubject({
            processPath: '/usr/bin/curl',
            options: { address: '127.0.0.1', },
          },),
        },).rule?.displayName,).toBe('000-allow-localhost',);
        expect(answerSubject({
          ruleSet,
          subject: fixtureSubject({ processPath: '/usr/bin/curl', },),
        },).verdict,).toBe('ask',);
        expect(answerSubject({
          ruleSet,
          subject: fixtureSubject({ processPath: '/usr/bin/true', },),
        },).rule?.displayName,).toBe('allow-simple-true',);
        expect(answerSubject({
          ruleSet,
          subject: fixtureSubject({
            processPath: '/usr/bin/true',
            options: { host: 'example.test', },
          },),
        },).verdict,).toBe('allow',);
        expect(answerSubject({
          ruleSet,
          subject: fixtureSubject({
            processPath: '/opt/made-up/first-match/tool',
          },),
        },).rule?.displayName,).toBe('000-allow-precedence-path',);
        expect(answerSubject({
          ruleSet,
          subject: fixtureSubject({
            processPath: '/usr/bin/curl',
            options: { port: 8_443, },
          },),
        },).rule?.displayName,).toBe('allow-port-8443',);
        expect(answerSubject({
          ruleSet,
          subject: fixtureSubject({
            processPath: '/usr/bin/curl',
            options: { port: 25, },
          },),
        },).verdict,).toBe('deny',);
        expect(answerSubject({
          ruleSet,
          subject: fixtureSubject({
            processPath: '/usr/bin/curl',
            options: { port: 23, },
          },),
        },).verdict,).toBe('reject',);
        expect(answerSubject({
          ruleSet,
          subject: fixtureSubject({
            processPath: '/usr/bin/curl',
            options: { address: '198.51.100.7', },
          },),
        },).rule?.displayName,).toBe('allow-dest-ip',);
        /**
         Command line fixture needs its matching command line.
         */
        const commandQuestion = buildConnectionQuestion({
          options: TEST_QUESTION,
        },);
        expect(answerSubject({
          ruleSet,
          subject: {
            ...connectionSubjectFields({ question: commandQuestion, },),
            processPath: '/usr/bin/true',
            commandLine: '/usr/bin/true made-up-arg',
          },
        },).rule?.displayName,).toBe('allow-simple-true',);
      },
    },),
    it({
      name: 'reads a network alias file from disk and ignores its malformed entries',
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-aliases-file-', },);
        /**
         Directory holding the alias file.
         */
        const directory = join(root.path, 'aliases',);
        await mkdir(directory, { recursive: true, },);
        /**
         Alias file with one good and one bad network.
         */
        const path = join(directory, 'network_aliases.json',);
        await writeFile(path, JSON.stringify({
          LAN: ['127.0.0.0/8', 'bad',],
        },),);
        /**
         Aliases loaded from the file.
         */
        const loaded = await readNetworkAliases({ path, },);
        expect(loaded.get('LAN',),).toHaveLength(1,);
      },
    },),
  ],
},);
