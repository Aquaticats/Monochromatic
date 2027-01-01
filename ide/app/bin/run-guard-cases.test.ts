/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the shared guard-case loop.
// What: all-green runs, a red case in the middle, every verdict reason, file restoration, exit status, and JSON verdict lines.
// Why: every guard inspection removes one safeguard from a disposable copy and must keep judging later cases after a red one.
import assert from 'node:assert/strict';
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync
} from 'node:fs';
import { homedir } from 'node:os';
import {
  dirname,
  join
} from 'node:path';
import { test } from 'node:test';
import {
  cargoTestObservation,
  nextestObservation,
  runGuardCases,
  type GuardCasePhase,
  type GuardCaseRunRecord,
  type GuardTestCase,
  type GuardTestObservation
} from './run-guard-cases.ts';

const PASS_STATUS = 0;
const FAIL_STATUS = 1;
const GUARD_FILE = 'src/guard.ts';
const BASELINE_REASON = 'its test is red with the safeguard in place';
const STAYS_GREEN_REASON = 'its test stays green without the safeguard';
const RESTORED_RED_REASON = 'its test stays red after the safeguard is restored';
const NEVER_RAN_REASON = 'its test never ran: the run ended before it, as when the code does not compile';

const passed: GuardTestObservation = {
  status: PASS_STATUS,
  output: 'test result: ok. 1 passed; 0 failed',
  match: 'one',
  passed: true
};

const failedWith = (output: string): GuardTestObservation => ({
  status: FAIL_STATUS,
  output,
  match: 'one',
  passed: false
});

const failureTextOf = (item: GuardTestCase): string => (typeof item.failure) === 'string' ? item.failure : '';

function parsedVerdictLine(line: string): {
  readonly guardCase: string;
  readonly verdict: string;
  readonly reason: string;
} {
  const parsed: unknown = JSON.parse(line);
  if (((typeof parsed) !== 'object') || (parsed === null)) throw new Error('verdict line is not an object');
  const guardCase = 'guardCase' in parsed ? parsed.guardCase : undefined;
  const verdict = 'verdict' in parsed ? parsed.verdict : undefined;
  const reason = 'reason' in parsed ? parsed.reason : undefined;
  if (((typeof guardCase) !== 'string') || ((typeof verdict) !== 'string') || ((typeof reason) !== 'string')) {
    throw new Error('verdict line has no string guardCase, verdict, and reason');
  }
  return {
    guardCase,
    verdict,
    reason
  };
}

type SourceFixture = {
  readonly source: string;
  readonly [Symbol.dispose]: () => void;
};

function makeSource(files: Readonly<Record<string, string>>): SourceFixture {
  const root = join(homedir(), 'temp', 'agent');
  mkdirSync(root, { recursive: true });
  const source = mkdtempSync(join(root, 'ide-guard-cases-'));
  for (const [file, text] of Object.entries(files)) {
    const path = join(source, file);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  }
  return {
    source,
    [Symbol.dispose](): void {
      rmSync(source, { recursive: true, force: true });
    }
  };
}

type CaseOverrides = {
  readonly name?: string;
  readonly test?: string;
  readonly before?: string;
  readonly after?: string;
  readonly failure?: string;
};

function oneCase(overrides: CaseOverrides = {}): GuardTestCase {
  return {
    name: 'case-one',
    test: 'guards::case_one',
    file: GUARD_FILE,
    before: 'safeguard',
    after: 'removed',
    failure: 'the guard is gone',
    ...overrides
  };
}

async function captureStdout<T>(body: () => Promise<T>): Promise<{
  readonly result: T;
  readonly lines: readonly string[];
}> {
  const original = console.log;
  const lines: string[] = [];
  console.log = (...values: unknown[]) => {
    lines.push(values.map(String).join(' '));
  };
  using _finallyCleanup = {
    [Symbol.dispose](): void {
      console.log = original;
    }
  };
  return {
    result: await body(),
    lines
  };
}

void test(
  'all green cases print passed verdict lines in case order and exit 0',
  async () => {
    using fixture = makeSource({
      [GUARD_FILE]: 'alpha\nbeta\n'
    });
    const cases = [
      oneCase({
        name: 'case-alpha',
        before: 'alpha',
        after: 'ALPHA',
        failure: 'alpha failed'
      }),
      oneCase({
        name: 'case-beta',
        test: 'guards::case_beta',
        before: 'beta',
        after: 'BETA',
        failure: 'beta failed'
      })
    ];
    const records: GuardCaseRunRecord<GuardTestCase>[] = [];
    const captured = await captureStdout(async () => runGuardCases({
      cases,
      source: fixture.source,
      runTest: async ({ item, phase }) => phase === 'removed'
        ? failedWith(failureTextOf(item))
        : passed,
      onRun: async (record) => {
        records.push(record);
      }
    }));
    assert.equal(captured.result.exitStatus, PASS_STATUS);
    assert.deepEqual(
      captured.result.verdicts.map(verdict => verdict.verdict),
      ['passed', 'passed']
    );
    assert.deepEqual(
      captured.lines.slice(-2).map(parsedVerdictLine),
      captured.result.verdicts
    );
    assert.deepEqual(
      Object.keys(parsedVerdictLine(captured.lines.at(-1) ?? '{}')),
      ['guardCase', 'verdict', 'reason']
    );
    assert.equal(records.every(record => record.accepted), true);
    assert.equal(
      readFileSync(join(fixture.source, GUARD_FILE), 'utf8'),
      'alpha\nbeta\n'
    );
  }
);

void test(
  'a red case in the middle restores its file and later cases still get verdicts',
  async () => {
    using fixture = makeSource({
      [GUARD_FILE]: 'alpha\nbeta\ngamma\n'
    });
    const cases = [
      oneCase({
        name: 'case-alpha',
        before: 'alpha',
        after: 'ALPHA',
        failure: 'alpha failed'
      }),
      oneCase({
        name: 'case-beta',
        test: 'guards::case_beta',
        before: 'beta',
        after: 'BETA',
        failure: 'beta failed'
      }),
      oneCase({
        name: 'case-gamma',
        test: 'guards::case_gamma',
        before: 'gamma',
        after: 'GAMMA',
        failure: 'gamma failed'
      })
    ];
    const phasesByCase = new Map<string, GuardCasePhase[]>();
    const records: GuardCaseRunRecord<GuardTestCase>[] = [];
    let betaDuringRemoval = '';
    const captured = await captureStdout(async () => runGuardCases({
      cases,
      source: fixture.source,
      runTest: async ({ item, phase }) => {
        const phases = phasesByCase.get(item.name) ?? [];
        phases.push(phase);
        phasesByCase.set(item.name, phases);
        if ((item.name === 'case-beta') && (phase === 'removed')) {
          betaDuringRemoval = readFileSync(join(fixture.source, GUARD_FILE), 'utf8');
          return passed;
        }
        return phase === 'removed'
          ? failedWith(failureTextOf(item))
          : passed;
      },
      onRun: async (record) => {
        records.push(record);
      }
    }));
    assert.equal(betaDuringRemoval, 'alpha\nBETA\ngamma\n');
    assert.equal(
      readFileSync(join(fixture.source, GUARD_FILE), 'utf8'),
      'alpha\nbeta\ngamma\n'
    );
    assert.equal(captured.result.exitStatus, FAIL_STATUS);
    assert.deepEqual(
      captured.result.verdicts.map(verdict => [verdict.guardCase, verdict.verdict]),
      [['case-alpha', 'passed'], ['case-beta', 'red'], ['case-gamma', 'passed']]
    );
    assert.equal(captured.result.verdicts[1]?.reason, STAYS_GREEN_REASON);
    assert.deepEqual(
      captured.lines.slice(-3).map(line => parsedVerdictLine(line).guardCase),
      ['case-alpha', 'case-beta', 'case-gamma']
    );
    assert.equal(
      records.some(record => (record.item.name === 'case-beta')
        && (record.phase === 'removed')
        && (!record.accepted)),
      true
    );
    assert.deepEqual(phasesByCase.get('case-gamma'), ['baseline', 'removed', 'restored']);
  }
);

void test(
  'a red baseline is not run without its safeguard and later tests still run',
  async () => {
    using fixture = makeSource({
      [GUARD_FILE]: 'alpha\nbeta\n'
    });
    const cases = [
      oneCase({
        name: 'first',
        test: 'guards::shared',
        before: 'alpha',
        after: 'ALPHA'
      }),
      oneCase({
        name: 'second',
        test: 'guards::shared',
        before: 'beta',
        after: 'BETA'
      }),
      oneCase({
        name: 'third',
        test: 'guards::other',
        before: 'beta',
        after: 'BETA'
      })
    ];
    const phasesByCase = new Map<string, GuardCasePhase[]>();
    const result = await runGuardCases({
      cases,
      source: fixture.source,
      runTest: async ({ item, phase }) => {
        const phases = phasesByCase.get(item.name) ?? [];
        phases.push(phase);
        phasesByCase.set(item.name, phases);
        if (item.test === 'guards::shared') return failedWith('baseline red');
        return phase === 'removed' ? failedWith(failureTextOf(item)) : passed;
      }
    });
    assert.equal(result.exitStatus, FAIL_STATUS);
    assert.deepEqual(
      result.verdicts.map(verdict => verdict.reason),
      [BASELINE_REASON, BASELINE_REASON, result.verdicts[2]?.reason]
    );
    assert.equal(result.verdicts[2]?.verdict, 'passed');
    assert.deepEqual(phasesByCase.get('first'), ['baseline']);
    assert.equal(phasesByCase.has('second'), false);
    assert.deepEqual(phasesByCase.get('third'), ['baseline', 'removed', 'restored']);
  }
);

void test(
  'a removed run that fails without the expected text names the expected text',
  async () => {
    using fixture = makeSource({
      [GUARD_FILE]: 'safeguard\n'
    });
    const expectedText = 'the expected failure wording';
    const result = await runGuardCases({
      cases: [oneCase({ failure: expectedText })],
      source: fixture.source,
      runTest: async ({ phase }) => phase === 'removed'
        ? failedWith('a different failure')
        : passed
    });
    assert.equal(result.exitStatus, FAIL_STATUS);
    assert.equal(result.verdicts[0]?.verdict, 'red');
    assert.ok(result.verdicts[0]?.reason.includes('does not print the expected text'));
    assert.ok(result.verdicts[0]?.reason.includes(expectedText));
  }
);

void test(
  'a removal that does not compile is red, also for a case that names no failure text',
  async () => {
    using fixture = makeSource({
      [GUARD_FILE]: 'safeguard\n'
    });
    const result = await runGuardCases({
      cases: [{
        name: 'case-one',
        test: 'guards::case_one',
        file: GUARD_FILE,
        before: 'safeguard',
        after: 'removed'
      }],
      source: fixture.source,
      runTest: async ({ item, phase }) => phase === 'removed'
        ? nextestObservation({
          status: 101,
          output: 'error[E0425]: cannot find function `removed` in this scope\nerror: could not compile `ide` (bin "monochromatic-ide" test) due to 1 previous error\n',
          test: item.test
        })
        : passed
    });
    assert.equal(result.exitStatus, FAIL_STATUS);
    assert.equal(result.verdicts[0]?.verdict, 'red');
    assert.equal(result.verdicts[0]?.reason, NEVER_RAN_REASON);
  }
);

void test(
  'a test that stays red after restoration gets the restored reason',
  async () => {
    using fixture = makeSource({
      [GUARD_FILE]: 'safeguard\n'
    });
    const result = await runGuardCases({
      cases: [oneCase()],
      source: fixture.source,
      runTest: async ({ item, phase }) => phase === 'restored'
        ? failedWith('still red')
        : phase === 'removed'
          ? failedWith(failureTextOf(item))
          : passed
    });
    assert.equal(result.exitStatus, FAIL_STATUS);
    assert.equal(result.verdicts[0]?.verdict, 'red');
    assert.equal(result.verdicts[0]?.reason, RESTORED_RED_REASON);
  }
);

void test(
  'test-name mismatches are named apart from red and green outcomes',
  async () => {
    using fixture = makeSource({
      [GUARD_FILE]: 'alpha\nbeta\n'
    });
    const cases = [
      oneCase({
        name: 'no-match',
        before: 'alpha',
        after: 'ALPHA'
      }),
      oneCase({
        name: 'several-matches',
        test: 'guards::several',
        before: 'beta',
        after: 'BETA'
      })
    ];
    const phasesByCase = new Map<string, GuardCasePhase[]>();
    const result = await runGuardCases({
      cases,
      source: fixture.source,
      runTest: async ({ item, phase }) => {
        const phases = phasesByCase.get(item.name) ?? [];
        phases.push(phase);
        phasesByCase.set(item.name, phases);
        if (item.name === 'no-match') {
          return {
            status: PASS_STATUS,
            output: '',
            match: 'none',
            passed: false
          };
        }
        if (phase === 'removed') {
          return {
            status: FAIL_STATUS,
            output: failureTextOf(item),
            match: 'several',
            passed: false
          };
        }
        return passed;
      }
    });
    assert.equal(result.verdicts[0]?.reason, 'its test name matches no test');
    assert.equal(result.verdicts[1]?.reason, 'its test name matches more than one test');
    assert.deepEqual(phasesByCase.get('no-match'), ['baseline']);
    assert.deepEqual(phasesByCase.get('several-matches'), ['baseline', 'removed']);
  }
);

void test(
  'an absent or repeated source line names its file and later cases still run',
  async () => {
    using fixture = makeSource({
      [GUARD_FILE]: 'alpha\nalpha\nbeta\n'
    });
    const cases = [
      oneCase({
        name: 'absent',
        test: 'guards::absent',
        before: 'missing',
        after: 'MISSING'
      }),
      oneCase({
        name: 'repeated',
        test: 'guards::repeated',
        before: 'alpha',
        after: 'ALPHA'
      }),
      oneCase({
        name: 'valid',
        test: 'guards::valid',
        before: 'beta',
        after: 'BETA'
      })
    ];
    const phasesByCase = new Map<string, GuardCasePhase[]>();
    const result = await runGuardCases({
      cases,
      source: fixture.source,
      runTest: async ({ item, phase }) => {
        const phases = phasesByCase.get(item.name) ?? [];
        phases.push(phase);
        phasesByCase.set(item.name, phases);
        return phase === 'removed'
          ? failedWith(failureTextOf(item))
          : passed;
      }
    });
    assert.equal(result.verdicts[0]?.verdict, 'red');
    assert.ok(result.verdicts[0]?.reason.includes('is not found'));
    assert.ok(result.verdicts[0]?.reason.includes(GUARD_FILE));
    assert.equal(result.verdicts[1]?.verdict, 'red');
    assert.ok(result.verdicts[1]?.reason.includes('found more than once'));
    assert.ok(result.verdicts[1]?.reason.includes(GUARD_FILE));
    assert.equal(result.verdicts[2]?.verdict, 'passed');
    assert.deepEqual(phasesByCase.get('absent'), ['baseline']);
    assert.deepEqual(phasesByCase.get('repeated'), ['baseline']);
    assert.equal(
      readFileSync(join(fixture.source, GUARD_FILE), 'utf8'),
      'alpha\nalpha\nbeta\n'
    );
  }
);

void test(
  'an unexpected baseline answer prints the end of the test output and says when it cut it',
  async () => {
    using fixture = makeSource({
      [GUARD_FILE]: 'alpha\n'
    });
    const cutMarker = 'the first line that is cut away';
    const panicText = "thread 'guards::case_one' panicked at src/guard.rs:12:5:\nassertion `left == right` failed\n  left: 1\n right: 2";
    const longOutput = `${cutMarker}\n${'an earlier output line\n'.repeat(1_000)}${panicText}\n`;
    const captured = await captureStdout(async () => runGuardCases({
      cases: [oneCase()],
      source: fixture.source,
      runTest: async () => failedWith(longOutput)
    }));
    const log = captured.lines.join('\n');
    assert.equal(captured.result.exitStatus, FAIL_STATUS);
    assert.equal(captured.result.verdicts[0]?.verdict, 'red');
    assert.equal(captured.result.verdicts[0]?.reason, BASELINE_REASON);
    assert.ok(log.includes('case-one'));
    assert.ok(log.includes('guards::case_one'));
    assert.ok(log.includes('phase baseline'));
    assert.ok(log.includes(panicText));
    assert.equal(log.includes(cutMarker), false);
    assert.ok(log.includes('showing the last'));
  }
);

void test(
  'unexpected answers in later phases print their test output and expected answers print none',
  async () => {
    using fixture = makeSource({
      [GUARD_FILE]: 'alpha\nbeta\n'
    });
    const baselineOutput = 'baseline expected output';
    const acceptedRemovalText = 'the accepted removal output';
    const staysGreenOutput = 'test result: ok. the removal stayed green';
    const restoredFailure = 'thread restored panicked: still red';
    const cases = [
      oneCase({
        name: 'case-stays-green',
        before: 'alpha',
        after: 'ALPHA',
        failure: 'never checked'
      }),
      oneCase({
        name: 'case-restored-red',
        test: 'guards::case_restored',
        before: 'beta',
        after: 'BETA',
        failure: acceptedRemovalText
      })
    ];
    const captured = await captureStdout(async () => runGuardCases({
      cases,
      source: fixture.source,
      runTest: async ({ item, phase }) => {
        if (phase === 'baseline') return {
          ...passed,
          output: baselineOutput
        };
        if (item.name === 'case-stays-green') return {
          ...passed,
          output: staysGreenOutput
        };
        if (phase === 'removed') return failedWith(acceptedRemovalText);
        return failedWith(restoredFailure);
      }
    }));
    const log = captured.lines.join('\n');
    assert.equal(captured.result.exitStatus, FAIL_STATUS);
    assert.deepEqual(
      captured.result.verdicts.map(verdict => [verdict.guardCase, verdict.reason]),
      [
        ['case-stays-green', STAYS_GREEN_REASON],
        ['case-restored-red', RESTORED_RED_REASON]
      ]
    );
    assert.equal(log.split('got an unexpected answer').length - 1, 2);
    assert.ok(log.includes('case-stays-green'));
    assert.ok(log.includes('phase removed'));
    assert.ok(log.includes(staysGreenOutput));
    assert.ok(log.includes('case-restored-red'));
    assert.ok(log.includes('phase restored'));
    assert.ok(log.includes(restoredFailure));
    assert.equal(log.includes(baselineOutput), false);
    assert.equal(log.includes(acceptedRemovalText), false);
  }
);

void test(
  'nextest observations tell one test from no test and several',
  () => {
    assert.deepEqual(
      nextestObservation({
        status: PASS_STATUS,
        output: '    Starting 1 test across 1 binary\n     Summary [   0.012s] 1 test run: 1 passed, 0 skipped\n        PASS [   0.011s] guards::one',
        test: 'guards::one'
      }),
      {
        status: PASS_STATUS,
        output: '    Starting 1 test across 1 binary\n     Summary [   0.012s] 1 test run: 1 passed, 0 skipped\n        PASS [   0.011s] guards::one',
        match: 'one',
        passed: true
      }
    );
    assert.equal(
      nextestObservation({
        status: FAIL_STATUS,
        output: '     Summary [   0.000s] 0 tests run: 0 passed, 1 skipped',
        test: 'guards::one'
      }).match,
      'none'
    );
    assert.equal(
      nextestObservation({
        status: PASS_STATUS,
        output: '     Summary [   0.012s] 2 tests run: 2 passed, 0 skipped',
        test: 'guards::one'
      }).match,
      'several'
    );
  }
);

void test(
  'cargo test observations count only cargo\'s own run when a test runs itself in a child process',
  () => {
    const output = [
      'running 1 test',
      'running 1 test',
      'test guards::one ... ok',
      '',
      'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s',
      '',
      'test guards::one ... ok',
      '',
      'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s'
    ].join('\n');
    const observed = cargoTestObservation({
      status: PASS_STATUS,
      output,
      test: 'guards::one'
    });
    assert.equal(observed.match, 'one');
    assert.equal(observed.passed, true);
  }
);

void test(
  'cargo test observations read the summary counts and the printed name',
  () => {
    const one = cargoTestObservation({
      status: PASS_STATUS,
      output: 'running 1 test\ntest guards::one ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored',
      test: 'guards::one'
    });
    assert.equal(one.match, 'one');
    assert.equal(one.passed, true);
    assert.equal(
      cargoTestObservation({
        status: PASS_STATUS,
        output: 'running 0 tests\n\ntest result: ok. 0 passed; 0 failed',
        test: 'guards::one'
      }).match,
      'none'
    );
    assert.equal(
      cargoTestObservation({
        status: PASS_STATUS,
        output: 'running 2 tests\ntest guards::one ... ok\ntest guards::two ... ok',
        test: 'guards::one'
      }).match,
      'several'
    );
    assert.equal(
      cargoTestObservation({
        status: FAIL_STATUS,
        output: 'running 1 test\ntest module::guards::one ... FAILED\n\ntest result: FAILED. 0 passed; 1 failed',
        test: 'module::guards::one',
        nameInOutput: 'guards::one'
      }).passed,
      false
    );
  }
);
