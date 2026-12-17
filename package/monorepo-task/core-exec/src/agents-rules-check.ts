/**
 Checks the tagged rule blocks of `AGENTS.md`, the skills and the package docs against `TAG`, `RLM` and the reserved
 codes of the forbidden-strings appendixes.
 */

import {
  parseDocument,
} from './agents-rules-markdown.ts';
import {
  reservedCodesOf,
} from './agents-rules-reserved.ts';
import {
  collectRuleSources,
} from './agents-rules-sources.ts';
import {
  KNOWN_VIOLATIONS,
  MALFORMED_TOKEN_MAX_LENGTH,
  MALFORMED_TOKEN_MIN_LENGTH,
  RULE_CODE_LENGTH,
  RULE_GRAPHEMES_LIMIT,
  RULE_WORDS_LIMIT,
  type AppendixDocument,
  type KnownViolation,
  type RuleCheckResult,
  type RuleDefinition,
  type RuleDocument,
  type RuleLocation,
  type RuleViolation,
} from './agents-rules-types.ts';

export {
  reservedCodesOf,
} from './agents-rules-reserved.ts';
export {
  collectRuleSources,
} from './agents-rules-sources.ts';
export {
  countRuleBody,
} from './agents-rules-count.ts';
export {
  parseDocument,
} from './agents-rules-markdown.ts';
export {
  KNOWN_VIOLATIONS,
  RULE_GRAPHEMES_LIMIT,
  RULE_WORDS_LIMIT,
} from './agents-rules-types.ts';
export type {
  AppendixDocument,
  KnownViolation,
  RuleCheckResult,
  RuleDefinition,
  RuleDocument,
  RuleLocation,
  RuleViolation,
  RuleViolationKind,
} from './agents-rules-types.ts';

/**
 Whether one violation is recorded as known.

 @param violation - one violation without its known flag
 
 @param known - recorded known violations

 @returns whether this exact violation is known
 */
function isKnownViolation({
  violation,
  known,
}: {
  readonly violation: Omit<RuleViolation, 'known'>;
  readonly known: readonly KnownViolation[];
},): boolean {
  /**
   File paths of a duplicate violation's locations, sorted by path.
   */
  const files = violation.locations
    ?.map(function pathOf(location,) {
      return location.file;
    },)
    .toSorted(function byText(
      left,
      right,
    ) {
      return left < right ? (-1) : 1;
    },);
  return known.some(function matches(entry,) {
    if ((entry.kind !== violation.kind) || (entry.code !== violation.code)) return false;
    if (entry.files !== undefined) {
      if ((files === undefined) || (entry.files
        .length
        !== files.length)) return false;
      /**
       Known file paths sorted by path.
       */
      const expected = [...entry.files,].toSorted(function byText(
        left,
        right,
      ) {
        return left < right ? (-1) : 1;
      },);
      return expected.every(function sameFile(
        file,
        index,
      ) {
        return file === files[index];
      },);
    }
    return entry.file === violation.file;
  },);
}

/**
 Checks the tagged rule blocks of the given documents.

 @param files - rule documents to read
 
 @param appendices - forbidden-strings appendixes
 
 @param known - violations recorded as known

 @returns the rules, all violations and the new and known subsets

 @example
 ```ts
 const result = checkAgentsRules({ files: [{ path: 'AGENTS.md', text: 'TST:\nbody\n' }] });
 ```
 */
export function checkAgentsRules({
  files,
  appendices = [],
  known = KNOWN_VIOLATIONS,
}: {
  readonly files: readonly RuleDocument[];
  readonly appendices?: readonly AppendixDocument[];
  readonly known?: readonly KnownViolation[];
},): RuleCheckResult {
  /**
   Every rule block found.
   */
  const rules: RuleDefinition[] = [];
  /**
   Violations before their known flag is applied.
   */
  const rawViolations: Omit<RuleViolation, 'known'>[] = [];
  /**
   Codes the appendixes reserve or reject.
   */
  const reserved = reservedCodesOf({ appendices, },);
  for (const document of files) {
    /**
     Rules and malformed candidates parsed from this document.
     */
    const parsed = parseDocument({ document, },);
    rules.push(...parsed.rules,);
    /**
     Whether this document can define rules and be checked for malformed headers.
     */
    const isRuleBearing = (parsed.rules
      .length
      > 0)
      || (document.path === 'AGENTS.md')
      || document.path
        .startsWith('.agents/skills/',);
    if (!isRuleBearing) continue;
    for (const candidate of parsed.malformed) {
      /**
       Shortest token length this document treats as a rule-header candidate.
       */
      const minLength = document.path === 'AGENTS.md' ? 1 : MALFORMED_TOKEN_MIN_LENGTH;
      if (candidate.token
        .length
        > MALFORMED_TOKEN_MAX_LENGTH) continue;
      if (candidate.token
        .length
        < minLength) continue;
      rawViolations.push({
        kind: 'malformed-code',
        code: candidate.token,
        file: document.path,
        line: candidate.line,
        message: `${document.path}:${String(candidate.line,)}: ${candidate.detail}`,
      },);
    }
  }
  /**
   Rule definitions grouped by code.
   */
  const byCode = new Map<string, RuleDefinition[]>();
  for (const rule of rules) {
    /**
     Definitions already seen for this code.
     */
    const existing = byCode.get(rule.code,);
    if (existing === undefined) byCode.set(
      rule.code,
      [rule,],
    );
    else existing.push(rule,);
  }
  for (const [code, definitions,] of byCode) {
    /**
     First definition of the duplicated code.
     */
    const [first] = definitions;
    if ((definitions.length <= 1) || (first === undefined)) continue;
    /**
     Every place the code is defined.
     */
    const locations: readonly RuleLocation[] = definitions.map(function locationOf(rule,): RuleLocation {
      return {
        file: rule.file,
        line: rule.line,
      };
    },);
    rawViolations.push({
      kind: 'duplicate-code',
      code,
      file: first.file,
      line: first.line,
      message: `rule code ${code} is defined ${String(definitions.length,)} times: ${
         locations.map(function placeOf(location,) {
          return `${location.file}:${String(location.line,)}`;
        },)
           .join(', ',)}`,
      locations,
    },);
  }
  for (const rule of rules) {
    if (reserved.shortcodes
      .has(rule.code,)) {
      /**
       Appendix section that reserves this code.
       */
      const where = reserved.shortcodes
        .get(rule.code,)
        ?? '';
      rawViolations.push({
        kind: 'reserved-code',
        code: rule.code,
        file: rule.file,
        line: rule.line,
        message: `${rule.file}:${String(rule.line,)}: rule code ${rule.code} is reserved (${where})`,
      },);
    }
    /**
     Two-character prefix of this rule code.
     */
    const prefix = rule.code
      .slice(
      0,
      2,
      );
    /**
     Appendix section that reserves this prefix family, when one does.
     */
    const family = reserved.familyPrefixes
      .get(prefix,);
    /**
     Third character of this rule code.
     */
    const third = rule.code
      .slice(
      RULE_CODE_LENGTH - 1,
      RULE_CODE_LENGTH,
      );
    if (
      (family !== undefined)
        && (third !== undefined)
        && (third >= '0')
        && (third <= '9')
    ) {
      rawViolations.push({
        kind: 'reserved-code',
        code: rule.code,
        file: rule.file,
        line: rule.line,
        message: `${rule.file}:${String(rule.line,)}: rule code ${rule.code} is in a reserved family (${family})`,
      },);
    }
    if (rule.words > RULE_WORDS_LIMIT) {
      rawViolations.push({
        kind: 'over-word-limit',
        code: rule.code,
        file: rule.file,
        line: rule.line,
        message: `${rule.file}:${String(rule.line,)}: ${rule.code} has ${String(rule.words,)} words, `
          + `over the ${String(RULE_WORDS_LIMIT,)}-word limit (RLM)`,
      },);
    }
    if (rule.graphemes > RULE_GRAPHEMES_LIMIT) {
      rawViolations.push({
        kind: 'over-grapheme-limit',
        code: rule.code,
        file: rule.file,
        line: rule.line,
        message: `${rule.file}:${String(rule.line,)}: ${rule.code} has ${String(rule.graphemes,)} grapheme clusters, `
          + `over the ${String(RULE_GRAPHEMES_LIMIT,)}-cluster limit (RLM)`,
      },);
    }
  }
  /**
   Violations with their known flag applied.
   */
  const violations: RuleViolation[] = rawViolations.map(function withKnown(violation,) {
    return {
      ...violation,
      known: isKnownViolation({
        violation,
        known,
      },),
    };
  },);
  return {
    rules,
    violations,
    newViolations: violations.filter(function isNew(violation,) {
      return !violation.known;
    },),
    knownViolations: violations.filter(function isOld(violation,) {
      return violation.known;
    },),
  };
}
