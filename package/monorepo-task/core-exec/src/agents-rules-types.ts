/**
 Shared constants, types and the known violations of the AGENTS.md rule checker.
 */

/**
 Maximum words a tagged rule may hold, inclusive.
 */
export const RULE_WORDS_LIMIT = 50;

/**
 Maximum Unicode extended grapheme clusters a tagged rule may hold, inclusive.
 */
export const RULE_GRAPHEMES_LIMIT = 200;

/**
 Number of characters in a rule code.
 */
export const RULE_CODE_LENGTH = 3;

/**
 The separator between a rule code and its body.
 */
export const RULE_CODE_SEPARATOR = ':';

/**
 How many characters `(?:` holds before an alternation token.
 */
export const ALTERNATION_PREFIX_LENGTH = 3;

/**
 The maximum token length malformed-code detection considers.
 */
export const MALFORMED_TOKEN_MAX_LENGTH = 5;

/**
 The shortest token malformed-code detection considers outside `AGENTS.md`.
 */
export const MALFORMED_TOKEN_MIN_LENGTH = 2;

/**
 What one rule block defines and what `RLM` counts in its body.
 */
export type RuleDefinition = {
  readonly file: string;
  readonly line: number;
  readonly code: string;
  readonly words: number;
  readonly graphemes: number;
};

/**
 A rule violation kind.
 */
export type RuleViolationKind
  = 'duplicate-code'
    | 'reserved-code'
    | 'over-word-limit'
    | 'over-grapheme-limit'
    | 'malformed-code';

/**
 One place a rule code is defined.
 */
export type RuleLocation = {
  readonly file: string;
  readonly line: number;
};

/**
 One violation of `TAG`, `RLM` or the reserved-code lists.
 */
export type RuleViolation = {
  readonly kind: RuleViolationKind;
  readonly code: string;
  readonly file: string;
  readonly line: number;
  readonly message: string;
  readonly known: boolean;
  readonly locations?: readonly RuleLocation[];
};

/**
 One violation recorded as known on the current tree, so only new violations fail the check.
 */
export type KnownViolation = {
  readonly kind: RuleViolationKind;
  readonly code: string;
  readonly file?: string;
  readonly files?: readonly string[];
};

/**
 One Markdown document the check reads.
 */
export type RuleDocument = {
  readonly path: string;
  readonly text: string;
};

/**
 One forbidden-strings appendix the check reads for reserved rule codes.
 */
export type AppendixDocument = {
  readonly path: string;
  readonly text: string;
};

/**
 What the check found.
 */
export type RuleCheckResult = {
  readonly rules: readonly RuleDefinition[];
  readonly violations: readonly RuleViolation[];
  readonly newViolations: readonly RuleViolation[];
  readonly knownViolations: readonly RuleViolation[];
};

/**
 One malformed rule-header candidate.
 */
export type MalformedCandidate = {
  readonly line: number;
  readonly token: string;
  readonly detail: string;
};

/**
 One parsed rule document.
 */
export type ParsedDocument = {
  readonly rules: readonly RuleDefinition[];
  readonly malformed: readonly MalformedCandidate[];
};

/**
 One Markdown section of a forbidden-strings appendix.
 */
export type AppendixSection = {
  readonly name: string;
  readonly text: string;
};

/**
 What the forbidden-strings appendixes reserve and reject as rule codes.
 */
export type ReservedCodes = {
  readonly shortcodes: ReadonlyMap<string, string>;
  readonly familyPrefixes: ReadonlyMap<string, string>;
};

/**
 The violations present on this tree when the check was written.
 */
export const KNOWN_VIOLATIONS: readonly KnownViolation[] = [
  {
    kind: 'duplicate-code',
    code: 'PJM',
    files: [
      'package/agent-harness-shared/neuralwatt-listing/README.md',
      'package/agent-harness-shared/qwen-token-plan-individual-listing/README.md',
    ],
  },
  {
    kind: 'duplicate-code',
    code: 'PJN',
    files: [
      'package/dsh-plugin/neuralwatt/README.md',
      'package/dsh-plugin/qwen-token-plan-individual/README.md',
    ],
  },
  {
    kind: 'duplicate-code',
    code: 'PJT',
    files: [
      'package/pi-plugin/neuralwatt/README.md',
      'package/pi-plugin/qwen-token-plan-individual/README.md',
    ],
  },
  {
    kind: 'over-grapheme-limit',
    code: 'EMW',
    file: '.agents/skills/android-emulator/SKILL.md',
  },
  {
    kind: 'over-grapheme-limit',
    code: 'NDG',
    file: 'package/git-policy/cli/README.md',
  },
];
