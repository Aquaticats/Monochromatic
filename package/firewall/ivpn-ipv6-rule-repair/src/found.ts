// The five answers every other file needs about words: whether a value is there, what follows a flag, what
// one listing declares, whether two rules are the same rule, and whether a name is on the machine.
//
// A `Found` is this repository's way to say "a value, or nothing" without a nullish union: the caller
// narrows once on `found` and every later read is the value alone. It is written here rather than imported
// because the program the unit runs is one built file under `/etc`, where no workspace package resolves.

import {
  CHAIN_DECLARATION,
  RULE_APPEND,
} from './limit.ts';

/**
 A value that may be absent, narrowed once, so no type this program returns holds a nullish member.
 */
export type Found<T> = Readonly<{
  found: true;
  value: T;
}> | Readonly<{
  found: false;
}>;

/**
 The words one rule, one command or one output line is: a rule is the words a listing prints after
 `-A <chain>`, and a command is the words one program is started with.
 */
export type Rule = readonly string[];

/**
 One chain of one table: its name and its rules, in the listing's order.
 */
export type Chain = Readonly<{
  name: string;
  rules: readonly Rule[];
}>;

/**
 Wraps a value that is there.

 @param value - the value

 @returns the found branch carrying it

 @example
 ```ts
 found(3,).value; // 3
 ```
 */
export function found<T,>(value: T,): Found<T> {
  return {
    found: true,
    value,
  };
}

/**
 The absent branch, as one shared value.
 */
export const ABSENT: Found<never> = {
  found: false,
};

/**
 The word a rule holds after a flag, when it holds one.

 @param words - a rule's words

 @param flag - the flag whose value is wanted

 @returns the word after the flag, or the absence

 @example
 ```ts
 valueAfter({ words: ['-o', 'wlan0', '-j', 'ACCEPT'], flag: '-o', },); // wlan0
 ```
 */
export function valueAfter({
  words,
  flag,
}: Readonly<{
  words: Rule;
  flag: string;
}>): Found<string> {
  /**
   Where the flag stands, when the words hold it.
   */
  const index = words.indexOf(flag,);
  if (index === (-1)) return ABSENT;
  /**
   The word after it.
   */
  const value = words[index + 1];
  if (value === undefined) return ABSENT;
  return found(value,);
}

/**
 Whether an interface name is one of this machine's interfaces.

 @param interfaces - the names `/sys/class/net` holds

 @param name - the name a rule holds

 @returns whether the machine has an interface of that name

 @example
 ```ts
 hasInterface({ interfaces: ['lo', 'wlan0'], name: '1', },); // false
 ```
 */
export function hasInterface({
  interfaces,
  name,
}: Readonly<{
  interfaces: readonly string[];
  name: string;
}>): boolean {
  return interfaces.includes(name,);
}

/**
 Whether two rules are the same rule, as a listing prints them.

 @param left - one rule

 @param right - the other

 @returns whether they are the same words in the same order

 @example
 ```ts
 sameRule({ left: ['-o', 'lo', '-j', 'ACCEPT'], right: ['-o', 'lo', '-j', 'ACCEPT'], },); // true
 ```
 */
export function sameRule({
  left,
  right,
}: Readonly<{
  left: Rule;
  right: Rule;
}>): boolean {
  return left.join(' ',) === right.join(' ',);
}

/**
 Splits one listing of a whole table into the chains it declares and the rules of each.

 @param text - `ip6tables -S` or `iptables -S` output

 @returns the user chains, in the order the listing declares them

 @example
 ```ts
 chainsOf({ text: '-N IVPN_ST_OUTPUT\n-A IVPN_ST_OUTPUT -o lo -j ACCEPT\n', },);
 // [{ name: 'IVPN_ST_OUTPUT', rules: [['-o', 'lo', '-j', 'ACCEPT']] }]
 ```
 */
export function chainsOf({ text, }: Readonly<{ text: string }>): readonly Chain[] {
  /**
   The chain names, in the order the listing declares them.
   */
  const order: string[] = [];
  /**
   Each chain's rules, built as they are met.
   */
  const rules = new Map<string, Rule[]>();
  for (const line of text.split('\n',)) {
    /**
     One line's words, split on the spaces a listing puts between them.
     */
    const words = line.split(' ',);
    /**
     The line's first word, and the name that follows a chain declaration or a rule.
     */
    const [word, name] = words;
    if (name === undefined) continue;
    if (word === CHAIN_DECLARATION) {
      order.push(name,);
      rules.set(
        name,
        [],
      );
      continue;
    }
    if (word !== RULE_APPEND) continue;
    rules.get(name,)
      ?.push(words.slice(2,),);
  }
  return order.map(function withRules(name,) {
    return {
      name,
      rules: rules.get(name,) ?? [],
    };
  },);
}

/**
 The rules of one chain of a listing.

 @param chains - the chains a listing declared

 @param name - the chain's name

 @returns the chain, or the absence when the table does not declare it

 @example
 ```ts
 chainNamed({ chains: chainsOf({ text: '', },), name: 'IVPN_ST_INPUT', },); // { found: false }
 ```
 */
export function chainNamed({
  chains,
  name,
}: Readonly<{
  chains: readonly Chain[];
  name: string;
}>): Found<Chain> {
  /**
   The one chain of that name.
   */
  const chain = chains.find(function isNamed(candidate,) {
    return candidate.name === name;
  },);
  if (chain === undefined) return ABSENT;
  return found(chain,);
}

/**
 How many of a chain's rules are exactly this rule.

 @param rules - a chain's rules

 @param rule - the rule to count

 @returns the count

 @example
 ```ts
 countOf({ rules: [], rule: ['-o', 'lo', '-j', 'ACCEPT'], },); // 0
 ```
 */
export function countOf({
  rules,
  rule,
}: Readonly<{
  rules: readonly Rule[];
  rule: Rule;
}>): number {
  /**
   The rule as one text, so two rules compare in one step.
   */
  const wanted = rule.join(' ',);
  return rules.filter(function isSame(candidate,) {
    return candidate.join(' ',) === wanted;
  },)
    .length;
}
