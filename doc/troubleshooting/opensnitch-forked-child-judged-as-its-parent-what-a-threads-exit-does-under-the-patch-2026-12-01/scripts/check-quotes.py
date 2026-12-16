#!/usr/bin/env python3
"""Checks every quotation this folder puts in its README against its file.

usage: check-quotes.py <folder holding the fetched files> <the record's patch> <the record> <this folder's README>

Fetch the files first, from the commits this folder names:

  gh api 'repos/torvalds/linux/contents/kernel/exit.c?ref=v7.0' --jq .content | base64 --decode > <folder>/linux-v7.0-exit.c
  gh api 'repos/torvalds/linux/contents/include/trace/events/sched.h?ref=v7.0' --jq .content | base64 --decode > <folder>/linux-v7.0-sched.h
  gh api 'repos/torvalds/linux/contents/include/trace/events/sched.h?ref=v6.0' --jq .content | base64 --decode > <folder>/linux-v6.0-sched.h
  gh api 'repos/evilsocket/opensnitch/contents/ebpf_prog/opensnitch-procs.c?ref=a1353848ba1b660320e90cefea782c3fba272c00' --jq .content | base64 --decode > <folder>/opensnitch-procs.c
  gh api 'repos/evilsocket/opensnitch/contents/daemon/procmon/cache_events.go?ref=a1353848ba1b660320e90cefea782c3fba272c00' --jq .content | base64 --decode > <folder>/cache_events.go
  gh api 'repos/evilsocket/opensnitch/contents/daemon/procmon/ebpf/events.go?ref=a1353848ba1b660320e90cefea782c3fba272c00' --jq .content | base64 --decode > <folder>/events.go
  gh api 'repos/evilsocket/opensnitch/contents/daemon/procmon/details.go?ref=a1353848ba1b660320e90cefea782c3fba272c00' --jq .content | base64 --decode > <folder>/details.go

Each check names a file, the lines the README says the text is at, and the text
itself as the README writes it.  The text must appear, whitespace-normalized
and whole, inside those lines and no others.  One line is printed per check and
the exit status is 1 when any check fails.
"""
import os
import sys

CHECKS = [
    ("linux-v7.0-exit.c", 896, 896, "void __noreturn do_exit(long code)"),
    ("linux-v7.0-exit.c", 923, 923, "group_dead = atomic_dec_and_test(&tsk->signal->live);"),
    ("linux-v7.0-exit.c", 947, 947, "trace_sched_process_exit(tsk, group_dead);"),
    ("linux-v7.0-sched.h", 335, 339, "TRACE_EVENT(sched_process_exit,"),
    ("linux-v7.0-sched.h", 335, 339, "TP_PROTO(struct task_struct *p, bool group_dead),"),
    ("linux-v7.0-sched.h", 335, 339, "TP_ARGS(p, group_dead),"),
    ("linux-v6.0-sched.h", 333, 335, "DEFINE_EVENT(sched_process_template, sched_process_exit,"),
    ("linux-v6.0-sched.h", 333, 335, "TP_PROTO(struct task_struct *p),"),
    ("opensnitch-procs.c", 16, 21, "__uint(type, BPF_MAP_TYPE_HASH);"),
    ("opensnitch-procs.c", 16, 21, "__uint(max_entries, 1024);"),
    ("opensnitch-procs.c", 46, 49, "u64 pid_tgid = bpf_get_current_pid_tgid();"),
    ("opensnitch-procs.c", 46, 49, "don't delete the pid from execMap here, delegate it to sched_process_exit"),
    ("opensnitch-procs.c", 46, 49, "if (proc == NULL) { return; }"),
    ("opensnitch-procs.c", 66, 70, "SEC(\"tracepoint/sched/sched_process_exit\")"),
    ("opensnitch-procs.c", 66, 70, "int tracepoint__sched_sched_process_exit(struct pt_regs *ctx)"),
    ("opensnitch-procs.c", 66, 70, "u64 pid_tgid = bpf_get_current_pid_tgid();"),
    ("opensnitch-procs.c", 66, 70, "bpf_map_lookup_elem(&execMap, &pid_tgid)"),
    ("opensnitch-procs.c", 83, 85, "bpf_ringbuf_output(&events, data, sizeof(*data), 0);"),
    ("opensnitch-procs.c", 83, 85, "bpf_map_delete_elem(&execMap, &pid_tgid);"),
    ("opensnitch-procs.c", 136, 138, "u64 pid_tgid = bpf_get_current_pid_tgid();"),
    ("opensnitch-procs.c", 136, 138, "in case of failure adding the item to the map, send it directly"),
    ("opensnitch-procs.c", 136, 138, "if (bpf_map_update_elem(&execMap, &pid_tgid, data, BPF_ANY) != 0) {"),
    ("cache_events.go", 269, 275, "time.AfterFunc(exitDelay, func() {"),
    ("cache_events.go", 269, 275, "if !ev.Proc.IsAlive() {"),
    ("cache_events.go", 269, 275, "delete(e.eventByPID, key)"),
    ("events.go", 341, 344, "func processExitEvent(event *execEvent) {"),
    ("events.go", 341, 344, "log.Debug(\"[eBPF exit event] pid: %d, ppid: %d\", event.PID, event.PPID)"),
    ("events.go", 341, 344, "procmon.EventsCache.Delete(int(event.PID))"),
    ("details.go", 488, 491, "func (p *Process) IsAlive() bool {"),
    ("details.go", 488, 491, "return core.Exists(p.pathProc)"),
    ("a1353848.patch", 1, 120, "static __always_inline u64 exec_key(void)"),
    ("a1353848.patch", 1, 120, "return bpf_get_current_pid_tgid() >> 32;"),
    ("a1353848.patch", 1, 120, "u64 pid_tgid = exec_key();"),
]


def main() -> int:
    if len(sys.argv) != 5:
        print("usage: check-quotes.py <folder holding the fetched files> <the record's patch> <the record> <this folder's README>", file=sys.stderr)
        return 2
    sources = sys.argv[1]
    patch = sys.argv[2]
    record = sys.argv[3]
    readme = sys.argv[4]
    failures = 0
    for name, first, last, text in CHECKS:
        path = patch if name == "a1353848.patch" else os.path.join(sources, name)
        with open(path, "r", errors="replace") as handle:
            lines = handle.read().splitlines()
        window = " ".join(" ".join(lines[first - 1:last]).split())
        wanted = " ".join(text.split())
        if wanted in window:
            print("ok   %s:%d-%d  %s" % (name, first, last, text[:60]))
        else:
            print("FAIL %s:%d-%d  %s" % (name, first, last, text))
            failures += 1
    # What: the one quotation from this repository's record.
    # Why: it is the sentence the patch is measured against, and it is quoted in
    # the README as the record writes it.
    with open(record, "r", errors="replace") as handle:
        record_text = " ".join(handle.read().split())
    wanted = " ".join(
        "an entry should be removed when its program ends, whatever thread called `execve`".split()
    )
    if wanted in record_text:
        print("ok   the record  %s" % wanted)
    else:
        print("FAIL the record  %s" % wanted)
        failures += 1

    # What: every quoted fragment must be in the README as well as in its file.
    with open(readme, "r", errors="replace") as handle:
        readme_text = " ".join(handle.read().split())
    for name, first, last, text in CHECKS:
        wanted = " ".join(text.split())
        if wanted not in readme_text:
            print("FAIL the README does not quote %s" % wanted)
            failures += 1
    print("%d checks, %d failed" % (len(CHECKS) + 1, failures))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
