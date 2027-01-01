# A decision about an inner folder wins, and wfwc works that out itself

## The case

People decide on a folder and on another one inside it,
and the two decisions differ:

- `C:\Program Files` is allowed and `C:\Program Files\Adobe` is blocked.
- `C:\Games` is blocked and `C:\Games\Trusted` is allowed.

## Why Windows cannot do it

Windows Firewall has no order of rules.
A block beats an allow,
and an allow beats the default.
Rules for both folders would give the first case by luck,
and the second one never:
the block of `C:\Games` would win over everything inside.

## What wfwc does

Every program gets the rules of the decisions that apply to it and no others.
Of several folders around a program the innermost decides,
and a decision about the program itself comes before all folders
(`answers_for_program` in `src/precedence.rs`).
Paths are compared by whole folder names and without regard to the size of letters,
so `C:\Games` does not cover `C:\Games2`.

## One program in several places

`scoop` and `mise` put every program behind a link,
so one program is found under the path through the link and under its real one.
Windows knows only the real one,
and there a single block stops the program.

All places of a program are therefore decided together.
A decision about the program itself counts under whichever path it was made,
and an inner folder wins also for the places outside it.
Shown on Windows Server 2025 on 2026-12-23,
after an allowed program in a blocked folder had stayed blocked because of its second path.

Two folders that have nothing to do with each other can lead to one program too,
and then neither is the closer decision.
The block holds,
and `wfwc allow` names the decision that keeps the program blocked.

## What follows

- Deciding on an inner folder changes the rules of the programs in it,
  also of those that had rules from the outer one.
- Deleting the inner decision gives its programs back to the outer one.
- One case stays that Windows cannot express:
  allowing one port or address of a program that is blocked as a whole.
  The block is kept,
  and `RuleConflict` names both decisions so that a screen can say it.
- When Windows stops programs by default,
  a block inside an allowed folder says the same as leaving it out.
  `wfwc` still makes the rule,
  so the decision holds when somebody changes the default.
