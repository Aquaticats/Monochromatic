# Made-up Pants task definitions for the golden task scenarios.

adhoc_tool(
    name="made-up.campaign",
    runnable="//:node",
    args=["bin/made-up-campaign-adapter.ts"],
    workdir=".",
)

adhoc_tool(
    name="made-up.list",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "import { spawnSync } from 'node:child_process';\nimport { exclusionArguments } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';\nconst files = ['made-up/one.rs', 'made-up/two.rs'];\nconst listed = spawnSync('cargo', ['mutants', '--list', '--no-config', ...exclusionArguments([]), ...files.flatMap((file) => ['--file', file])], { stdio: 'inherit' });\nprocess.exitCode = listed.status ?? 1;\n"],
    workdir=".",
)
