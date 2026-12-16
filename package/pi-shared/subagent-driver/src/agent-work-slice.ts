/**
 The slice every unit a run or a batch is started as names: the one place this machine counts agent work.

 `systemd-run --user` starts a unit in `app.slice` unless it is told otherwise, so a unit that names no slice holds its work beside
 the desktop's applications: on 2026-11-30 at 08:49 (-05:00), while thirty-two rounds ran, every round's unit answered `app.slice`,
 and `agent-work.slice` held 10.5 GiB against `app.slice`'s 21.6 GiB (issue 6749). The name is the one `AGENTS.md` rule `RXS` gives
 every command an agent starts, and `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`, "Swap capacity
 was never short; the writeback to disk was capped", says the slice holds every round, gate and agent scope.

 @module
 */

/**
 The slice's name, as `systemd-run --slice=` takes it and as `systemctl --user --property=Slice` answers it.
 */
export const AGENT_WORK_SLICE = 'agent-work.slice';
