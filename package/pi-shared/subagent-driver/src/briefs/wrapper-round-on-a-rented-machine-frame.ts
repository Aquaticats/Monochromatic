/**
 The frame of a round's brief for a round that changes a package of this repository on a rented machine: the Git
 wrapper's crate, whose check, clippy and tests the project runs on a rented machine and not on this workstation.

 The frame holds what every brief of this kind begins and ends with: the title, the worktree and scratch lines, the rules
 file, the main checkout's read-only rule, the workstation section, the rules of a round, and the lines that close the
 brief. A round's own sections are filled in at `@BODY@`, its own report items at `@REPORT@`, and
 the closing line names the report file in the run's own scratch folder.

 The words are the session's own, taken from the brief it wrote on 2026-12-02 for round E2 of the build plan
 `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`
 (`~/temp/agent/pi-runs/git-policy-cli-a-forced-removal-that-ended-a-process-files-one-journal-entry-with-the-fields-of-its-printed-line-prompt.md`,
 read on 2026-12-02), with the account's paths and the round's own name made placeholders and nothing else changed.

 The backticks around code in the prose are escaped, because the text is a template literal; every other character is the
 brief exactly as a run reads it.

 @module
 */

import { LINTER_COMMAND_IN_A_BRIEF, } from './linter-command-in-a-brief.ts';

/**
 The frame's text, with one `@NAME@` placeholder for each part it fills.
 */
export const WRAPPER_ROUND_ON_A_RENTED_MACHINE_FRAME: string =
  `# @TITLE@

Worktree \`@WORKTREE@\`, branch \`@BRANCH@\`, made from \`main\`;
the run's scratch folder is \`@SCRATCH@/\` (make it with \`mkdir --parents\`, then \`chmod 700\`), with the round's logs in its \`keep/\`.
Scratch under \`@TEMP_ROOT@\` is deleted a day after its last change, and the launcher clears everything in that folder beside \`keep/\` when the run ends, so anything that must outlive the round goes into the branch's own records.

First read \`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md\` whole, in your worktree, and keep every rule in it.
Every file this brief tells you to read, read in your worktree, which was made from \`main\`: a path that begins \`@CHECKOUT@/package/\` or \`@CHECKOUT@/doc/\` is the main checkout, and since 2026-11-27 the driver refuses an \`edit\` or \`write\` call that names it. Every shell command starts with a \`cd\` into your worktree, and no shell command writes outside your worktree and your scratch folder.

@BODY@

## This workstation is not yours to change

Nothing on this workstation is installed, enabled, masked, loaded or removed by you, and no command of yours uses \`sudo\`. Every \`systemctl\` and \`systemd-run\` you run carries \`--user\`, and \`systemctl\` also carries \`--no-ask-password\`; every \`systemd-run --user\` also names \`--slice=agent-work.slice\`. A request to the system's service manager puts a password dialog on the desktop. What needs root or a service manager of its own runs in a container or on a rented machine.

## Rules of this round

Run each build, lint, test and container in its own \`systemd-run --user --scope --slice=agent-work.slice\` with \`MemoryMax\`, \`MemorySwapMax\` set to the same value as \`MemoryMax\`, \`CPUQuota\`, \`TasksMax\`, \`IOWeight=1\` and \`RuntimeMaxSec\`.
Every script and search a round starts is bounded, and a command killed for memory died as its unit reached both caps and the kernel ended its largest process: write a smaller one and go on.
"Never generate synthetic host load in any session or subagent: no \`stress-ng\`, busy loops, \`--stress-count\`, or repeated full test runs; cap the test's own container (\`--cpus\` sized to the test) instead."
Never print the environment (\`env\` with no command, \`printenv\`, \`set\`, \`export -p\`), never read \`/proc/<pid>/environ\`, never decrypt, read or print \`.env.local.json\` (your worktree holds a copy, and a task may carry its names into a command: put \`env --unset=OVH_ENDPOINT --unset=OVH_APPLICATION_KEY --unset=OVH_APPLICATION_SECRET --unset=OVH_CONSUMER_KEY --unset=MVM_OVH_PROJECT_ID\` directly in front of any \`node\` you start yourself), never use \`sudo\`. Make no call to OVHcloud's or Hetzner's API, with or without keys.
Run no editor. Never run \`pants --no-pantsd export-codegen //:chromapm.install\` or \`pnpm install\` in your worktree. Use plain \`git\`. Every deletion path is written literally, with no variable or substitution in \`rm\`, \`rmdir\`, \`unlink\`, \`shred\` or \`find -delete\`. On the host: no command that changes ZFS and nothing that opens \`/dev/zfs\`, no mount, and no service manager started; never stop, restart or change \`mvm-libvirt-session.service\`.
Work only in your worktree: an absolute path you write starts with its folder, never with the main checkout's. Do not edit anything under \`doc/handover/\` or \`doc/decision/\`.
Commit each step with \`git commit --message <text> -- <paths>\`, naming every new file in the paths and reading the message from a file (\`--file\`) when it holds backticks, and push. Write a \`Closes #<number>\` line in a commit body only for an issue your task names, and only when that issue's own check passes on your branch; write none for any other issue.
A time you write into a record is the clock's (\`date --iso-8601=seconds\`) or a commit's own (\`git log --format=%cI\`), never a round figure. A count is measured by a command you name. A quotation is copied from its file and checked against it by a script before you commit.
Before you end, merge \`origin/main\` again and re-run your checks; run the repository's linter from your worktree's root on every file you changed (${LINTER_COMMAND_IN_A_BRIEF}), with no finding on a line you wrote; and render each Markdown file you changed once (\`pandoc --from=gfm --to=html5\`) and read it.

@REPORT@
Write the same report to \`@SCRATCH@/keep/report.md\` before you end.
The work is unapproved and non-final; the owner declares completion. Take the time the work needs.
`;
