// A stand-in for the `ip -6 rule` commands the repair runs, keeping a mutable rule list in the shape
// `ip -6 rule show` prints. It is a stand-in: the control in `control/` proves the real `ip` behaviour.

import {
  ABSENT,
  found,
  type Found,
  type Rule,
  type RunResult,
} from '../dist/final/node/index.mjs';

/**
 The rule list a stand-in firewall keeps, in the shape `ip -6 rule show` prints.
 */
export type FakePolicyRuleList = {
  rules: string[];
};

/**
 The preference `ip` starts from when a rule is added with no explicit preference.
 */
const LAST_KERNEL_PREFERENCE = 32_766;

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
 The preference of one rule line.

 @param line - one line of a rule listing

 @returns its preference number
 */
function priorityOf(line: string,): number {
  return Number(line.split(':',)[0] ?? '',);
}

/**
 The words of one rule line after its preference.

 @param line - one line of a rule listing

 @returns its words as one text
 */
function textOf(line: string,): string {
  return line.slice(line.indexOf(':',) + 1,)
    .trim();
}

/**
 Replaces `protocol` with `proto` the way `ip rule show` prints the tag.

 @param words - one rule's words

 @returns the words as a listing prints them

 @example
 ```ts
 shownWords({
   words: ['lookup', 'main', 'protocol', '202'],
 },); // ['lookup', 'main', 'proto', '202']
 ```
 */
function shownWords({ words, }: Readonly<{ words: readonly string[] }>): string[] {
  return words.map(function shown(word,) {
    return word === 'protocol' ? 'proto' : word;
  },);
}

/**
 Answers one `ip -6 rule` command that adds, deletes or lists rules, or answers nothing when the command
 is not a rule command.

 @param words - the program and its words

 @param state - the rule list the stand-in keeps

 @returns the answer, or the absence when the command is not an `ip -6 rule` command

 @example
 ```ts
 runIpRuleCommand({ words: [IP, '-6', 'rule', 'show'], state },);
 ```
 */
export function runIpRuleCommand({
  words,
  state,
}: Readonly<{
  words: Rule;
  state: FakePolicyRuleList;
}>): Found<RunResult> {
  if (!words.includes('rule',)) return ABSENT;
  /**
   The action after `rule`, which decides what `ip` would change or print.
   */
  const action = words[words.indexOf('rule',) + 1] ?? '';
  if (action === 'show') {
    return found(answer({
      ok: true,
      text: state.rules
        .length
        === 0 ? '' : `${state.rules
          .join('\n',)}\n`,
    },),);
  }
  if (action === 'add') {
    /**
     The words after `add`, with the protocol tag printed as `proto`.
     */
    const rest = shownWords({
      words: words.slice(
        words.indexOf('add',) + 1,
      ),
    },);
    /**
     The preference of every rule already listed, for the default insert position.
     */
    const existing = state.rules
      .map(function existingPriority(one,) {
        return priorityOf(one,);
      },)
      .filter(function positive(one,) {
        return one > 0;
      },);
    /**
     The rule's preference: the explicit one, or one less than the lowest positive one, which is where
     the real `ip -6 rule add` placed rules in the control container.
     */
    const priority = rest[0] === 'pref'
      ? Number(rest[1],)
      : Math.min(
        LAST_KERNEL_PREFERENCE,
        ...existing,
      ) - 1;
    /**
     The rule's words.
     */
    const text = (rest[0] === 'pref' ? rest.slice(2,) : rest).join(' ',);
    state.rules
      .push(`${String(priority,)}:\t${text}`,);
    state.rules
      .sort(function byPriority(
        left,
        right,
      ) {
        return priorityOf(left,) - priorityOf(right,);
      },);
    return found(answer({
      ok: true,
      text: '',
    },),);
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
    if (prefAt === (-1)) return found(answer({
      ok: false,
      text: 'a preference is needed',
    },),);
    /**
     The preference the delete selects.
     */
    const priority = Number(rest[prefAt + 1],);
    /**
     The rule's words the delete selects.
     */
    const text = shownWords({
      words: [
        ...rest.slice(
          0,
          prefAt,
        ),
        ...rest.slice(prefAt + 2,),
      ],
    },)
      .join(' ',);
    /**
     Where that rule stands.
     */
    const index = state.rules
      .findIndex(function match(one,) {
        return (priorityOf(one,) === priority) && (textOf(one,) === text);
      },);
    if (index === (-1)) return found(answer({
      ok: false,
      text: 'RTNETLINK answers: No such file or directory',
    },),);
    state.rules
      .splice(
      index,
      1,
      );
    return found(answer({
      ok: true,
      text: '',
    },),);
  }
  return found(answer({
    ok: false,
    text: `the fake firewall does not answer ip rule ${action}`,
  },),);
}
