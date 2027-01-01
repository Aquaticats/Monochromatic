//! What:
//!  The usage text printed with every launcher option error.
//! Why:
//!  The message is part of every rejection the launcher prints,
//!  and the captured fixture holds its exact text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { launcherUsage } from './launcher-usage.ts';
//! ```

/// Return the exact usage text of the parallel cargo-mutants launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// launcherUsage
/// ```
pub fn launcher_usage() -> &'static str {
    // What: Join the fixed lines with newlines into one borrowed static string.
    // Why: Every option error appends this text after a blank line.
    return concat!(
        "Usage: mutation-parallel.ts --task <task target> --tag-env <name> --image-repository <repository> [options] <label> <file>...\n",
        "\n",
        "Starts one capped systemd user unit per file; each runs the campaign task through the gate-slot limiter.\n",
        "\n",
        "Required:\n",
        "  --task <task>             task target that runs one file campaign, e.g. //package/x/cli:native.mutation.scoped\n",
        "  --tag-env <name>          environment variable through which the task reads its image tag\n",
        "  --image-repository <repo> repository of the image each unit runs; a unit runs <repo>:<its tag>, which must exist at launch\n",
        "Campaign:\n",
        "  --scope-prefix <text>     prepended to each file to form its scope (default: none)\n",
        "  --scope-flag=<flag>       task flag that takes a scope, written with an equals sign (default: --file)\n",
        "  --timeout <seconds>       per-mutant timeout forwarded to the task (default: 900)\n",
        "  --build-timeout <seconds> per-mutant build timeout forwarded to the task when given (default: the task default)\n",
        "  --examine <regex>         mutant-name pattern forwarded to the task for every file; repeatable (default: none)\n",
        "  --memory <size>           container memory limit forwarded to the task when given\n",
        "  --cpus <count>            container CPU count forwarded to the task when given\n",
        "  --passes <1|2>            passes forwarded to the task when given; 2 runs the tests that reach the file first\n",
        "  --attempts <count>        runs per file while the baseline fails (default: 3)\n",
        "  --retry-marker <text>     log text that requests a rerun (default: \"FAILED   Unmutated baseline\")\n",
        "  --tag-template <text>     image tag from {label} and {index} (default: {label}{index})\n",
        "  --from-tag <tag>          make each unit tag with `podman tag` from <repo>:<tag>, the gate image (default: tags must exist)\n",
        "  --setenv <NAME=value>     extra environment of every unit; repeatable; TMPDIR, PATH and HOME are refused\n",
        "Unit:\n",
        "  --unit-memory-max <value> systemd MemoryMax of each unit (default: 12G)\n",
        "  --unit-cpu-quota <value>  systemd CPUQuota of each unit (default: 500%)\n",
        "  --unit-tasks-max <count>  systemd TasksMax of each unit, threads and processes (default: 256)\n",
        "  --unit-prefix <text>      unit name prefix (default: mutpar)\n",
        "Locations:\n",
        "  --root <dir>              working tree the units start in (default: $MUT_ROOT, then this checkout)\n",
        "  --log-dir <dir>           where attempt logs go (default: <home>/temp/agent)\n",
        "  --tmp-dir <dir>           TMPDIR of each unit (default: <home>/temp/agent/tmp)\n",
        "  --log-prefix <text>       log file name prefix (default: mutpar)\n",
        "Gate slots:\n",
        "  --slot-count <count>      slots, overriding $GATE_SLOT_COUNT and the limiter default\n",
        "  --lock-dir <dir>          slot claim directory, overriding $GATE_SLOT_DIRECTORY\n",
        "  --gate-slot <path>        limiter script (default: bin/gate-slot.ts of this package)",
    );
}
