#!/bin/bash
# What: checks every quotation this round's page holds against the file it was copied from.
# Why:  a quotation that does not match its file is a claim nothing backs, and the round has to show the check ran.
set -u
cd /home/user/Monochromatic/.claude/worktrees/pi-git-policy-cli-the-relative-part-runtime-directory-control-names-its-hang-bounds-it-and-ends || exit 1
E=package/git-policy/cli/doc/the-relative-part-control-left-the-manager-it-no-longer-meets-and-keeps-a-bound-evidence
P=package/git-policy/cli/doc/the-relative-part-control-left-the-manager-it-no-longer-meets-and-keeps-a-bound.md
failures=0
check() {
    # check <file the quotation claims> <the quoted text> <where the quotation claims to come from>
    if grep --fixed-strings --quiet -- "$2" "$1"; then
        echo "MATCH   $3"
    else
        echo "MISSING $3 -> $1"
        failures=$((failures + 1))
    fi
}
check "$E/red-1-the-control-s-timed-out-run-on-de-r1-2026-12-06.txt" \
    "     TIMEOUT [ 300.006s] (1/1) monochromatic-git-policy-cli::native_binary long_runtime_directory::a_first_commit_is_made_where_the_long_runtime_directory_has_a_relative_part_and_is_not_there_yet" \
    "red-1's TIMEOUT line"
check "$E/red-1-the-control-s-timed-out-run-on-de-r1-2026-12-06.txt" \
    "     Summary [ 300.008s] 1 test run: 0 passed, 1 timed out, 1531 skipped" \
    "red-1's summary"
check "$E/the-hung-test-s-processes-and-threads-while-it-hung-on-de-r1-2026-12-06.txt" \
    "   tid 22937 comm=long_runtime_di wchan=futex_wait_queue stack_first=" \
    "the test thread's line"
check "$E/the-hung-test-s-processes-and-threads-while-it-hung-on-de-r1-2026-12-06.txt" \
    "   tid 22954 comm=long_runtime_di wchan=__skb_wait_for_more_packets stack_first=" \
    "the stand-in bus thread's line"
check "$E/the-hung-test-s-processes-and-threads-while-it-hung-on-de-r1-2026-12-06.txt" \
    "   tid 22955 comm=long_runtime_di wchan=pipe_read stack_first=" \
    "the log-copy thread's line"
check "$E/the-hung-test-s-processes-and-threads-while-it-hung-on-de-r1-2026-12-06.txt" \
    "   tid 22941 comm=binary-supervis wchan=hrtimer_nanosleep stack_first=" \
    "the supervisor thread's line"
check "$E/the-hung-test-s-processes-and-threads-while-it-hung-on-de-r1-2026-12-06.txt" \
    "u_str LISTEN 0      4096                                                                  /home/ubuntu/temp/agent/rtd4317e/rt-0/bus 35568            * 0    users:((\"native_binary-c\",pid=22936,fd=3))" \
    "the stand-in bus's listening row"
check "$E/the-fixture-and-the-commit-the-hung-control-left-on-de-r1-2026-12-06.txt" \
    "82a3f992f819e02f27fe6fd4cfcd0c88f169c058 through a long runtime directory" \
    "the commit the hung control landed"
check "$E/the-fixture-and-the-commit-the-hung-control-left-on-de-r1-2026-12-06.txt" \
    "@monochromatic-git-policy-cli/1000/cc1f9823c5c84ce6/" \
    "the abstract name the command's service bound"
check "$E/red-2-the-rewritten-control-under-a-planted-address-disagreement-on-de-r1-2026-12-06.txt" \
    "panicked at src/native/binary/binary_long_runtime_directory_tests.rs:352:5:" \
    "the planted fault's panic line"
check "$E/red-2-the-rewritten-control-under-a-planted-address-disagreement-on-de-r1-2026-12-06.txt" \
    "assertion \`left == right\` failed: the commit was made: The commit service could not be set up, so this commit was not made: the commit service of this worktree was started and sent no greeting within 10 seconds, so this command was not served." \
    "the planted fault's assertion"
check "$E/red-2-the-rewritten-control-under-a-planted-address-disagreement-on-de-r1-2026-12-06.txt" \
    "     Summary [  11.181s] 1 test run: 0 passed, 1 failed, 1531 skipped" \
    "the planted fault's summary"
check "$E/green-1-the-control-alone-on-de-r1-2026-12-06.txt" \
    "     Summary [   0.569s] 1 test run: 1 passed, 1531 skipped" \
    "green-1's summary"
check "$E/green-2-the-module-long-runtime-directory-on-de-r1-2026-12-06.txt" \
    "     Summary [   0.611s] 4 tests run: 4 passed, 1528 skipped" \
    "green-2's summary"
check <(git show de30a8fa7a:package/git-policy/cli/src/native/binary/binary_tests.rs) \
    '#[path = "binary_support_a_session_bus_that_answers_for_a_manager.rs"]' \
    "the stand-in bus's path line, in main's own file"
check <(git show de30a8fa7a:package/git-policy/cli/src/native/binary/binary_tests.rs) \
    "mod binary_support_the_answers_a_session_bus_stand_in_gives;" \
    "the answers file's mod line, in main's own file"
check <(git show de30a8fa7a:package/git-policy/cli/src/native/binary/binary_long_runtime_directory_tests.rs) \
    "    let bus = super::binary_support_a_session_bus_that_answers_for_a_manager::fake_bus(" \
    "the only caller of the stand-in bus, in main's own file"
check <(git show de30a8fa7a:package/git-policy/cli/src/native/binary/binary_support_a_session_bus_that_answers_for_a_manager.rs) \
    "use super::binary_support_the_answers_a_session_bus_stand_in_gives::{" \
    "the answers file's only reader, in main's own file"
echo "QUOTATION-FAILURES=$failures"
