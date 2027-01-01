// the-examples-checked-against-their-files.data.ts
// The examples `the-examples-checked-against-their-files.ts` checks: label, path, cited line, quoted range
// and the figures the proposal printed beside each one. A figure the proposal printed for no example is
// omitted.

/**
 One break the proposal quotes, with the figures it prints beside it.
 */
export type Example = {
  readonly label: string;
  readonly path: string;
  readonly number: number;
  readonly first: number;
  readonly last: number;
  readonly wantClass?: string;
  readonly wantWidth?: number;
  readonly wantForced?: boolean;
  readonly wantOwn?: number;
  readonly wantNext?: number;
};

/**
 Every break the proposal quotes, in the order the proposal prints them.
 */
export const EXAMPLES: readonly Example[] = [
  {
    label: 'A, doc',
    path: 'doc/philosophy/agents.md',
    number: 313,
    first: 312,
    last: 314,
    wantClass: 'ordinary',
    wantWidth: 107,
    wantForced: false,
    wantOwn: 11,
    wantNext: 2,
  },
  {
    label: 'A, Rust doc',
    path: 'package/git-policy/cli/src/native/service/wait_ceilings.rs',
    number: 71,
    first: 70,
    last: 72,
    wantClass: 'ordinary',
    wantWidth: 48,
    wantForced: false,
    wantOwn: 8,
    wantNext: 1,
  },
  {
    label: 'B, doc',
    path: 'doc/philosophy/agents.md',
    number: 606,
    first: 605,
    last: 607,
    wantClass: 'ordinary',
    wantWidth: 41,
    wantForced: false,
    wantOwn: 2,
    wantNext: 5,
  },
  {
    label: 'B, Rust doc',
    path: 'package/git-policy/cli/src/native/service/wait_ceilings.rs',
    number: 192,
    first: 191,
    last: 193,
    wantClass: 'ordinary',
    wantWidth: 54,
    wantForced: false,
    wantOwn: 2,
    wantNext: 7,
  },
  {
    label: 'D leaves (forced)',
    path: 'doc/philosophy/agents.md',
    number: 180,
    first: 180,
    last: 181,
    wantWidth: 129,
    wantForced: true,
  },
  {
    label: 'F1',
    path: '.agents/skills/android-emulator/SKILL.md',
    number: 22,
    first: 22,
    last: 23,
    wantClass: 'inline-span',
    wantWidth: 162,
    wantForced: true,
    wantNext: 1,
  },
  {
    label: 'F2',
    path: '.agents/skills/css/SKILL.md',
    number: 170,
    first: 170,
    last: 171,
    wantClass: 'conjunction',
    wantWidth: 83,
    wantForced: false,
    wantOwn: 2,
    wantNext: 8,
  },
  {
    label: 'kind block-marker',
    path: 'doc/audit/tech-mold-linker-vet-2026-10-05.md',
    number: 786,
    first: 786,
    last: 787,
    wantClass: 'block-marker',
  },
  {
    label: 'kind parenthesis',
    path: '.agents/skills/choosing-technology/SKILL.md',
    number: 151,
    first: 151,
    last: 152,
    wantClass: 'parenthesis',
    wantWidth: 128,
    wantForced: true,
    wantNext: 3,
  },
  {
    label: 'kind inline-span',
    path: '.agents/skills/android-emulator/SKILL.md',
    number: 22,
    first: 22,
    last: 23,
    wantClass: 'inline-span',
    wantWidth: 162,
    wantForced: true,
  },
  {
    label: 'kind conjunction',
    path: '.agents/skills/css/SKILL.md',
    number: 170,
    first: 170,
    last: 171,
    wantClass: 'conjunction',
    wantWidth: 83,
    wantForced: false,
  },
  {
    label: 'kind dash',
    path: '.agents/skills/project-code-review/PHILOSOPHY.md',
    number: 24,
    first: 24,
    last: 25,
    wantClass: 'dash',
  },
  {
    label: 'kind ordinary',
    path: '.agents/skills/css/SKILL.md',
    number: 54,
    first: 54,
    last: 55,
    wantClass: 'ordinary',
    wantWidth: 94,
    wantForced: false,
  },
  {
    label: 'calibration ordinary',
    path: '.agents/skills/choosing-technology/SKILL.md',
    number: 688,
    first: 688,
    last: 689,
    wantClass: 'ordinary',
    wantWidth: 122,
    wantForced: true,
  },
];
