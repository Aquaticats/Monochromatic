#!/usr/bin/env node

/**
 Run the cargo-shadow test suite for the package tasks `test` and `test:push-check`.
 `test:push-check` is the push-checks workflow task: it accepts the left-out ending of a degraded run and reports
 status 0 after printing every left-out test and its reason, because Pants maps any nonzero task status to its own
 failure status. Every other ending keeps its own status.
 */

const { spawn, spawnSync } = await import('node:child_process')
const { chmodSync, existsSync, lstatSync, mkdirSync, readdirSync, rmSync, writeFileSync } = await import('node:fs')
const { userInfo } = await import('node:os')
const { basename, join, resolve } = await import('node:path')

// The line a test that cannot run prints: its panic opens with this, names the test between the brackets, and says why it did not
// run, so the answer comes from the tests themselves and no second copy of the route question can disagree with them.
const NOT_RUN = /cargo-shadow tests: not run \[([^\]]+)\]: ([^\n]*)/
const NOT_RUN_EVERYWHERE = /cargo-shadow tests: not run \[([^\]]+)\]: ([^\n]*)/g
// A failed test's verdict line from nextest: the status, its time, its position in the run, the binary and the test name.
// A control that passes while printing the not-run wording as its own subject, and a helper a control starts whose output
// appears inside that control's output, both print the wording without a failed verdict of their own, so neither is a test
// this task leaves out. Only a name with a failed verdict of its own is one (issue 7132).
const FAILED_VERDICT = /^\s*(?:FAIL|TRY \d+ FAIL)\s+\[[^\]]*\]\s+\(\s*\d+\/\d+\)\s+\S+\s+(\S+)\s*$/
// nextest leaves the failed part out of its summary when nothing failed.
const SUMMARY = /(\d+) tests run: (\d+) passed(?: \([^)]*\))?(?:, (\d+) failed)?, (\d+) skipped/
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
// The BUILD task `test` sets this marker. The task then owns a disposable runtime directory (never the account's
// `/run/user/<uid>`) and no session bus for its host tests, and runs the tests that need a real user manager in a rootless
// podman container whose user manager and session bus are the container's own.
const OWN_RUNTIME = process.env.CARGO_SHADOW_TESTS_OWN_RUNTIME === '1'
const CONTAINER_IMAGE = 'docker.io/cachyos/cachyos-v4:latest'
const CONTAINER_TESTS_PATH = '/opt/cargo-shadow-tests'
const CONTAINER_PACKAGE_PATH = '/source/package/cargo-shadow/cli'
// The AppArmor profile of `/usr/bin/systemd-run` allows executing `/opt/*/**`; a test fixture under that path can be started by
// `systemd-run --scope`, as every test that needs a delegated control group starts its program.
// 300 s per contained test: ten times the 30.741 s longest test in the host run of 2026-12-19 recorded in the package README,
// which bounds a test that never ends inside the task's 1,800 s timeout.
const CONTAINER_TEST_TIMEOUT_MS = 300_000
// How long one podman client call may take; the container's own bounds are the cpus, memory, pids and disk weight it is given.
const CONTAINER_COMMAND_TIMEOUT_MS = 120_000
let hostEnvironment = process.env
let disposableRuntime = undefined
const QUESTION = 'cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope'
// The BUILD task `test.push-check` sets this marker: Pants answers any nonzero task status with its own failure
// status, so this one task accepts the left-out ending itself after printing every left-out test and its reason.
const acceptsLeftOut = process.env.CARGO_SHADOW_PUSH_CHECK === '1'

const text = (result) => (result.stdout ?? '') + (result.stderr ?? '')
const nextest = (args) => spawnSync('cargo', ['nextest', 'run', '--release', '--success-output=final', ...args], { ...CAPTURE, env: hostEnvironment })
const totals = (output) => {
  const found = SUMMARY.exec(output)
  return found === null ? undefined : { ran: Number(found[1]), passed: Number(found[2]), failed: Number(found[3] ?? '0'), skipped: Number(found[4]) }
}
// The tests this run reported as failed and that printed the not-run line for themselves, sorted and without duplicates.
// A not-run line from a test that passed, or from a process that is not a test nextest counted as failed, names no test to leave
// out: collecting it would report a passed control as skipped and unbalance the accounting against the totals nextest printed.
const notRunOfFailedTests = (output) => {
  const failed = new Set()
  for (const line of output.split('\n')) {
    const found = FAILED_VERDICT.exec(line)
    if (found !== null) {
      failed.add(found[1])
    }
  }
  return [...new Set([...output.matchAll(NOT_RUN_EVERYWHERE)].map((found) => found[1]).filter((name) => failed.has(name)))].sort()
}
// A push check does not accept a test left out because the host's cgroup subtree does not enable the io controller: the
// workflow gives the runner's user manager the io controller, and a later run that leaves such a test out must turn the
// push check red, while the suite's own not-run rule still names it and says why.
const IO_CONTROLLER_LEFT_OUT = 'does not enable the io controller'
const reasonOfNotRunTest = ({ output, name }) => {
  for (const found of output.matchAll(NOT_RUN_EVERYWHERE)) {
    if (found[1] === name) {
      return found[2]
    }
  }
  return ''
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

// Gives the host tests a runtime directory of this run's own under `target/test-runs`, and removes the account's session bus
// from the environment they are started with. The tests that need a user manager then fail their question and run in a
// container, never on this account's session.
const prepareOwnRuntime = () => {
  if (!OWN_RUNTIME) {
    return
  }
  mkdirSync(KEPT_DIRECTORY, { recursive: true })
  disposableRuntime = join(process.cwd(), KEPT_DIRECTORY, `cargo-shadow-tests-runtime-${Date.now()}-${process.pid}`)
  mkdirSync(disposableRuntime, { recursive: true, mode: 0o700 })
  hostEnvironment = { ...process.env, XDG_RUNTIME_DIR: disposableRuntime }
  delete hostEnvironment.DBUS_SESSION_BUS_ADDRESS
}

// Ends the Podman pause process that a test left for the run's own runtime folder, before that folder is deleted: once it is
// gone, no `pause.pid` names the process and it would stay until a `podman-lean` pass judged it. The judgement is the one of `podman-lean`
// (`package/podman/lean/src/pause_processes.rs`), which keeps a process that anything else still stands beside. A folder without a `pause.pid`
// has none, and then nothing is started. The program runs with this account's own environment, not the folder's.
const endOwnPauseProcess = () => {
  if (!existsSync(join(disposableRuntime, 'libpod', 'tmp', 'pause.pid'))) {
    return
  }
  const ended = spawnSync('cargo', ['run', '--release', '--quiet', '--manifest-path', '../../podman/lean/Cargo.toml', '--', 'end-pause-process', '--runtime-folder', disposableRuntime], { stdio: 'inherit' })
  if (ended.error !== undefined || ended.status !== 0) {
    console.error(`cargo-shadow tests: the Podman pause process of ${disposableRuntime} was not ended (${ended.error ?? `status ${ended.status}`}); \`podman-lean\` judges it once it is an hour old.`)
  }
}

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
  const child = spawn('cargo', ['nextest', 'run', '--release', '--success-output=final', ...args], { env: hostEnvironment, stdio: ['inherit', 'pipe', 'pipe'] })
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

// Runs the tests the host left out in a rootless podman container whose system manager is PID 1 and whose user manager,
// runtime directory and session bus are the container's own. Its cgroup namespace root has `cgroup.kill`, so the weak-path
// control that stands in for a kernel without it accepts the name check as well. Every test runs as its own `systemd-run --user`
// service under that user manager, so no test uses this account's manager or session bus.
const runContained = (notRun) => {
  const fail = (why) => {
    return { unavailable: why }
  }
  const listing = spawnSync('cargo', ['nextest', 'list', '--release', '--message-format', 'json'], { ...CAPTURE, env: hostEnvironment })
  if (listing.error || listing.status !== 0) {
    return fail(`cargo nextest list failed (${listing.error ?? listing.stderr ?? `status ${listing.status}`})`)
  }
  let listed
  try {
    listed = JSON.parse(listing.stdout ?? '')
  } catch (error) {
    return fail(`cargo nextest list did not write JSON (${error})`)
  }
  const suites = Object.values(listed['rust-suites'] ?? {})
  const groups = new Map()
  for (const name of notRun) {
    let binary
    for (const suite of suites) {
      if (suite.testcases !== undefined && Object.hasOwn(suite.testcases, name)) {
        binary = suite['binary-path']
        break
      }
    }
    if (binary === undefined) {
      return fail(`cargo nextest list named no binary for ${name}`)
    }
    const names = groups.get(binary) ?? []
    names.push(name)
    groups.set(binary, names)
  }
  const buildMeta = listed['rust-build-meta'] ?? {}
  const targetDirectory = buildMeta['target-directory'] ?? join(process.cwd(), 'target')
  let cargoBinary
  for (const entries of Object.values(buildMeta['non-test-binaries'] ?? {})) {
    for (const entry of entries ?? []) {
      if (entry.name === 'cargo-shadow' && typeof entry.path === 'string') {
        cargoBinary = join(targetDirectory, entry.path)
      }
    }
  }
  if (cargoBinary === undefined) {
    cargoBinary = join(process.cwd(), 'target', 'release', 'cargo-shadow')
  }
  const worktreeRoot = resolve(process.cwd(), '..', '..', '..')
  const container = `cargo-shadow-tests-${process.pid}-${Date.now()}`
  const podman = (args, options = {}) => {
    return spawnSync('podman', args, { encoding: 'utf8', maxBuffer: CAPTURE.maxBuffer, timeout: CONTAINER_COMMAND_TIMEOUT_MS, ...options })
  }
  const entrypoint = [
    'mkdir -p /etc/systemd/system/dbus-broker.service.d /etc/systemd/user/dbus-broker.service.d /home/tester',
    'printf "[Service]\\nType=notify\\nExecStart=\\nExecStart=/usr/bin/dbus-daemon --system --address=systemd: --nofork --nopidfile --systemd-activation --syslog-only\\n" > /etc/systemd/system/dbus-broker.service.d/probe.conf',
    'printf "[Service]\\nType=notify\\nExecStart=\\nExecStart=/usr/bin/dbus-daemon --session --address=systemd: --nofork --nopidfile --systemd-activation --syslog-only\\n" > /etc/systemd/user/dbus-broker.service.d/probe.conf',
    'printf "%s\\n" "tester:x:1000:1000::/home/tester:/bin/bash" >> /etc/passwd',
    'printf "%s\\n" "tester:x:1000:" >> /etc/group',
    'printf "%s\\n" "tester:!::0:::::" >> /etc/shadow',
    'chown 1000:1000 /home/tester',
    'exec /usr/lib/systemd/systemd',
  ].join('; ')
  try {
    const created = podman([
      'run', '--rm', '--detach', '--name', container, '--systemd=always',
      '--cpus=4', '--memory=6g', '--pids-limit=8192', '--blkio-weight=10',
      '--security-opt', 'label=disable', '--network=none', '--entrypoint', '/bin/sh',
      '--volume', `${worktreeRoot}:/source:ro`, CONTAINER_IMAGE, '-c', entrypoint,
    ])
    if (created.error || created.status !== 0) {
      return fail(`podman could not start the container (${created.error ?? (created.stderr || created.stdout)})`)
    }
    let managerState = ''
    for (let attempt = 0; attempt < 100; attempt += 1) {
      const state = podman(['exec', container, 'systemctl', 'is-system-running'])
      managerState = (state.stdout ?? '').trim()
      if (managerState === 'running' || managerState === 'degraded') {
        break
      }
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 200)
    }
    if (managerState !== 'running' && managerState !== 'degraded') {
      return fail(`the container's system manager never came up (it answered ${JSON.stringify(managerState)})`)
    }
    const prepared = podman(['exec', container, 'mkdir', '--parents', `${CONTAINER_TESTS_PATH}/out/deps`, `${CONTAINER_TESTS_PATH}/home`, `${CONTAINER_TESTS_PATH}/tmp`])
    if (prepared.error || prepared.status !== 0) {
      return fail(`the container's test folder could not be made (${prepared.error ?? prepared.stderr})`)
    }
    for (const binary of groups.keys()) {
      const copied = podman(['cp', binary, `${container}:${CONTAINER_TESTS_PATH}/out/deps/${basename(binary)}`])
      if (copied.error || copied.status !== 0) {
        return fail(`a test binary could not be copied into the container (${copied.error ?? copied.stderr})`)
      }
    }
    const copiedCargo = podman(['cp', cargoBinary, `${container}:${CONTAINER_TESTS_PATH}/cargo-shadow`])
    if (copiedCargo.error || copiedCargo.status !== 0) {
      return fail(`the built cargo-shadow could not be copied into the container (${copiedCargo.error ?? copiedCargo.stderr})`)
    }
    const setupScript = [
      'set -e',
      `chown -R tester:tester ${CONTAINER_TESTS_PATH}`,
      `chmod 755 ${CONTAINER_TESTS_PATH} ${CONTAINER_TESTS_PATH}/out ${CONTAINER_TESTS_PATH}/out/deps ${CONTAINER_TESTS_PATH}/cargo-shadow`,
      'install -d -m 700 -o 1000 -g 1000 /run/user/1000',
      `runuser -u tester -- env HOME=${CONTAINER_TESTS_PATH}/home /usr/sbin/dbus-daemon --session --address=unix:path=/run/user/1000/bus --nofork --nopidfile --syslog-only --fork`,
      `systemd-run --unit=user-manager-1000 --property=User=1000 --property=Group=1000 --property=Delegate=yes --property=DelegateSubgroup=init.scope --property=Slice=user-1000.slice --property=Environment=HOME=${CONTAINER_TESTS_PATH}/home --property=Environment=XDG_RUNTIME_DIR=/run/user/1000 --property=Environment=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus /usr/lib/systemd/systemd --user`,
      'for i in $(seq 1 200); do [ -S /run/user/1000/systemd/private ] && break; sleep 0.1; done',
      'test -S /run/user/1000/systemd/private',
      `runuser -u tester -- env HOME=${CONTAINER_TESTS_PATH}/home XDG_RUNTIME_DIR=/run/user/1000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus systemctl --user --no-ask-password is-system-running --wait || true`,
    ].join('\n')
    const setup = podman(['exec', container, 'bash', '-c', setupScript])
    if (setup.error || setup.status !== 0) {
      return fail(`the container's user manager did not start (${setup.error ?? (setup.stderr || setup.stdout)})`)
    }
    let passed = 0
    let failed = 0
    let leftOut = 0
    const failures = []
    let index = 0
    for (const [binary, names] of groups) {
      const insideBinary = `${CONTAINER_TESTS_PATH}/out/deps/${basename(binary)}`
      for (const name of names) {
        index += 1
        const unit = `cargo-shadow-test-${process.pid}-${index}`
        const result = podman([
          'exec', '--user', '1000', container, 'env',
          `HOME=${CONTAINER_TESTS_PATH}/home`,
          'XDG_RUNTIME_DIR=/run/user/1000',
          'DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus',
          'systemd-run', '--user', `--unit=${unit}`, '--wait', '--pipe', '--collect', '--quiet',
          `--property=WorkingDirectory=${CONTAINER_PACKAGE_PATH}`,
          `--setenv=HOME=${CONTAINER_TESTS_PATH}/home`,
          '--setenv=XDG_RUNTIME_DIR=/run/user/1000',
          '--setenv=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus',
          `--setenv=CARGO_MANIFEST_DIR=${CONTAINER_PACKAGE_PATH}`,
          `--setenv=CARGO_TARGET_TMPDIR=${CONTAINER_TESTS_PATH}/tmp`,
          `--setenv=NEXTEST_BIN_EXE_cargo_shadow=${CONTAINER_TESTS_PATH}/cargo-shadow`,
          insideBinary, '--exact', '--test-threads=1', name,
        ], { timeout: CONTAINER_TEST_TIMEOUT_MS })
        if (result.error || result.status !== 0) {
          // What: whether the contained test named itself as one this host cannot give its fixture.
          // Why: a container without strace or file modes must count it skipped for the reason, not as a failure (issue 7132).
          const unavailable = [...text(result).matchAll(NOT_RUN_EVERYWHERE)].find((found) => { return found[1] === name; })
          if (unavailable !== undefined) {
            console.error(`cargo-shadow tests: container could not run ${name} because ${unavailable[2]}`)
            leftOut += 1
          } else {
            failed += 1
            failures.push(`=== ${name} (status ${result.status ?? result.error}) ===\n${text(result)}`)
          }
        } else {
          passed += 1
        }
      }
    }
    return { ran: passed + failed, passed, failed, leftOut, failures: failures.join('\n') }
  } catch (error) {
    return fail(`the contained run threw (${error})`)
  } finally {
    podman(['stop', '--time', '10', container], { timeout: 60_000 })
    podman(['rm', '--force', container], { timeout: 60_000 })
  }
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
  prepareOwnRuntime()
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

  // The output of the run that found the tests this host cannot run, and their names.
  let learnedText = ''
  let notRun: string[] = []
  if (asked.status === 0) {
    // The gate as it always was: every test runs; a test that cannot get the fixture it needs names itself and what is missing.
    const ran = await streamed(['--no-fail-fast'])
    const ranText = text(ran)
    const status = ran.status ?? 1
    if (status === 0) {
      ending(status, 'every test this host can run ran here, and all of them passed')
      return status
    }
    // What: the tests this run named as not run, which a second run leaves out of its totals.
    // Why: a host can give a delegated scope and still lack strace, file modes or a file system feature (issue 7132).
    const named = notRunOfFailedTests(ranText)
    if (named.length === 0) {
      console.error(`\ncargo-shadow tests: the whole output of this failing run is in ${keep(ranText, 'full')}`)
      ending(status, 'every test this host can run ran here, and at least one of them failed')
      return status
    }
    console.error('Looking for the tests that cannot run here, so this run can leave them out of its totals ...')
    learnedText = ranText
    notRun = named
  } else {
    // This host has none. Which tests need one cannot be known without running them, and a run that lets them into its totals counts
    // them as passed, so the first run finds them and only its output is not reported. `cargo nextest list` knows their names but not
    // which of them needs a scope, so there is nothing cheaper to ask.
    console.error(`The reason, as the tests put it: ${answered[2].trim()}`)
    console.error('Looking for the tests that cannot run here, so this run can leave them out of its totals ...')
    const learned = nextest(['--no-fail-fast', '--failure-output=final'])
    learnedText = text(learned)
    notRun = notRunOfFailedTests(learnedText)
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
  }

  // The report run: the same suite with those tests left out by nextest's own filter, so its total counts the tests that ran.
  const filter = `not (${notRun.map((name) => { return `test(=${name})`; }).join(' | ')})`
  if (OWN_RUNTIME) {
    console.error(`${notRun.length} tests will not run on the host, and a container with its own user manager will run them:`)
  } else {
    console.error(`${notRun.length} tests will not run here, and this run's totals are of the tests that ran:`)
  }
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
  if (reported.status === 0 && OWN_RUNTIME) {
    const contained = runContained(notRun)
    if (contained.unavailable === undefined) {
      if (contained.failed > 0) {
        process.stderr.write(`${contained.failures}\n`)
        console.error(`cargo-shadow tests: the whole output of this failing contained run is in ${keep(contained.failures, 'contained')}`)
        ending(FAILED_TEST_STATUS, 'the tests that need a user manager ran in a container and at least one of them failed')
        return FAILED_TEST_STATUS
      }
      const combinedRan = reportedTotals.ran + contained.ran
      const combinedPassed = reportedTotals.passed + contained.passed
      const combinedSkipped = reportedTotals.skipped - notRun.length + contained.leftOut
      console.error(
        [
          '',
          `cargo-shadow tests: ${combinedRan} tests ran (${reportedTotals.ran} on the host and ${contained.ran} in a container with its own user manager): ${combinedPassed} passed, 0 failed, ${combinedSkipped} skipped.`,
          '',
        ].join('\n'),
      )
      if (contained.leftOut > 0) {
        ending(
          acceptsLeftOut ? 0 : TESTS_LEFT_OUT_STATUS,
          'the tests named above were left out on the host, and some of them in the container said what they lack too; nothing that ran failed',
        )
        return acceptsLeftOut ? 0 : TESTS_LEFT_OUT_STATUS
      }
      ending(0, 'every test this host can run ran here or in a container with its own user manager, and all of them passed')
      return 0
    }
    console.error(`cargo-shadow tests: the tests named above could not be run in a container either: ${contained.unavailable}`)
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
    const ioControllerLeftOut = notRun.filter((name) => reasonOfNotRunTest({ output: learnedText, name }).includes(IO_CONTROLLER_LEFT_OUT))
    if (ioControllerLeftOut.length > 0) {
      console.error(`cargo-shadow tests: the push-check task does not accept a test left out because this host's user manager does not enable the io controller: ${ioControllerLeftOut.join(', ')}`)
      ending(
        TESTS_LEFT_OUT_STATUS,
        'the tests named above were left out because this host\'s user manager does not enable the io controller, so the push-check task ends with the left-out status instead of accepting it',
      )
      return TESTS_LEFT_OUT_STATUS
    }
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

// Removes a folder the tests filled. A test closes a folder on purpose and may end without opening it again, and a closed folder
// keeps its entries, so every folder is opened first. What stays all the same is named on standard error and changes no status:
// a run whose tests all passed once ended red because this removal met such a folder (GitHub run 51676775232, 2026-12-24).
const removeWhatTheTestsLeft = (folder) => {
  const closed = lstatSync(folder, { throwIfNoEntry: false })?.isDirectory() === true ? [folder] : []
  while (closed.length > 0) {
    const opened = closed.pop()
    try {
      chmodSync(opened, 0o700)
      for (const entry of readdirSync(opened, { withFileTypes: true })) {
        // An entry that is a link to a folder answers false here, so nothing outside the folder is opened.
        if (entry.isDirectory()) {
          closed.push(join(opened, entry.name))
        }
      }
    } catch (error) {
      console.error(`cargo-shadow tests: ${opened} could not be opened for its removal (${error})`)
    }
  }
  try {
    rmSync(folder, { recursive: true, force: true })
  } catch (error) {
    console.error(`cargo-shadow tests: ${folder} stays behind (${error}); it says nothing about the tests`)
  }
}

const removeScratchFallback = () => {
  for (const parent of ['/var/tmp', '/dev/shm']) {
    removeWhatTheTestsLeft(join(parent, `cargo-shadow-test-scratch-${userInfo().uid}`))
  }
}

// The exit code is set and the script ends, never process.exit(): an exit taken while captured output is still queued loses it.
try {
  process.exitCode = await main()
} finally {
  if (disposableRuntime !== undefined) {
    endOwnPauseProcess()
    removeWhatTheTestsLeft(disposableRuntime)
  }
  if (ranSuite && invokedAsScriptFile) {
    removeScratchFallback()
  }
}
