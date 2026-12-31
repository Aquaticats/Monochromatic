// A firewall that answers the way the kernel's own programs answer, so the repair's code runs unchanged
// against chains a test can read, rewrite under it, and break on purpose.
//
// This is a stand-in: it implements the commands the repair runs (`-S`, `-R`, `-I`, `-D`) with the behaviour
// the container control proves against the real `ip6tables` (a delete removes the first rule whose words are
// the ones given, replace and insert count positions from one, a command naming a rule that is not there
// fails, and a client rebuild replaces whole chains). No claim about the kernel rests on this file; the
// claim rests on `control/repair-against-real-ip6tables.integration.test.ts`.

import type {
  Machine,
  Rule,
  RunResult,
} from '../dist/final/node/index.mjs';
import {
  chainsOfBuild,
  type ClientBuild,
} from './client-build-fixture.ts';

/**
 The first position of a chain, which `-I` and `-R` count from and a rule list indexes from zero.
 */
const FIRST_POSITION = 1;

/**
 A firewall a test can read and rewrite, answering the commands the repair runs.
 */
export type FakeFirewall = Readonly<{
  machine: Machine;
  lines: string[];
  commands: string[];
  setBuild: (build: ClientBuild,) => void;
  clearChains: () => void;
  setPolicyRules: (rules: readonly string[],) => void;
  policyRules: () => readonly string[];
  setDefaultRoute: (device: string,) => void;
  clearDefaultRoute: () => void;
  rebuildBefore: (
    needle: string,
    build: ClientBuild,
  ) => void;
  chainText: (key: string,) => readonly string[];
}>;

/**
 Answers one command with what it printed, or why it failed.

 @param ok - whether the command answered

 @param text - the output, or the failure

 @returns the answer
 */
function answer({
  ok,
  text,
}: Readonly<{
  ok: boolean;
  text: string;
}>): RunResult {
  return ok ? {
    ok: true,
    text,
  } : {
    ok: false,
    text: '',
    why: text,
  };
}

/**
 Stages the client's rebuild a test asked for, when this command is the one it waits for.
 
 @param line - the command about to run, as one text
 
 @param hooks - the rebuilds a test asked for, keyed by the command that sets each off
 
 @param load - writes one build's chains in place of the ones there
 */
function rebuildFor({
  line,
  hooks,
  load,
}: Readonly<{
  line: string;
  hooks: Map<string, ClientBuild>;
  load: (build: ClientBuild,) => void;
}>): Promise<void> {
  /**
   The command a test hung a rebuild on, when this is it.
   */
  const hook = [...hooks.keys(),].find(function matches(needle,) {
    return line.includes(needle,);
  },);
  if (hook === undefined) return Promise.resolve();
  /**
   The build that rebuild writes.
   */
  const rebuild = hooks.get(hook,);
  hooks.delete(hook,);
  if (rebuild !== undefined) load(rebuild,);
  return Promise.resolve();
}

/**
 Builds a firewall holding one build's chains, and the hooks a test breaks it with.

 @param build - the chains the client last wrote

 @param devices - the interfaces `/sys/class/net` holds

 @returns the firewall

 @example
 ```ts
 const firewall = fakeFirewall({ build: { device: 'wlan0', blocked: false, ipv4Blocked: false, }, devices: ['lo', 'wlan0'], },);
 ```
 */
export function fakeFirewall({
  build,
  devices,
}: Readonly<{
  build: ClientBuild;
  devices: readonly string[];
}>): FakeFirewall {
  /**
   Every chain, keyed as `<table>/<chain>`.
   */
  const chains = new Map<string, Rule[]>();
  /**
   The lines the repair wrote.
   */
  const lines: string[] = [];
  /**
   Every command the repair ran, in order.
   */
  const commands: string[] = [];
  /**
   The rebuilds a test asked for, each keyed by the command that sets it off.
   */
  const hooks = new Map<string, ClientBuild>();
  /**
   What `ip -6 route show default` prints, held in one object so a test can replace it.
   */
  const state = {
    routes: 'default via fe80::1 dev wlan0 proto ra metric 1024\n',
    rules: [
      '0:\tfrom all lookup local',
      '32764:\tfrom all lookup main suppress_prefixlength 0 proto 202',
      '32765:\tfrom all fwmark 0xca6c lookup ivpn-exclude-tbl',
      '32766:\tfrom all lookup main',
      '32767:\tfrom all lookup default',
    ],
  };

  /**
   Replaces every chain with the ones one build of the script leaves.

   @param written - what that build was given
   */
  function load(written: ClientBuild,): void {
    chains.clear();
    for (const [key, rules] of Object.entries(chainsOfBuild({ build: written, },),)) {
      chains.set(
        key,
        [...rules,],
      );
    }
  }

  /**
   One table as `-S` lists it: the chains it declares, then each chain's rules.

   @param table - the table's name

   @returns the listing, one line per declaration and one per rule
   */
  function listing({ table, }: Readonly<{ table: string }>): string {
    /**
     The key prefix of the table being listed.
     */
    const prefix = `${table}/`;
    /**
     That table's chain keys, in a stable order.
     */
    const keys = [...chains.keys(),]
      .filter(function inTable(key,) {
        return key.startsWith(prefix,);
      },)
      .toSorted(function byName(
        left,
        right,
      ) {
        return left < right ? -1 : 1;
      },);
    /**
     The `-N` lines.
     */
    const declared = keys.map(function declaration(key,) {
      return `-N ${key.slice(prefix.length,)}`;
    },);
    /**
     The `-A` lines.
     */
    const listed = keys.flatMap(function ruleOf(key,) {
      return (chains.get(key,) ?? []).map(function line(rule,) {
        return `-A ${key.slice(prefix.length,)} ${rule.join(' ',)}`;
      },);
    },);
    return [
      ...declared,
      ...listed,
      '',
    ].join('\n',);
  }

  /**
   Answers one command the way the kernel's own programs answer it.

   @param words - the program and its words

   @returns what it printed, or why it failed
   */
  async function run(words: Rule,): Promise<RunResult> {
    /**
     The command as one text, which the hooks and the test read.
     */
    const line = words.join(' ',);
    commands.push(line,);
    await rebuildFor({
      line,
      hooks,
      load,
    },);
    if (words[0] === '/usr/sbin/ip') {
      if (!words.includes('rule',)) {
        return answer({
          ok: true,
          text: state.routes,
        },);
      }
      /**
       The action after `rule`, which decides what `ip` would change or print.
       */
      const action = words[words.indexOf('rule',) + 1] ?? '';
      if (action === 'show') {
        return answer({
          ok: true,
          text: state.rules.length === 0 ? '' : `${state.rules.join('\n',)}\n`,
        },);
      }
      if (action === 'add') {
        /**
         The words after `add`, with `protocol` shown as `proto` the way `ip rule show` prints it.
         */
        const rest = words.slice(words.indexOf('add',) + 1,)
          .map(function shown(word,) {
            return word === 'protocol' ? 'proto' : word;
          },);
        /**
         The preference of every rule already listed, for the default insert position.
         */
        const existing = state.rules.map(function priorityOf(one,) {
          return Number(one.split(':',)[0] ?? '');
        },)
          .filter(function positive(one,) {
            return one > 0;
          },);
        /**
         The rule's preference: the explicit one, or one less than the lowest positive one,
         which is where the real `ip -6 rule add` placed rules in the control container.
         */
        const priority = rest[0] === 'pref'
          ? Number(rest[1],)
          : Math.min(32766, ...existing) - 1;
        /**
         The rule's words.
         */
        const text = (rest[0] === 'pref' ? rest.slice(2,) : rest).join(' ',);
        state.rules.push(`${String(priority,)}\t${text}`,);
        state.rules.sort(function byPriority(
          left,
          right,
        ) {
          return Number(left.split(':',)[0]) - Number(right.split(':',)[0]);
        },);
        return answer({
          ok: true,
          text: '',
        },);
      }
      if (action === 'del') {
        /**
         The words after `del`.
         */
        const rest = words.slice(words.indexOf('del',) + 1,);
        /**
         Where `pref` stands in those words.
         */
        const prefAt = rest.indexOf('pref',);
        if (prefAt === (-1)) return answer({
          ok: false,
          text: 'a preference is needed',
        },);
        /**
         The preference and rule text the delete selects.
         */
        const priority = Number(rest[prefAt + 1],);
        const text = [...rest.slice(
          0,
          prefAt,
        ), ...rest.slice(prefAt + 2,),]
          .map(function shown(word,) {
            return word === 'protocol' ? 'proto' : word;
          },)
          .join(' ',);
        /**
         Where that rule stands.
         */
        const index = state.rules.findIndex(function match(one,) {
          return (Number(one.split(':',)[0]) === priority)
            && (one.slice(one.indexOf(':',) + 1,)
              .trim()
              === text);
        },);
        if (index === (-1)) return answer({
          ok: false,
          text: 'RTNETLINK answers: No such file or directory',
        },);
        state.rules.splice(
          index,
          1,
        );
        return answer({
          ok: true,
          text: '',
        },);
      }
      return answer({
        ok: false,
        text: `the fake firewall does not answer ip rule ${action}`,
      },);
    }
    /**
     The table this command names, or filter when it names none.
     */
    const table = words[words.indexOf('-t',) + 1] ?? 'filter';
    /**
     The chain space this command reads: one per family, or the named table.
     */
    const key = words[0] === '/usr/sbin/iptables' ? 'ipv4' : table;
    /**
     The word that decides what this command does.
     */
    const command = words[words.indexOf('-t',) + 2] ?? '';
    if (command === '-S') {
      return answer({
        ok: true,
        text: listing({ table: key, },),
      },);
    }
    /**
     The chain it names, and the word after it.
     */
    const [chain, after] = words.slice(words.indexOf(command,) + FIRST_POSITION,);
    if (chain === undefined) return answer({
      ok: false,
      text: 'no chain named',
    },);
    /**
     That chain's rules, when the table declares it.
     */
    const rules = chains.get(`${key}/${chain}`,);
    if (rules === undefined) {
      return answer({
        ok: false,
        text: 'ip6tables: No chain/target/match by that name.',
      },);
    }
    /**
     The words after the chain's name.
     */
    const rest = words.slice(words.indexOf(chain,) + FIRST_POSITION,);
    if ((command === '-I') || (command === '-R')) {
      /**
       The position the command counts from one, when it takes one.
       */
      const position = Number(after,);
      if ((!Number.isInteger(position,)) || (position < FIRST_POSITION)) {
        return answer({
          ok: false,
          text: 'a position is needed',
        },);
      }
      if ((position > (rules.length
        + FIRST_POSITION)) || ((command === '-R') && (position > rules.length))) {
        return answer({
          ok: false,
          text: 'RULE_REPLACE failed: no such rule',
        },);
      }
      /**
       The position as a rule list indexes it.
       */
      const index = position - FIRST_POSITION;
      /**
       The rule the command carries.
       */
      const rule = rest.slice(FIRST_POSITION,);
      if (command === '-R') rules.splice(
        index,
        FIRST_POSITION,
        rule,
      );
      else rules.splice(
        index,
        0,
        rule,
      );
      return answer({
        ok: true,
        text: '',
      },);
    }
    if (command === '-D') {
      /**
       The rule as one text, as a listing would print it.
       */
      const wanted = rest.join(' ',);
      /**
       Where the first copy of it stands.
       */
      const index = rules.findIndex(function isSame(candidate,) {
        return candidate.join(' ',) === wanted;
      },);
      if (index === (-1)) {
        return answer({
          ok: false,
          text: 'Bad rule (does a matching rule exist in that chain?).',
        },);
      }
      rules.splice(
        index,
        FIRST_POSITION,
      );
      return answer({
        ok: true,
        text: '',
      },);
    }
    return answer({
      ok: false,
      text: `the fake firewall does not answer ${command}`,
    },);
  }

  load(build,);
  return {
    machine: {
      run,
      interfaces: function interfaces(): Promise<readonly string[]> {
        return Promise.resolve(devices,);
      },
      write: function write(line,): void {
        lines.push(line,);
      },
    },
    lines,
    commands,
    setBuild: load,
    clearChains: function clearChains(): void {
      chains.clear();
    },
    setPolicyRules: function setPolicyRules(rules,): void {
      state.rules = [...rules,];
    },
    policyRules: function policyRules(): readonly string[] {
      return [...state.rules,];
    },
    setDefaultRoute: function setDefaultRoute(device,): void {
      state.routes = `default via fe80::1 dev ${device} proto ra metric 1024\n`;
    },
    clearDefaultRoute: function clearDefaultRoute(): void {
      state.routes = '';
    },
    rebuildBefore: function rebuildBefore(
      needle,
      rebuild,
    ): void {
      hooks.set(
        needle,
        rebuild,
      );
    },
    chainText: function chainText(key,): readonly string[] {
      return (chains.get(key,) ?? []).map(function words(rule,) {
        return rule.join(' ',);
      },);
    },
  };
}

/**
 The lines one pass wrote at one level, without the tag, in the order it wrote them.

 @param lines - the lines a firewall collected

 @param level - the level to keep

 @returns the sentences at that level

 @example
 ```ts
 linesAt({ lines: firewall.lines, level: 'info', },);
 ```
 */
export function linesAt({
  lines,
  level,
}: Readonly<{
  lines: readonly string[];
  level: string;
}>): readonly string[] {
  /**
   The tag every line of one level carries.
   */
  const tag = `] ${level}: `;
  return lines.filter(function isLevel(line,) {
    return line.includes(tag,);
  },);
}
