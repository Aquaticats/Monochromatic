/**
 The words every send-back brief is wrapped in, and the brief the turn-cap rule sends by itself.

 The head and tail are the parts every brief of the coordinating session carries around its own title and body: the rules file and
 the constraints a run reads first, and the build, container and report notes that close it. They are held here, in the package,
 so a send-back reads nothing from the coordinating session's scratch folder, whose day-old cleaner removes what it holds
 (`gh issue 6893`). The turn-cap brief is the continuation the watch sends to a run that stopped on its turn cap.

 The backticks around code in the prose are escaped, because the text is a template literal; every other character is the brief
 exactly as an agent reads it.

 @module
 */

/**
 The head a send-back brief carries before its own task: what to read first, the quoted ban on synthetic host load, and the rules
 a run keeps while it works.
 */
export const SEND_BACK_HEAD: string =
  `Read these first, whole:

- \`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md\`: every rule in it binds this run.
- the \`README.md\` and the \`doc/\` of each package you change, and what \`doc/decision\` says of it.
- \`.agents/skills/testing-practices/SKILL.md\`, for every test you write or change.

The project's rule on load, quoted:
"Never generate synthetic host load in any session or subagent.
No \`stress-ng\`, busy loops, \`--stress-count\` or repeated full test runs.
Cap the test container instead (\`--cpus\` sized to the test)."

Never walk \`~/.cargo/build\`, \`~/.local/share/containers\` or a folder that holds one of them (\`~/.cargo\`, \`~/.local\`, the home folder), with \`find\`, \`du\`, \`rg\`, \`fd\` or \`ls --recursive\`: they hold millions of files every agent shares, and one such walk read 33 GB and slowed all others for twenty-one minutes on 2026-12-16. Name the folder you mean, or ask the program where it is installed.

Run Git only as plain \`git\`, never through an absolute path to a Git binary.
Never print the environment (\`env\`, \`printenv\`, \`set\`), not even through a filter; name the one variable you want.
Scratch goes in \`\${HOME}/temp/agent\` (rule \`ATH\`), never \`/tmp\`.
Your worktree is the folder this run starts in: run every command and make every edit inside it, and do not run \`pnpm install\` in it.
Never run \`sudo\`, start no service manager on this host, and ask none to act. Never make a machine on OVH.
Post nothing on GitHub and publish nothing.

`;

/**
 The tail a send-back brief carries after its own task: the build note, the container and worktree note, and the report and commit
 rules.
 */
export const SEND_BACK_TAIL: string =
  `Build a package (\`task-run //<package>:build\`; it costs a small part of what \`mise run\` does and hands a package without a \`task.ts\` over to it) before its tests and its lint: several suites read the built copy, and a stale one fails for no fault of the source.

Never run \`podman system migrate\`, \`podman system reset\` or \`podman system prune\`, and never stop or remove a container you did not start: the list of containers belongs to the whole account, and other agents are working in theirs. An agent that did so on 2026-12-17 hit the container in which another one was measuring. Where \`podman\` does not see your worktree (\`cannot chdir to\`, an empty \`/work\`), that check did not run: say so in the report, and it runs in the main checkout when your branch lands. A check that did not run is not a check that failed.

## Commits and report

Commit with explicit paths as \`AGENTS.md\` says, and commit before each next step.
Do not merge into \`main\` and do not release.

Your very last message is the report, repeated whole if you send anything after it:
each check with what it said before and after, what was wrong and how you know, each commit, each guard shown red (rule \`GFP\`: take it away, see it fail, put it back),
what you left out and why, and what you disagree with.
You cannot ask a question: decide, and say what you decided.
Take the room the work needs; nothing waits for this run.
`;

/**
 The continuation brief the watch sends by itself to a run whose newest attempt ended on its turn cap.
 */
export const TURN_CAP_CONTINUE_BRIEF: string =
  `# Your run reached its turn limit, continue

Your run reached its turn limit before it wrote its report.
Commit what stands now, by explicit paths.
Then finish the task of your brief, run the checks it names, commit, push, and write your report.
`;
