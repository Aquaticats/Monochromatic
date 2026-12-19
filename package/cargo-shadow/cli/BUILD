# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/cargo-shadow/cli:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:build:debug
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build.debug",
    runnable="//:cargo",
    args=["build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint",
    runnable="//:cargo",
    args=["check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--release", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:format:clippy
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.clippy",
    runnable="//:cargo",
    args=["clippy", "--fix", "--allow-dirty", "--allow-staged"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:format:rust
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:cargo",
    args=["fmt"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { spawn, spawnSync } = await import('node:child_process')\nconst { mkdirSync, writeFileSync } = await import('node:fs')\nconst { join } = await import('node:path')\n\n// The line a test that cannot run prints: its panic opens with this, names the test between the brackets, and says why it did not\n// run, so the answer comes from the tests themselves and no second copy of the route question can disagree with them.\nconst NOT_RUN = /cargo-shadow tests: not run \\[([^\\]]+)\\]: ([^\\n]*)/\nconst NOT_RUN_EVERYWHERE = /cargo-shadow tests: not run \\[([^\\]]+)\\]: ([^\\n]*)/g\n// nextest leaves the failed part out of its summary when nothing failed.\nconst SUMMARY = /(\\d+) tests run: (\\d+) passed(?:, (\\d+) failed)?, (\\d+) skipped/\n// The per-test lines of a nextest run: a line that says a test passed, failed or was retried.\nconst VERDICT = /^\\s*(?:PASS|FAIL|LEAK|ABORT|SIGSEGV|SIGBUS|TIMEOUT|TRY \\d+ (?:PASS|FAIL))\\b/\n// The question is a test, so its answer is a status: 0 when a scope can be had, nextest's failed-test status when this host has none,\n// anything else when the question could not be asked at all (a build error, or a filter that names no test), which leaves nothing\n// out.\nconst FAILED_TEST_STATUS = 100\n// The status of a run that left tests out and failed none, so that no caller can read it as another ending. It is sysexits'\n// EX_UNAVAILABLE (`/usr/include/sysexits.h`), whose meaning is that a support program this run needs is not here. Nothing else in\n// play uses 69: a passed run is 0, this task's own error is 1, mise's own errors are 1 and 2, and nextest's own are 4 (no tests\n// selected), 100 (a failed test) and 101 (a build failure).\n// The project decided it on 2026-11-15 (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`), and issue 6439\n// carries the change.\nconst TESTS_LEFT_OUT_STATUS = 69\n// A captured run of the whole suite is larger than node's one-megabyte default, and a capture that overflows it kills the child, so\n// every capture that is not streamed says how much it may hold.\nconst CAPTURE = { encoding: 'utf8', maxBuffer: 256 * 1024 * 1024 }\nconst QUESTION = 'cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope'\n\nconst text = (result) => (result.stdout ?? '') + (result.stderr ?? '')\nconst nextest = (args) => spawnSync('cargo', ['nextest', 'run', '--release', ...args], CAPTURE)\nconst totals = (output) => {\n  const found = SUMMARY.exec(output)\n  return found === null ? undefined : { ran: Number(found[1]), passed: Number(found[2]), failed: Number(found[3] ?? '0'), skipped: Number(found[4]) }\n}\n// Every ending names itself and the meaning of its status in words, because whoever reads only the status cannot tell a run of every\n// test from a run that left tests out.\nconst ending = (status, meaning) => {\n  console.error(`cargo-shadow tests: ending: ${meaning} (status ${status}).`)\n}\n\n// Where a failing run's whole output is kept: `target/test-runs` in this package, which the repository's `.gitignore` excludes, so a\n// kept run outlives the terminal it was printed to and never lands in a commit. The messages of a red run are the evidence of what\n// failed, and one run of this suite failed ten tests whose messages were piped through `tail` and lost (issue 6619).\nconst KEPT_DIRECTORY = 'target/test-runs'\n\n// Keeps one run's output and answers the path it wrote. Standard output comes first and standard error after it, which is how the\n// rest of this task reads a captured run, so a message that ties a failure to a stream stays with that stream's lines. Each call\n// carries a role label so back-to-back writes in the same second (`discovery` then `report`) never overwrite each other.\nconst keep = (output, role) => {\n  mkdirSync(KEPT_DIRECTORY, { recursive: true })\n  const moment = new Date().toISOString().replaceAll(':', '').replace(/\\..*$/, '')\n  const path = join(process.cwd(), KEPT_DIRECTORY, `cargo-shadow-tests-${moment}-${process.pid}-${role}.log`)\n  writeFileSync(path, output)\n  return path\n}\n\n// The one run whose output reaches the terminal as it is written and is kept in full: `stdio: 'inherit'` shows a run that takes\n// minutes but keeps nothing of it, and a capture printed at the end keeps it but hides the run while it happens.\n// The two streams are collected apart, because every answer this task checks is read the way the captured runs are read.\nconst streamed = async (args) => {\n  const child = spawn('cargo', ['nextest', 'run', '--release', ...args], { stdio: ['inherit', 'pipe', 'pipe'] })\n  const gathered = { out: '', err: '' }\n  child.stdout.setEncoding('utf8')\n  child.stderr.setEncoding('utf8')\n  child.stdout.on('data', (chunk) => {\n    gathered.out += chunk\n    process.stdout.write(chunk)\n  })\n  child.stderr.on('data', (chunk) => {\n    gathered.err += chunk\n    process.stderr.write(chunk)\n  })\n  const status = await new Promise((resolve) => {\n    child.on('close', (code) => {\n      resolve(code)\n    })\n    // A program that could not be started at all answers here and never closes, so this answers for it too: a task that waited for a\n    // close that never comes would hang, and one that died on an unhandled event would keep nothing.\n    child.on('error', (error) => {\n      gathered.err += `cargo could not be started (${error})\\n`\n      resolve(1)\n    })\n  })\n  return { status, stdout: gathered.out, stderr: gathered.err }\n}\n\nconst main = async () => {\n  // The question, asked alone: it is the guard every test that needs a delegated control group begins with.\n  const asked = nextest(['-E', `test(=${QUESTION})`])\n  const answer = text(asked)\n  const refuse = (why, status) => {\n    // Nothing is left out when the question itself did not answer: its own output is all there is to show, and a failing run keeps\n    // it, because this output is the whole evidence of what a red run met.\n    process.stderr.write(answer)\n    console.error(why)\n    if (status !== 0) {\n      console.error(`cargo-shadow tests: the whole output of this failing run is in ${keep(answer, 'question')}`)\n    }\n    ending(status, 'no test was left out, because this task could not ask this host its question')\n    return status\n  }\n  if (asked.status !== 0 && asked.status !== FAILED_TEST_STATUS) {\n    return refuse(`the test task could not ask this host whether it can give the tests a delegated control group (status ${asked.status}); nothing was left out`, asked.status === null ? 1 : asked.status)\n  }\n  const answered = answer.split('\\n').map((line) => { return NOT_RUN.exec(line.trim()); }).find((found) => { return found !== null && found[1] === QUESTION; })\n  if (asked.status === FAILED_TEST_STATUS && answered === undefined) {\n    return refuse(`the question failed (status ${asked.status}) without saying that this host cannot give it a delegated control group; nothing was left out`, asked.status)\n  }\n\n  if (asked.status === 0) {\n    // The gate as it always was: every test runs, and a test that cannot get the scope it needs fails the run.\n    const ran = await streamed(['--no-fail-fast'])\n    const status = ran.status ?? 1\n    if (status !== 0) {\n      console.error(`\\ncargo-shadow tests: the whole output of this failing run is in ${keep(text(ran), 'full')}`)\n      ending(status, 'every test this host can run ran here, and at least one of them failed')\n    } else {\n      ending(status, 'every test this host can run ran here, and all of them passed')\n    }\n    return status\n  }\n\n  // This host has none. Which tests need one cannot be known without running them, and a run that lets them into its totals counts\n  // them as passed, so the first run finds them and only its output is not reported. `cargo nextest list` knows their names but not\n  // which of them needs a scope, so there is nothing cheaper to ask.\n  console.error(`The reason, as the tests put it: ${answered[2].trim()}`)\n  console.error('Looking for the tests that cannot run here, so this run can leave them out of its totals ...')\n  const learned = nextest(['--no-fail-fast', '--failure-output=final'])\n  const learnedText = text(learned)\n  const notRun = [...new Set([...learnedText.matchAll(NOT_RUN_EVERYWHERE)].map((found) => { return found[1]; }))].sort()\n  if (notRun.length === 0) {\n    process.stderr.write(learnedText)\n    console.error(`the question said this host cannot give a delegated control group, but no test said it did not run (status ${learned.status}); nothing was left out`)\n    const status = learned.status === 0 || learned.status === null ? 1 : learned.status\n    if (status !== 0) {\n      console.error(`cargo-shadow tests: the whole output of this failing run is in ${keep(learnedText, 'discovery')}`)\n    }\n    ending(status, 'the tests this host cannot run were not found, so this run cannot say what it left out')\n    return status\n  }\n\n  // The report run: the same suite with those tests left out by nextest's own filter, so its total counts the tests that ran.\n  const filter = `not (${notRun.map((name) => { return `test(=${name})`; }).join(' | ')})`\n  console.error(`${notRun.length} tests will not run here, and this run's totals are of the tests that ran:`)\n  for (const name of notRun) {\n    console.error(`  ${name}`)\n  }\n  const reported = nextest(['--no-fail-fast', '--failure-output=final', '-E', filter])\n  process.stdout.write(reported.stdout ?? '')\n  process.stderr.write(reported.stderr ?? '')\n  const reportedText = text(reported)\n\n  // The accounting is checked, not assumed: a status line that names a test which did not run, or a total that counts it, ends this\n  // run red rather than reporting a pass nobody earned.\n  const problems = []\n  for (const line of reportedText.split('\\n')) {\n    if (!VERDICT.test(line)) {\n      continue\n    }\n    for (const name of notRun) {\n      if (line.includes(name)) {\n        problems.push(`a status line reports a test that did not run: ${line.trim()}`)\n      }\n    }\n  }\n  const learnedTotals = totals(learnedText)\n  const reportedTotals = totals(reportedText)\n  if (learnedTotals === undefined) {\n    problems.push('the run that looked for the tests this host cannot run printed no total')\n  }\n  if (reportedTotals === undefined) {\n    problems.push('the report run printed no total')\n  }\n  if (learnedTotals !== undefined && reportedTotals !== undefined) {\n    if (reportedTotals.ran !== learnedTotals.ran - notRun.length) {\n      problems.push(`the report run counted ${reportedTotals.ran} tests as run, where the run before it ran ${learnedTotals.ran} and ${notRun.length} were left out`)\n    }\n    if (reportedTotals.ran !== reportedTotals.passed + reportedTotals.failed) {\n      problems.push(`the report run counted ${reportedTotals.ran} tests as run, and ${reportedTotals.passed} passed plus ${reportedTotals.failed} failed`)\n    }\n    if (reportedTotals.skipped !== learnedTotals.skipped + notRun.length) {\n      problems.push(`the report run counted ${reportedTotals.skipped} tests as skipped, where ${learnedTotals.skipped} were skipped before it and ${notRun.length} were left out`)\n    }\n  }\n  if (problems.length > 0) {\n    console.error(['', 'cargo-shadow tests: this run does not report, because its accounting is wrong:', ...problems.map((problem) => { return `  ${problem}`; }), ''].join('\\n'))\n    // Both runs of a degraded run are kept: the totals this check judged came from the first one, and only the second one was written\n    // to the terminal, so one file alone is not the evidence of why the accounting failed.\n    console.error(`cargo-shadow tests: the whole output of the run that looked for the tests this host cannot run is in ${keep(learnedText, 'discovery')}`)\n    console.error(`cargo-shadow tests: the whole output of the report run is in ${keep(reportedText, 'report')}`)\n    ending(1, \"this task's own accounting did not check out, so it reports no run at all\")\n    return 1\n  }\n  console.error(\n    [\n      '',\n      `cargo-shadow tests: ${reportedTotals.ran} tests ran here (${reportedTotals.passed} passed, ${reportedTotals.failed} failed), and nextest counted the ${notRun.length} that did not run as skipped, not as passed.`,\n      'cargo-shadow tests: this run is a degraded run: it is no evidence for the tests named above.',\n      '',\n    ].join('\\n'),\n  )\n  if (reported.status !== 0) {\n    console.error(`cargo-shadow tests: the whole output of the run that looked for the tests this host cannot run is in ${keep(learnedText, 'discovery')}`)\n    console.error(`cargo-shadow tests: the whole output of this failing run is in ${keep(reportedText, 'report')}`)\n  }\n  // The ending is the report run's own, except that a run which passed with tests left out ends with the left-out status: a failed\n  // test keeps nextest's own status, and any other status nextest ended with is passed through unchanged.\n  const status = reported.status === null ? 1 : reported.status\n  if (status !== 0) {\n    ending(status, 'the tests named above were left out, and some of the tests that ran failed, so this run ends as a failed test')\n    return status\n  }\n  ending(\n    TESTS_LEFT_OUT_STATUS,\n    \"the tests named above were left out, and none of the tests that ran failed; sysexits' EX_UNAVAILABLE says a support program these tests need is not here, so this is neither success nor a failed test, and a caller that can accept it must name this status itself\",\n  )\n  return TESTS_LEFT_OUT_STATUS\n}\n\n// The exit code is set and the script ends, never process.exit(): an exit taken while captured output is still queued loses it.\nprocess.exitCode = await main()\n// mise appends extra task arguments to the end of this script, where they would be read as TypeScript, so this task takes no arguments."],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:package
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="package",
    runnable="//:cargo",
    args=["package"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:publish:dry-run
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="publish.dry-run",
    runnable="//:cargo",
    args=["publish", "--dry-run"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "USER", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/cargo-shadow/cli:release
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="release",
    runnable="//:node",
    args=["../../crate-release/cli/bin/dispatch-release.ts", "--crate", "monochromatic-cargo-shadow"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "USER", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/cargo-shadow/cli:release:wait
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="release.wait",
    runnable="//:node",
    args=["../../crate-release/cli/bin/await-release.ts", "--crate", "monochromatic-cargo-shadow", "--asset-template", "{crate}-{version}-x86_64-unknown-linux-gnu.tar.gz", "--asset-template", "{crate}-{version}-aarch64-unknown-linux-gnu.tar.gz", "--asset-template", "{crate}-{version}-x86_64-unknown-linux-musl.tar.gz", "--asset-template", "{crate}-{version}-aarch64-unknown-linux-musl.tar.gz", "--asset-template", "{crate}-{version}-sha256sums.txt"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "USER", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/cargo-shadow/cli:publish
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="publish",
    runnable="//:cargo",
    args=["publish"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "USER", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/cargo-shadow/cli:test:prepare-archive
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.prepare-archive",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nimport { mkdirSync } from 'node:fs'\nmkdirSync('target/verification', { recursive: true })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:test:archive
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.archive",
    runnable="//:cargo",
    args=["nextest", "archive", "--release", "--locked", "--offline", "--all-targets", "--archive-file", "target/verification/cargo-shadow-tests.tar.zst"],
    execution_dependencies=[":sources", "//:gitignore", ":test.prepare-archive"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:test:replay
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.replay",
    runnable="//:cargo-nextest",
    args=["nextest", "run", "--archive-file", "target/verification/cargo-shadow-tests.tar.zst", "--workspace-remap", ".", "--no-fail-fast"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:test:debug
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.debug",
    runnable="//:cargo",
    args=["nextest", "run"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
