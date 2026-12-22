/**
 Guards on the service phase-kill scenario's kept-reference expectations:
 the namespaces and fault points its Rust counterpart declares,
 the exact one-agent token its kept commit must carry,
 and the absence, wrong-token, wrong-name and dangling-reference inputs the expectations must reject.
 */
import { readFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  KEPT_REFERENCE_NAMESPACE,
  KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH,
  KEPT_REFERENCE_RESCUE_SUFFIX,
  type KeptReferenceRead,
  parseKeptRecoveryLog,
  parsePrunedKeptReferences,
  PRUNED_KEPT_REFERENCE_LOG_NAME,
  recoveredKeptReferenceIdentities,
  SCRATCH_REFERENCE_NAMESPACE,
} from './scenario-kept-reference-fixture.ts';
import {
  attemptTokensInSubject,
  isKeptReferenceName,
  judgeKeptReferences,
  subjectCarriesOneOfAttemptTokens,
} from './scenario-kept-reference-judge-fixture.ts';
import { PHASE_KILL_SCENARIOS, } from './scenario-phase-kill-fixture.ts';

//region Constants

/**
 The crate folder, one above this test's folder.
 */
const THE_CRATE_FOLDER = resolve(
  import.meta.dirname,
  '..',
);

/**
 Rust source that owns the scratch and kept reference names.
 */
const REFERENCE_NAMES_SOURCE = resolve(
  THE_CRATE_FOLDER,
  'src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/service_scratch_ref_names_and_values.rs',
);

/**
 Rust source that declares the PREFIX the landing writes the scratch reference under.
 */
const SCRATCH_PREFIX_SOURCE = resolve(
  THE_CRATE_FOLDER,
  'src/the_background_commit_helper/landing_commits/side_reference_written_here.rs',
);

/**
 Rust source that decides which reference names count as kept references.
 */
const KEPT_NAMES_SOURCE = resolve(
  THE_CRATE_FOLDER,
  'src/a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_name.rs',
);

/**
 Rust source that declares the service fault points.
 */
const FAULT_POINTS_SOURCE = resolve(
  THE_CRATE_FOLDER,
  'src/what_the_wrapper_and_the_commit_helper_say_to_each_other/how_a_control_ends_or_holds_the_background_commit_helper/service_fault.rs',
);

/**
 Rust source that declares the pruned kept reference log name.
 */
const PRUNED_LOG_SOURCE = resolve(
  THE_CRATE_FOLDER,
  'src/a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_log.rs',
);

/**
 Rust source that declares the pruning reason word.
 */
const PRUNE_ANSWERS_SOURCE = resolve(
  THE_CRATE_FOLDER,
  'src/a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_pass_answers.rs',
);

/**
 Rust source that writes the keep line of a batch dropped before its intent.
 */
const DROPPED_BATCH_SOURCE = resolve(
  THE_CRATE_FOLDER,
  'src/the_background_commit_helper/landing_commits/service_scratch_ref_of_a_dropped_batch.rs',
);

/**
 Rust source that writes the keep lines of a dropped open batch.
 */
const KEPT_COMMIT_SOURCE = resolve(
  THE_CRATE_FOLDER,
  'src/the_background_commit_helper/landing_commits/service_land_kept_commit.rs',
);

/**
 The five fault points of the phase-kill scenarios, in the order a batch reaches them.
 */
const EXPECTED_FAULT_POINTS: readonly string[] = [
  'after-objects',
  'after-intent',
  'after-ref',
  'after-index',
  'before-ack',
];

/**
 Tokens of the two agents a phase-kill scenario starts.
 */
const AGENT_TOKENS: readonly string[] = [
  'E2E-TOKEN-victim',
  'E2E-TOKEN-bystander',
];

/**
 Commit that the recovery line of a scenario kept.
 */
const RECOVERED_COMMIT = '1'.repeat(40,);

/**
 Commit a replaced final reference names instead of the recovered one.
 */
const REPLACED_COMMIT = '2'.repeat(40,);

/**
 Service line a recovery writes when it keeps a batch killed after its objects.
 */
const AFTER_OBJECTS_KEEP_LINE = `monochromatic-git-policy-cli-service: batch 1797911117350975 in the repository at /work/repo: the commit ${RECOVERED_COMMIT} of a batch that did not land is kept at refs/cli-git/kept/1797911117350975 at_ms=1797911117351\n`;

/**
 Service line a recovery writes when it keeps a batch killed after its intent.
 */
const AFTER_INTENT_KEEP_LINE = `monochromatic-git-policy-cli-service: batch 1797911117903277 in the repository at /work/repo is not on its branch, so its commit ${RECOVERED_COMMIT} is kept at refs/cli-git/kept/1797911117903277 at_ms=1797911117903\n`;

//endregion Constants

//region Source readers

/**
 Reads one Rust source file of the crate.

 @param path - absolute file path

 @returns the file text

 @example
 ```ts
 await sourceOf(REFERENCE_NAMES_SOURCE);
 ```
 */
async function sourceOf(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 The text inside one `format!("...")` that a named Rust function returns.

 @param source - Rust source text

 @param functionName - function whose return value is read

 @returns the format string

 @throws Error when the function or its returned format string is absent

 @example
 ```ts
 formatReturnedPrefix({ source, functionName: 'scratch_ref' }); // => 'refs/worktree/cli-git-service/{seq}'
 ```
 */
function formatReturnedPrefix({
  source,
  functionName,
}: Readonly<{
  source: string;
  functionName: string;
}>,): string {
  const functionAt = source.indexOf(`fn ${functionName}(`,);
  if (functionAt === (-1))
    throw new Error(`the source declares no function ${functionName}`,);
  const returnsAt = source.indexOf(
    'return format!("',
    functionAt,
  );
  if (returnsAt === (-1))
    throw new Error(`${functionName} returns no format string`,);
  const opensAt = returnsAt + 'return format!("'.length;
  const closesAt = source.indexOf(
    '"',
    opensAt,
  );
  if (closesAt === (-1))
    throw new Error(`${functionName} holds no closing quote`,);
  return source.slice(
    opensAt,
    closesAt,
  );
}

/**
 The quoted text a named Rust constant declares.

 @param source - Rust source text

 @param declaration - declaration prefix, such as `pub const KEPT_REFERENCE_PREFIX: &str =`

 @returns the quoted text

 @throws Error when the declaration or its quoted text is absent

 @example
 ```ts
 declaredString({ source, declaration: 'pub const KEPT_REFERENCE_PREFIX: &str =' }); // => 'refs/cli-git/kept/'
 ```
 */
function declaredString({
  source,
  declaration,
}: Readonly<{
  source: string;
  declaration: string;
}>,): string {
  const declaredAt = source.indexOf(declaration,);
  if (declaredAt === (-1))
    throw new Error(`the source declares no ${declaration}`,);
  const opensAt = source.indexOf(
    '"',
    declaredAt + declaration.length,
  );
  if (opensAt === (-1))
    throw new Error(`${declaration} holds no quoted text`,);
  const closesAt = source.indexOf(
    '"',
    opensAt + 1,
  );
  if (closesAt === (-1))
    throw new Error(`${declaration} holds no closing quote`,);
  return source.slice(
    opensAt + 1,
    closesAt,
  );
}

/**
 The fault points a Rust `FAULT_POINTS` declaration lists as its own string literals.

 @param source - Rust source text of the service fault module

 @returns the quoted point names, in declaration order

 @throws Error when the declaration is absent

 @example
 ```ts
 faultPointsOfRust(source); // => ['after-objects', 'after-intent', ...]
 ```
 */
function faultPointsOfRust(source: string,): readonly string[] {
  const start = source.indexOf('pub const FAULT_POINTS:',);
  if (start === (-1))
    throw new Error('the source declares no FAULT_POINTS',);
  const listStart = source.indexOf(
    '= &[',
    start,
  );
  const listEnd = source.indexOf(
    '];',
    listStart,
  );
  if ((listStart === (-1)) || (listEnd === (-1)))
    throw new Error('FAULT_POINTS is not a slice literal',);
  /**
   Slice the point names are read from.
   */
  const list = source.slice(
    listStart,
    listEnd,
  );
  /**
   Names the declaration spells as its own string, with any `const` references left out.
   */
  const points: string[] = [];
  let cursor = 0;
  while (cursor < list.length) {
    const open = list.indexOf('"', cursor,);
    if (open === (-1))
      break;
    const close = list.indexOf(
      '"',
      open + 1,
    );
    if (close === (-1))
      throw new Error('FAULT_POINTS holds an unclosed string',);
    points.push(list.slice(
      open + 1,
      close,
    ),);
    cursor = close + 1;
  }
  return points;
}

/**
 Reads one judgement by name, failing when the helper omitted it.

 @param expectations - judgements the helper returned

 @param name - expectation name to find

 @returns whether that expectation holds

 @throws Error when no expectation carries the name

 @example
 ```ts
 holdsOf(judgeKeptReferences(input), 'the-unlanded-commit-is-kept');
 ```
 */
function holdsOf(
  expectations: ReturnType<typeof judgeKeptReferences>,
  name: string,
): boolean {
  const found = expectations.find(function named(expectation,) {
    return expectation.name === name;
  },);
  if (found === undefined)
    throw new Error(`no expectation is named ${name}`,);
  return found.holds;
}

/**
 A readable kept reference with the given subject and object.

 @param fields - reference name, object and subject

 @returns kept reference read

 @example
 ```ts
 readableKept({ name: 'refs/cli-git/kept/7', object: 'abc', subject: 'e2e victim [E2E-TOKEN-victim]' });
 ```
 */
function readableKept({
  name = 'refs/cli-git/kept/7',
  object = '1'.repeat(40,),
  subject = 'e2e victim [E2E-TOKEN-victim]',
}: Readonly<{
  name?: string;
  object?: string;
  subject?: string;
}> = {},): KeptReferenceRead {
  return {
    name,
    object,
    subject,
  };
}

/**
 The pruned log line that records one kept reference removed once a branch reached it.

 @param fields - reference name and commit

 @returns the pruned record

 @example
 ```ts
 reachedPrune({ reference: 'refs/cli-git/kept/7', commit: '1'.repeat(40) });
 ```
 */
function reachedPrune({
  reference = 'refs/cli-git/kept/7',
  commit = '1'.repeat(40,),
}: Readonly<{
  reference?: string;
  commit?: string;
}> = {},): Readonly<{
  reference: string;
  commit: string;
  why: string;
}> {
  return {
    reference,
    commit,
    why: KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH,
  };
}

//endregion Source readers

await describe({
  name: '',
  children: [
    describe({
      name: isKeptReferenceName.name,
      children: [
        it({
          name: 'accepts a numbered kept reference and its rescue form only',
          fn: async () => {
            expect(isKeptReferenceName('refs/cli-git/kept/7',),).toBe(true,);
            expect(isKeptReferenceName('refs/cli-git/kept/1797911117350975',),).toBe(true,);
            expect(isKeptReferenceName('refs/cli-git/kept/7-rescue',),).toBe(true,);
            expect(isKeptReferenceName('refs/cli-git/kept/not-a-number',),).toBe(false,);
            expect(isKeptReferenceName('refs/cli-git/kept/7-other',),).toBe(false,);
            expect(isKeptReferenceName('refs/cli-git/kept/7/nested',),).toBe(false,);
            expect(isKeptReferenceName('refs/cli-git/kept/',),).toBe(false,);
            expect(isKeptReferenceName('refs/worktree/cli-git-service/7',),).toBe(false,);
            expect(isKeptReferenceName('refs/cli-git/carried/7',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: subjectCarriesOneOfAttemptTokens.name,
      children: [
        it({
          name: 'accepts exactly one of the agents\' own tokens and no leak from any other attempt',
          fn: async () => {
            expect(subjectCarriesOneOfAttemptTokens({
              subject: 'e2e victim [E2E-TOKEN-victim]',
              tokens: AGENT_TOKENS,
            },),).toBe(true,);
            expect(subjectCarriesOneOfAttemptTokens({
              subject: 'e2e bystander [E2E-TOKEN-bystander]',
              tokens: AGENT_TOKENS,
            },),).toBe(true,);
            expect(subjectCarriesOneOfAttemptTokens({
              subject: 'e2e follow-up [E2E-TOKEN-follow-up]',
              tokens: AGENT_TOKENS,
            },),).toBe(false,);
            expect(subjectCarriesOneOfAttemptTokens({
              subject: 'e2e victim [E2E-TOKEN-victim-extra]',
              tokens: AGENT_TOKENS,
            },),).toBe(false,);
            expect(subjectCarriesOneOfAttemptTokens({
              subject: 'e2e victim [E2E-TOKEN-victim] [E2E-TOKEN-bystander]',
              tokens: AGENT_TOKENS,
            },),).toBe(false,);
            expect(subjectCarriesOneOfAttemptTokens({
              subject: 'e2e victim E2E-TOKEN-victim',
              tokens: AGENT_TOKENS,
            },),).toBe(false,);
            expect(subjectCarriesOneOfAttemptTokens({
              subject: 'e2e seed',
              tokens: AGENT_TOKENS,
            },),).toBe(false,);
            expect(attemptTokensInSubject('e2e [E2E-TOKEN-a] then [E2E-TOKEN-b]',),)
              .toEqual([
                'E2E-TOKEN-a',
                'E2E-TOKEN-b',
              ],);
          },
        },),
      ],
    },),
    describe({
      name: judgeKeptReferences.name,
      children: [
        it({
          name: 'a kept commit seen after recovery carries one agent token and is allowed to stay or be pruned once the branch reaches it',
          fn: async () => {
            const stillKept = judgeKeptReferences({
              beforeTheBranchMoved: true,
              duringRecovery: [readableKept({},),],
              final: [readableKept({},),],
              tokens: AGENT_TOKENS,
            },);
            expect(holdsOf(stillKept, 'the-unlanded-commit-is-kept',),).toBe(true,);
            expect(holdsOf(stillKept, 'the-kept-commit-carries-an-agents-token',),).toBe(true,);
            const pruned = judgeKeptReferences({
              beforeTheBranchMoved: true,
              duringRecovery: [readableKept({},),],
              final: [],
              pruned: [reachedPrune({},),],
              reachable: new Set([RECOVERED_COMMIT,],),
              tokens: AGENT_TOKENS,
            },);
            expect(holdsOf(pruned, 'the-unlanded-commit-is-kept',),).toBe(true,);
            expect(holdsOf(pruned, 'the-kept-commit-carries-an-agents-token',),).toBe(true,);
          },
        },),
        it({
          name: 'rejects a reached-a-branch pruning record no branch, remote or tag reaches',
          fn: async () => {
            const fabricated = judgeKeptReferences({
              beforeTheBranchMoved: true,
              duringRecovery: [readableKept({},),],
              final: [],
              pruned: [reachedPrune({},),],
              reachable: new Set([REPLACED_COMMIT,],),
              tokens: AGENT_TOKENS,
            },);
            expect(holdsOf(fabricated, 'the-unlanded-commit-is-kept',),).toBe(false,);
          },
        },),
        it({
          name: 'takes the recovered identity from the service keep line, not from a replaced final reference',
          fn: async () => {
            const replaced = {
              beforeTheBranchMoved: true,
              serviceLog: AFTER_OBJECTS_KEEP_LINE,
              kept: [readableKept({
                name: 'refs/cli-git/kept/1797911117350975',
                object: REPLACED_COMMIT,
              },),],
              pruned: [],
            };
            expect(recoveredKeptReferenceIdentities(replaced,),).toEqual([
              [
                'refs/cli-git/kept/1797911117350975',
                RECOVERED_COMMIT,
              ],
            ],);
          },
        },),
        it({
          name: 'reads both service keep lines for a correct recovery without consulting the end state',
          fn: async () => {
            const afterObjects = {
              beforeTheBranchMoved: true,
              serviceLog: AFTER_OBJECTS_KEEP_LINE,
              kept: [],
              pruned: [],
            };
            expect(recoveredKeptReferenceIdentities(afterObjects,),).toEqual([
              [
                'refs/cli-git/kept/1797911117350975',
                RECOVERED_COMMIT,
              ],
            ],);
            const afterIntent = {
              beforeTheBranchMoved: true,
              serviceLog: AFTER_INTENT_KEEP_LINE,
              kept: [],
              pruned: [],
            };
            expect(recoveredKeptReferenceIdentities(afterIntent,),).toEqual([
              [
                'refs/cli-git/kept/1797911117903277',
                RECOVERED_COMMIT,
              ],
            ],);
          },
        },),
        it({
          name: 'rejects absence after recovery, a commit lost after recovery, and a wrong pruning reason',
          fn: async () => {
            const absent = judgeKeptReferences({
              beforeTheBranchMoved: true,
              duringRecovery: [],
              final: [],
              tokens: AGENT_TOKENS,
            },);
            expect(holdsOf(absent, 'the-unlanded-commit-is-kept',),).toBe(false,);
            expect(holdsOf(absent, 'the-kept-commit-carries-an-agents-token',),).toBe(false,);
            const lost = judgeKeptReferences({
              beforeTheBranchMoved: true,
              duringRecovery: [readableKept({},),],
              final: [],
              tokens: AGENT_TOKENS,
            },);
            expect(holdsOf(lost, 'the-unlanded-commit-is-kept',),).toBe(false,);
            const wrongWhy = judgeKeptReferences({
              beforeTheBranchMoved: true,
              duringRecovery: [readableKept({},),],
              final: [],
              pruned: [{
                ...reachedPrune({},),
                why: 'too-old',
              },],
              tokens: AGENT_TOKENS,
            },);
            expect(holdsOf(wrongWhy, 'the-unlanded-commit-is-kept',),).toBe(false,);
          },
        },),
        it({
          name: 'rejects a kept commit holding a wrong, extra, or prefix token',
          fn: async () => {
            for (const subject of [
              'e2e other [E2E-TOKEN-other]',
              'e2e victim [E2E-TOKEN-victim-extra]',
              'e2e victim [E2E-TOKEN-victim] [E2E-TOKEN-other]',
              'e2e seed',
            ]) {
              const expectations = judgeKeptReferences({
                beforeTheBranchMoved: true,
                duringRecovery: [readableKept({ subject, },),],
                final: [],
                tokens: AGENT_TOKENS,
              },);
              expect(holdsOf(expectations, 'the-kept-commit-carries-an-agents-token',),).toBe(false,);
            }
          },
        },),
        it({
          name: 'rejects a dangling kept reference and a malformed kept name',
          fn: async () => {
            const dangling = judgeKeptReferences({
              beforeTheBranchMoved: true,
              duringRecovery: [{
                name: 'refs/cli-git/kept/7',
                object: '1'.repeat(40,),
                unreadable: 'fatal: bad object 1111111111111111111111111111111111111111',
              },],
              final: [],
              tokens: AGENT_TOKENS,
            },);
            expect(holdsOf(dangling, 'the-unlanded-commit-is-kept',),).toBe(false,);
            expect(holdsOf(dangling, 'the-kept-commit-carries-an-agents-token',),).toBe(false,);
            const wrongName = judgeKeptReferences({
              beforeTheBranchMoved: true,
              duringRecovery: [readableKept({ name: 'refs/cli-git/kept/not-a-number', },),],
              final: [],
              tokens: AGENT_TOKENS,
            },);
            expect(holdsOf(wrongName, 'the-unlanded-commit-is-kept',),).toBe(false,);
            expect(holdsOf(wrongName, 'the-kept-commit-carries-an-agents-token',),).toBe(false,);
          },
        },),
        it({
          name: 'requires no kept reference after the branch moved and no token leaks into the check',
          fn: async () => {
            const taken = judgeKeptReferences({
              beforeTheBranchMoved: false,
              duringRecovery: [],
              final: [],
              tokens: AGENT_TOKENS,
            },);
            expect(holdsOf(taken, 'the-branch-took-the-commit',),).toBe(true,);
            expect(holdsOf(taken, 'the-kept-commit-carries-an-agents-token',),).toBe(true,);
            const keptAfterMove = judgeKeptReferences({
              beforeTheBranchMoved: false,
              duringRecovery: [],
              final: [readableKept({},),],
              tokens: AGENT_TOKENS,
            },);
            expect(holdsOf(keptAfterMove, 'the-branch-took-the-commit',),).toBe(false,);
            expect(holdsOf(keptAfterMove, 'the-kept-commit-carries-an-agents-token',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'Rust declaration guards',
      children: [
        it({
          name: 'holds both namespaces to the Rust declarations and rejects a changed declaration',
          fn: async () => {
            const referenceNames = await sourceOf(REFERENCE_NAMES_SOURCE,);
            expect(formatReturnedPrefix({ source: referenceNames, functionName: 'scratch_ref', },),)
              .toBe(`${SCRATCH_REFERENCE_NAMESPACE}{seq}`,);
            expect(formatReturnedPrefix({ source: referenceNames, functionName: 'kept_ref', },),)
              .toBe(`${KEPT_REFERENCE_NAMESPACE}{seq}`,);
            expect(formatReturnedPrefix({ source: referenceNames, functionName: 'rescue_ref', },),)
              .toBe(`${KEPT_REFERENCE_NAMESPACE}{seq}-rescue`,);
            const scratchPrefix = await sourceOf(SCRATCH_PREFIX_SOURCE,);
            expect(declaredString({
              source: scratchPrefix,
              declaration: 'const PREFIX: &str =',
            },),).toBe(SCRATCH_REFERENCE_NAMESPACE,);
            const keptNames = await sourceOf(KEPT_NAMES_SOURCE,);
            expect(declaredString({
              source: keptNames,
              declaration: 'pub const KEPT_REFERENCE_PREFIX: &str =',
            },),).toBe(KEPT_REFERENCE_NAMESPACE,);
            expect(declaredString({
              source: keptNames,
              declaration: 'pub const RESCUE_SUFFIX: &str =',
            },),).toBe(KEPT_REFERENCE_RESCUE_SUFFIX,);
            expect(formatReturnedPrefix({
              source: referenceNames.replace(
                'refs/worktree/cli-git-service/{seq}',
                'refs/worktree/old-service/{seq}',
              ),
              functionName: 'scratch_ref',
            },),).not.toBe(`${SCRATCH_REFERENCE_NAMESPACE}{seq}`,);
          },
        },),
        it({
          name: 'reads the pruned log JSON lines and refuses a line that lacks the fields the check reads',
          fn: async () => {
            expect(parsePrunedKeptReferences(`${JSON.stringify(reachedPrune({},),)}\n`,),)
              .toEqual([reachedPrune({},),],);
            expect(parsePrunedKeptReferences('',),).toEqual([],);
            expect(() => parsePrunedKeptReferences('{"reference":"refs/cli-git/kept/7"}\n',),)
              .toThrow('lacks reference',);
            expect(() => parsePrunedKeptReferences('not json\n',),).toThrow('JSON',);
          },
        },),
        it({
          name: 'reads every kept namespace declaration and pruning constant from the Rust source and rejects a change',
          fn: async () => {
            const prunedLog = await sourceOf(PRUNED_LOG_SOURCE,);
            expect(declaredString({
              source: prunedLog,
              declaration: 'pub const PRUNED_KEPT_REFERENCE_LOG: &str =',
            },),).toBe(PRUNED_KEPT_REFERENCE_LOG_NAME,);
            expect(declaredString({
              source: prunedLog.replaceAll(
                '"monochromatic-git-policy-cli-kept-references.jsonl"',
                '"other.jsonl"',
              ),
              declaration: 'pub const PRUNED_KEPT_REFERENCE_LOG: &str =',
            },),).not.toBe(PRUNED_KEPT_REFERENCE_LOG_NAME,);
            const answers = await sourceOf(PRUNE_ANSWERS_SOURCE,);
            expect(declaredString({
              source: answers,
              declaration: 'WhyPruned::ReachedABranch => return',
            },),).toBe(KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH,);
          },
        },),
        it({
          name: 'holds the service keep-line markers to the Rust sources and reads no failure line as kept',
          fn: async () => {
            const dropped = await sourceOf(DROPPED_BATCH_SOURCE,);
            expect(dropped,).toContain('batch {} {}: the commit {tip} of a batch that did not land is kept at {kept}',);
            const kept = await sourceOf(KEPT_COMMIT_SOURCE,);
            expect(kept,).toContain('batch {} {repository} is not on its branch, so its commit {} is kept at {kept}',);
            expect(kept,).toContain('batch {} {repository} is not on its branch, and its commit {} is already kept at {kept}',);
            expect(parseKeptRecoveryLog(AFTER_OBJECTS_KEEP_LINE,),).toEqual([{
              reference: 'refs/cli-git/kept/1797911117350975',
              commit: RECOVERED_COMMIT,
            },],);
            expect(parseKeptRecoveryLog(AFTER_INTENT_KEEP_LINE,),).toEqual([{
              reference: 'refs/cli-git/kept/1797911117903277',
              commit: RECOVERED_COMMIT,
            },],);
            expect(parseKeptRecoveryLog(`monochromatic-git-policy-cli-service: batch 7 in the repository at /work/repo: the commit ${RECOVERED_COMMIT} of a batch that did not land could not be kept at refs/cli-git/kept/7 at_ms=1\n`,),)
              .toEqual([],);
            expect(dropped.replace(
              'a batch that did not land is kept at {kept}',
              'a batch that did not land is left at {kept}',
            ),).not.toContain('a batch that did not land is kept at {kept}',);
          },
        },),
        it({
          name: 'holds the phase-kill fault points to the Rust list and rejects a changed point',
          fn: async () => {
            const source = await sourceOf(FAULT_POINTS_SOURCE,);
            expect(faultPointsOfRust(source,),).toEqual(EXPECTED_FAULT_POINTS,);
            expect(PHASE_KILL_SCENARIOS.map(function scenarioName(scenario,) {
              return scenario.name;
            },),).toEqual(EXPECTED_FAULT_POINTS.map(function scenarioName(point,) {
              return `sigkill-service-${point}`;
            },),);
            const changed = source.replace(
              '"after-intent"',
              '"after-other"',
            );
            expect(faultPointsOfRust(changed,),).not.toEqual(EXPECTED_FAULT_POINTS,);
          },
        },),
      ],
    },),
  ],
},);
