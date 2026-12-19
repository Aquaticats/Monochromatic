#!/usr/bin/env node

/**
 Run the cargo-shadow test suite for the package tasks `test` and `test:push-check`.
 `test:push-check` is the push-checks workflow task: it accepts the left-out ending of a degraded run and reports
 status 0 after printing every left-out test and its reason, because Pants maps any nonzero task status to its own
 failure status. Every other ending keeps its own status.
 */

const { spawn, spawnSync } = await import('node:child_process')
const { mkdirSync, rmSync, writeFileSync } = await import('node:fs')
const { userInfo } = await import('node:os')
const { join } = await import('node:path')

// The line a test that cannot run prints: its panic opens with this, names the test between the brackets, and says why it did not
// run, so the answer comes from the tests themselves and no second copy of the route question can disagree with them.
const NOT_RUN = /cargo-shadow tests: not run \[([^\]]+)\]: ([^\n]*)/
const NOT_RUN_EVERYWHERE = /cargo-shadow tests: not run \[([^\]]+)\]: ([^\n]*)/g
// nextest leaves the failed part out of its summary when nothing failed.
const SUMMARY = /(\d+) tests run: (\d+) passed(?:, (\d+) failed)?, (\d+) skipped/
// The per-test lines of a nextest run: a line that says a test passed, failed or was retried.
const VERDICT = /^\s*(?:PASS|FAIL|LEAK|ABORT|SIGSEGV|SIGBUS|TIMEOUT|TRY \d+ (?:PASS|FAIL))\b/
// The question is a test, so its answer is a status: 0 when a scope can be had, nextest's failed-test status when this host has none,
// anything else when the question could not be asked at all (a build error, or a filter that names no test), which leaves nothing
// out.
const FAILED_TEST_STATUS = 100
// The status of a run that left tests out and failed none, so that no caller can read it as another ending. It is sysexits'
// EX_UNAVAILABLE (`/usr/include/sysexits.h`), whose meaning is that a support program this run needs is not here. Nothing else in
// play uses 69: a passed run is 0, this task's own error is 1, mise's own errors are 1 and 2, and nextest's own are 4 (no tests
// selected), 100 (a failed test) and 101 (a build failure).
// The project decided it on 2026-11-15 (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`), and issue 6439
// carries the change.
const TESTS_LEFT_OUT_STATUS = 69
// A captured run of the whole suite is larger than node's one-megabyte default, and a capture that overflows it kills the child, so
// every capture that is not streamed says how much it may hold.
const CAPTURE = { encoding: 'utf8', maxBuffer: 256 * 1024 * 1024 }
const QUESTION = 'cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope'
// The BUILD task `test.push-check` sets this marker: Pants answers any nonzero task status with its own failure
// status, so this one task accepts the left-out ending itself after printing every left-out test and its reason.
const acceptsLeftOut = process.env.CARGO_SHADOW_PUSH_CHECK === '1'

const text = (result) => (result.stdout ?? '') + (result.stderr ?? '')
const nextest = (args) => spawnSync('cargo', ['nextest', 'run', '--release', '--success-output=final', ...args], CAPTURE)
const totals = (output) => {
  const found = SUMMARY.exec(output)
  return found === null ? undefined : { ran: Number(found[1]), passed: Number(found[2]), failed: Number(found[3] ?? '0'), skipped: Number(found[4]) }
}
// Every ending names itself and the meaning of its status in words, because whoever reads only the status cannot tell a run of every
// test from a run that left tests out.
const ending = (status, meaning) => {
  console.error(`cargo-shadow tests: ending: ${meaning} (status ${status}).`)
}

// Where a failing run's whole output is kept: `target/test-runs` in this package, which the repository's `.gitignore` excludes, so a
// kept run outlives the terminal it was printed to and never lands in a commit. The messages of a red run are the evidence of what
// failed, and one run of this suite failed ten tests whose messages were piped through `tail` and lost (issue 6619).
const KEPT_DIRECTORY = 'target/test-runs'

// Keeps one run's output and answers the path it wrote. Standard output comes first and standard error after it, which is how the
// rest of this task reads a captured run, so a message that ties a failure to a stream stays with that stream's lines. Each call
// carries a role label so back-to-back writes in the same second (`discovery` then `report`) never overwrite each other.
const keep = (output, role) => {
  mkdirSync(KEPT_DIRECTORY, { recursive: true })
  const moment = new Date().toISOString().replaceAll(':', '').replace(/\..*$/, '')
  const path = join(process.cwd(), KEPT_DIRECTORY, `cargo-shadow-tests-${moment}-${process.pid}-${role}.log`)
  writeFileSync(path, output)
  return path
}

// The one run whose output reaches the terminal as it is written and is kept in full: `stdio: 'inherit'` shows a run that takes
// minutes but keeps nothing of it, and a capture printed at the end keeps it but hides the run while it happens.
// The two streams are collected apart, because every answer this task checks is read the way the captured runs are read.
const streamed = async (args) => {
  const child = spawn('cargo', ['nextest', 'run', '--release', '--success-output=final', ...args], { stdio: ['inherit', 'pipe', 'pipe'] })
  const gathered = { out: '', err: '' }
  child.stdout.setEncoding('utf8')
  child.stderr.setEncoding('utf8')
  child.stdout.on('data', (chunk) => {
    gathered.out += chunk
    process.stdout.write(chunk)
  })
  child.stderr.on('data', (chunk) => {
    gathered.err += chunk
    process.stderr.write(chunk)
  })
  const status = await new Promise((resolve) => {
    child.on('close', (code) => {
      resolve(code)
    })
    // A program that could not be started at all answers here and never closes, so this answers for it too: a task that waited for a
    // close that never comes would hang, and one that died on an unhandled event would keep nothing.
    child.on('error', (error) => {
      gathered.err += `cargo could not be started (${error})\n`
      resolve(1)
    })
  })
  return { status, stdout: gathered.out, stderr: gathered.err }
}

let ranSuite = false
let invokedAsScriptFile = false

const main = async () => {
  invokedAsScriptFile = process.argv[1]?.endsWith('test-suite.ts') ?? false
  const forwardedArguments = process.argv.slice(invokedAsScriptFile ? 2 : 1)
  if (forwardedArguments.length > 0) {
    console.error(`cargo-shadow test suite takes no arguments, but was given ${JSON.stringify(forwardedArguments.join(' '))} after --; none of its body ran. Remove the arguments.`)
    return 1
  }
  ranSuite = true
  // The question, asked alone: it is the guard every test that needs a delegated control group begins with.
  const asked = nextest(['-E', `test(=${QUESTION})`])
  const answer = text(asked)
  const refuse = (why, status) => {
    // Nothing is left out when the question itself did not answer: its own output is all there is to show, and a failing run keeps
    // it, because this output is the whole evidence of what a red run met.
    process.stderr.write(answer)
    console.error(why)
    if (status !== 0) {
      console.error(`cargo-shadow tests: the whole output of this failing run is in ${keep(answer, 'question')}`)
    }
    ending(status, 'no test was left out, because this task could not ask this host its question')
    return status
  }
  if (asked.status !== 0 && asked.status !== FAILED_TEST_STATUS) {
    return refuse(`the test task could not ask this host whether it can give the tests a delegated control group (status ${asked.status}); nothing was left out`, asked.status === null ? 1 : asked.status)
  }
  const answered = answer.split('\n').map((line) => { return NOT_RUN.exec(line.trim()); }).find((found) => { return found !== null && found[1] === QUESTION; })
  if (asked.status === FAILED_TEST_STATUS && answered === undefined) {
    return refuse(`the question failed (status ${asked.status}) without saying that this host cannot give it a delegated control group; nothing was left out`, asked.status)
  }

  if (asked.status === 0) {
    // The gate as it always was: every test runs, and a test that cannot get the scope it needs fails the run.
    const ran = await streamed(['--no-fail-fast'])
    const status = ran.status ?? 1
    if (status !== 0) {
      console.error(`\ncargo-shadow tests: the whole output of this failing run is in ${keep(text(ran), 'full')}`)
      ending(status, 'every test this host can run ran here, and at least one of them failed')
    } else {
      ending(status, 'every test this host can run ran here, and all of them passed')
    }
    return status
  }

  // This host has none. Which tests need one cannot be known without running them, and a run that lets them into its totals counts
  // them as passed, so the first run finds them and only its output is not reported. `cargo nextest list` knows their names but not
  // which of them needs a scope, so there is nothing cheaper to ask.
  console.error(`The reason, as the tests put it: ${answered[2].trim()}`)
  console.error('Looking for the tests that cannot run here, so this run can leave them out of its totals ...')
  const learned = nextest(['--no-fail-fast', '--failure-output=final'])
  const learnedText = text(learned)
  const notRun = [...new Set([...learnedText.matchAll(NOT_RUN_EVERYWHERE)].map((found) => { return found[1]; }))].sort()
  if (notRun.length === 0) {
    process.stderr.write(learnedText)
    console.error(`the question said this host cannot give a delegated control group, but no test said it did not run (status ${learned.status}); nothing was left out`)
    const status = learned.status === 0 || learned.status === null ? 1 : learned.status
    if (status !== 0) {
      console.error(`cargo-shadow tests: the whole output of this failing run is in ${keep(learnedText, 'discovery')}`)
    }
    ending(status, 'the tests this host cannot run were not found, so this run cannot say what it left out')
    return status
  }

  // The report run: the same suite with those tests left out by nextest's own filter, so its total counts the tests that ran.
  const filter = `not (${notRun.map((name) => { return `test(=${name})`; }).join(' | ')})`
  console.error(`${notRun.length} tests will not run here, and this run's totals are of the tests that ran:`)
  for (const name of notRun) {
    console.error(`  ${name}`)
  }
  const reported = nextest(['--no-fail-fast', '--failure-output=final', '-E', filter])
  process.stdout.write(reported.stdout ?? '')
  process.stderr.write(reported.stderr ?? '')
  const reportedText = text(reported)

  // The accounting is checked, not assumed: a status line that names a test which did not run, or a total that counts it, ends this
  // run red rather than reporting a pass nobody earned.
  const problems = []
  for (const line of reportedText.split('\n')) {
    if (!VERDICT.test(line)) {
      continue
    }
    for (const name of notRun) {
      if (line.includes(name)) {
        problems.push(`a status line reports a test that did not run: ${line.trim()}`)
      }
    }
  }
  const learnedTotals = totals(learnedText)
  const reportedTotals = totals(reportedText)
  if (learnedTotals === undefined) {
    problems.push('the run that looked for the tests this host cannot run printed no total')
  }
  if (reportedTotals === undefined) {
    problems.push('the report run printed no total')
  }
  if (learnedTotals !== undefined && reportedTotals !== undefined) {
    if (reportedTotals.ran !== learnedTotals.ran - notRun.length) {
      problems.push(`the report run counted ${reportedTotals.ran} tests as run, where the run before it ran ${learnedTotals.ran} and ${notRun.length} were left out`)
    }
    if (reportedTotals.ran !== reportedTotals.passed + reportedTotals.failed) {
      problems.push(`the report run counted ${reportedTotals.ran} tests as run, and ${reportedTotals.passed} passed plus ${reportedTotals.failed} failed`)
    }
    if (reportedTotals.skipped !== learnedTotals.skipped + notRun.length) {
      problems.push(`the report run counted ${reportedTotals.skipped} tests as skipped, where ${learnedTotals.skipped} were skipped before it and ${notRun.length} were left out`)
    }
  }
  if (problems.length > 0) {
    console.error(['', 'cargo-shadow tests: this run does not report, because its accounting is wrong:', ...problems.map((problem) => { return `  ${problem}`; }), ''].join('\n'))
    // Both runs of a degraded run are kept: the totals this check judged came from the first one, and only the second one was written
    // to the terminal, so one file alone is not the evidence of why the accounting failed.
    console.error(`cargo-shadow tests: the whole output of the run that looked for the tests this host cannot run is in ${keep(learnedText, 'discovery')}`)
    console.error(`cargo-shadow tests: the whole output of the report run is in ${keep(reportedText, 'report')}`)
    ending(1, "this task's own accounting did not check out, so it reports no run at all")
    return 1
  }
  console.error(
    [
      '',
      `cargo-shadow tests: ${reportedTotals.ran} tests ran here (${reportedTotals.passed} passed, ${reportedTotals.failed} failed), and nextest counted the ${notRun.length} that did not run as skipped, not as passed.`,
      'cargo-shadow tests: this run is a degraded run: it is no evidence for the tests named above.',
      '',
    ].join('\n'),
  )
  if (reported.status !== 0) {
    console.error(`cargo-shadow tests: the whole output of the run that looked for the tests this host cannot run is in ${keep(learnedText, 'discovery')}`)
    console.error(`cargo-shadow tests: the whole output of this failing run is in ${keep(reportedText, 'report')}`)
  }
  // The ending is the report run's own, except that a run which passed with tests left out ends with the left-out status: a failed
  // test keeps nextest's own status, and any other status nextest ended with is passed through unchanged.
  const status = reported.status === null ? 1 : reported.status
  if (status !== 0) {
    ending(status, 'the tests named above were left out, and some of the tests that ran failed, so this run ends as a failed test')
    return status
  }
  if (acceptsLeftOut) {
    ending(
      0,
      'the tests named above were left out, and none of the tests that ran failed; the push-check task accepts the left-out ending and reports status 0',
    )
    return 0
  }
  ending(
    TESTS_LEFT_OUT_STATUS,
    "the tests named above were left out, and none of the tests that ran failed; sysexits' EX_UNAVAILABLE says a support program these tests need is not here, so this is neither success nor a failed test, and a caller that can accept it must name this status itself",
  )
  return TESTS_LEFT_OUT_STATUS
}

const removeScratchFallback = () => {
  for (const parent of ['/var/tmp', '/dev/shm']) {
    rmSync(join(parent, `cargo-shadow-test-scratch-${userInfo().uid}`), { recursive: true, force: true })
  }
}

// The exit code is set and the script ends, never process.exit(): an exit taken while captured output is still queued loses it.
try {
  process.exitCode = await main()
} finally {
  if (ranSuite && invokedAsScriptFile) {
    removeScratchFallback()
  }
}
