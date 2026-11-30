<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-one-look-at-a-held-index-lock-walks-the-processes-once
KIND: fix
ISSUES: 6424
TITLE: A look at a held index.lock walks the process table once, and the removal's proof is not weakened by it
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/src/native/landing/service_index_holder_look.rs :: The scan is the platform's, the same one the removal is decided on, so one acquisition reads one host;
QUOTE: package/git-policy/cli/src/native/landing/service_index_attempts.rs :: The evidence is read at the first look and at each repeat of the line, not at every wake or poll.
QUOTE: package/git-policy/cli/src/native/lock/index_lock_holders.rs :: Two seconds is the smallest whole number of seconds that is at least five times the longest walk (1.99 s);
QUOTE: AGENTS.md :: Slower under host pressure is our defect: measure, under that pressure, what we add over the baseline (native tool, last release); remove it, make it cheaper, or move it off the waiting path.
QUOTE: AGENTS.md :: Run measurement yourself before any quantitative claim or adjective ("small", "fast", "trivial"); split a measured total by its logged steps before blaming one;
REPORT: the walks counted per look on main and after, each control red and green, the proof that still holds, the measurement if you took that way with its counts and times, and what you did not verify
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper this repository runs as plain `git`.
A person's commit lands through the wrapper's commit service,
and when another process holds `index.lock` the service waits for it,
bounded,
and says so at the first look and at each repeat of its notice
("The evidence is read at the first look and at each repeat of the line,
not at every wake or poll.").
The evidence it reads is a walk of every readable process of the account,
looking for one that has the lock open,
bounded by `SERVICE_SCAN_BUDGET` (`src/native/lock/index_lock_holders.rs:89`),
which the module sizes from a measurement:
"Two seconds is the smallest whole number of seconds that is at least five times the longest walk (1.99 s);".
In one look the waiting loop asks two things of that walk
(`src/native/landing/service_index_attempts.rs`):
whether the lock may be removed (`remove_if_unheld`,
line 245,
whose one body walks at `service_index_unheld_removal.rs:265`),
and what the holder is (`look_at_holder`,
line 279,
which walks at `service_index_holder_look.rs:146`).
The file above `look_at_holder` says the two share the platform's scan
because "The scan is the platform's,
the same one the removal is decided on,
so one acquisition reads one host;",
and they do share the function:
they are two walks,
not one shared result.

What the issue saw,
in its own words:

> When a landing waits for an `index.lock` that no commit of the wrapper's own service placed,
> the service looks at the lock at the first look and again at each repeat of the waiting notice.
> For one kind of lock each look makes two separate scans of every readable process ...
>
> Read from the code on `main`.
> The cost was measured when the removal was built,
> on 2026-11-07:
> one whole walk took 313 to 398 ms over about 1,000 processes.
>
> For the narrow case above,
> each look spends about twice the walk the evidence needs:
> roughly 0.6 to 0.8 s of avoidable work per look on a host with that many processes ... Each walk is bounded by `SERVICE_SCAN_BUDGET`,
> so it cannot hang,
> and the case is rare ... but the size of the problem is small.

The case is a lock that is `Kept`:
empty,
carrying no marker of the service,
with no Git PID file beside it,
and not removed because the first walk found a holder or did not finish.
The issue asks for one of two answers,
and no third:
one walk per look,
its result given to both readings,
or a measurement under load showing the second walk costs nothing worth removing,
said beside the call.

## Your task

One thing:
one walk of the process table per look,
or the measurement that says the second is not worth removing.

1. Read,
   in your worktree:
   the waiting loop of `landing/service_index_attempts.rs` around lines 245 and 279 and the comment at the first look;
  `landing/service_index_unheld_removal.rs` (`remove_if_unheld` at 241,
   `remove_when` at 265,
   and every proof it makes before it unlinks);
  `landing/service_index_holder_look.rs` (`look_at_holder` at 138 and `Looked`);
  `lock/index_lock_evidence.rs` (`gather_with` at 494);
  and `lock/index_lock_holders.rs` with the scan it bounds and the measurement of one walk.
2. Count the walks the code makes today,
   with a control and not by reading:
  both call sites take the scan as a function pointer,
  so a control can pass a function that counts its calls and returns a fixture answer,
  and drive one look of a lock that is empty,
   unmarked,
   without a PID file,
   and held open by a process the control itself started.
  Write that control,
   and show it failing on `main`'s code with two walks for one look.
  That red is the finding;
   keep it for the report.
3. Give one walk's result to both readings,
   and keep the removal's proof exactly as strong:
  the descriptor the removal opened,
   the emptiness it re-reads,
   the identity it compares and the file it unlinks stay the same file at the same instant,
  and a scan of an earlier instant never decides a later removal.
  A `Kept` answer from the removal still ends the look,
   and the holder's evidence is the same walk's,
   not a second one.
4. Or measure,
   if that is the answer the code earns:
  one walk against two in the same rounds,
   arms interleaved,
  under this host's own load and never a load generator,
   with the host's process count beside each reading,
  and the walk's count and time recorded per look.
  Then say beside the call what you measured,
   with the date,
   the host's process count and the per-look cost of each arm,
  and name the process count above which it should be looked at again.
  "Run measurement yourself before any quantitative claim or adjective ("small",
   "fast",
   "trivial");
   split a measured total by its logged steps before blaming one;"
  and the rule this whole issue rests on is the wrapper's own:
  "Slower under host pressure is our defect:
   measure,
   under that pressure,
   what we add over the baseline (native tool,
   last release);
   remove it,
   make it cheaper,
   or move it off the waiting path."
5. The comment above `look_at_holder` says what the code then does:
   one walk shared,
   or the measurement that keeps two.

## What the build has to meet

- The counting control is red on `main`'s code (two walks for one look) and green after the change (one).
  It names the lock's state,
  the process that holds it,
  and the count.
- The removal refuses on everything it refuses today:
  a holder the walk sees,
  a walk that did not finish,
  a walk cut at its bound,
  a descriptor of this process,
  a file that changed under it,
  a lock with content or with the service's marker.
  A control for each is either one of the existing controls of `service_index_unheld_removal_tests.rs` that still passes,
  or a new one,
  and your report names which.
- The person waiting reads the same notice at the same interval,
  naming the same holder,
  and the wait's ceiling is unchanged.
- The package's tasks,
  once each after your last change,
  from your worktree's root:
  `mise run //package/git-policy/cli:native:check`,
  `mise run //package/git-policy/cli:lint:clippy`,
  the modules of the files you changed through `mise run //package/git-policy/cli:native:test:host -- <the module path libtest prints>`,
  and the whole `source_guard` module,
  which a change to Rust under `src/native/` owes,
  naming every `test result` line.
- A control that starts the wrapper's service runs with a runtime directory of the round's own and no session bus address
  (`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md`).

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both whole before your first change.

## What your report must say

- the counting control's red on `main` and its green after,
  with the count in each;
- the change that makes one walk serve both readings,
  and why the removal's proof is not weaker;
- each removal proof you kept,
  and which existing control still holds it;
- if you measured instead:
  both arms' counts and times per look,
  the host's process count,
  the spread,
  and the process count at which it should be looked at again;
- every `test result` line,
  including the `source_guard` module's;
- what you did not verify,
  and why.
