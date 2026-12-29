//! The shell lines of a try's test steps
//! that run the controls needing Btrfs on the machine's own btrfs folder.

/// Import the quoting of one word for the machine's `sh`,
/// because each awk program travels as one argument.
use crate::guest_script_script_text::shell_quote;
/// Import the btrfs folder path the machine's preparation mounts,
/// which the btrfs controls read as their fixture root.
use crate::remote_prepare_machine_constants::RENTED_BTRFS_ROOT;
/// Import the one preparation of a btrfs folder that the other rented command runs,
/// so a try makes no second copy of those lines.
use crate::remote_prepare_prepare_script::btrfs_lines_of;

/// The awk program that lists the test function names needing Btrfs:
/// every `btrfs_` control,
/// and every control that calls a btrfs fixture helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controlNamesAwk = `...`;
/// ```
const CONTROL_NAMES_AWK: &str = r#"/^[[:space:]]*\/\// || /^[[:space:]]*\*/ { next }
{
  if (match($0, /(^|[[:space:]])fn[[:space:]]+[A-Za-z0-9_]+[[:space:]]*\(/)) {
    seg=substr($0, RSTART, RLENGTH)
    sub(/^.*fn[[:space:]]+/, "", seg)
    sub(/[[:space:]]*\($/, "", seg)
    name=seg
    if (name ~ /^btrfs_/) print name
  }
  if (name != "" && $0 ~ /(btrfs_fixture|real_btrfs_fixture|real_btrfs_test_root|on_btrfs_or_acknowledged)\(/) {
    print name
  }
}"#;

/// The awk program that reads the selected test names from nextest's JSON list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const testcasesAwk = `...`;
/// ```
const TESTCASES_AWK: &str = r#"BEGIN { depth=0; in_tc=0; tc_depth=0; last_string=""; pending_key="" }
{
  line=$0
  for (i=1; i<=length(line); i++) {
    c=substr(line,i,1)
    if (c=="\"") {
      s=""
      i++
      while (i<=length(line)) {
        d=substr(line,i,1)
        if (d=="\\") { s=s d; i++; if (i<=length(line)) { s=s substr(line,i,1); i++ }; continue }
        if (d=="\"") break
        s=s d; i++
      }
      last_string=s
      continue
    }
    if (c=="{") {
      depth++
      if (pending_key=="testcases") { tc_depth=depth; in_tc=1 }
      else if (in_tc && depth==tc_depth+1 && last_string!="") { print last_string }
      pending_key=""
      last_string=""
    } else if (c=="}") {
      if (in_tc && depth==tc_depth) { in_tc=0; tc_depth=0 }
      depth--
      last_string=""
    } else if (c==",") {
      last_string=""
      pending_key=""
    } else if (c==":") {
      pending_key=last_string
    } else if (c!=" " && c!="\t" && c!="\r" && c!="\n") {
      last_string=""
    }
  }
}"#;

/// The awk program that prints the nextest filterset selecting exactly the names of one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filterAwk = `...`;
/// ```
const POSITIVE_FILTER_AWK: &str =
    r#"BEGIN { printf "test(/^(" } { printf "%s%s", (NR>1?"|":""), $0 } END { printf ")$/)" }"#;

/// The awk program that prints the nextest filterset excluding exactly the names of one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const negativeFilterAwk = `...`;
/// ```
const NEGATIVE_FILTER_AWK: &str =
    r#"BEGIN { printf "not test(/^(" } { printf "%s%s", (NR>1?"|":""), $0 } END { printf ")$/)" }"#;

/// The shell lines defining the try's `tests` function,
/// which lists the selected controls,
/// prepares the machine's btrfs folder only when a selected control needs it,
/// runs ordinary controls on their own fixture root and btrfs controls on the btrfs folder,
/// and reports any btrfs controls a failed folder left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = testsFunctionLinesOf();
/// ```
pub(crate) fn tests_function_lines_of() -> Vec<String> {
    let mut lines: Vec<String> = vec![
        String::from("tests() {"),
        String::from("  test_started=$(date +%s)"),
        String::from("  : > /tmp/g.log"),
        format!(
            "  find package/git-policy/cli/src -type f -name '*.rs' -exec awk {} {{}} + 2>/dev/null | sort -u > /tmp/btrfs-control-names.txt",
            shell_quote(CONTROL_NAMES_AWK)
        ),
        String::from(
            "  as_a_person cargo nextest list --locked --features test-only-switches --message-format json \"$@\" > /tmp/try-list.json 2>/tmp/try-list.err",
        ),
        String::from("  list_status=$?"),
        String::from("  : > /tmp/try-selected.txt"),
        format!(
            "  if [ $list_status -eq 0 ]; then awk {} /tmp/try-list.json > /tmp/try-selected.txt; fi",
            shell_quote(TESTCASES_AWK)
        ),
        String::from(
            "  awk 'FILENAME==ARGV[1] { wanted[$1]=1; next } { name=$0; sub(/^.*::/, \"\", name); if (name in wanted) print }' /tmp/btrfs-control-names.txt /tmp/try-selected.txt > /tmp/try-btrfs.txt",
        ),
        String::from(
            "  awk 'FILENAME==ARGV[1] { btrfs[$1]=1; next } !($0 in btrfs)' /tmp/try-btrfs.txt /tmp/try-selected.txt > /tmp/try-ordinary.txt",
        ),
        String::from("  btrfs_ready=0"),
        String::from("  btrfs_reason="),
        String::from("  if [ -s /tmp/try-btrfs.txt ]; then"),
        String::from("    btrfs_started=$(date +%s)"),
        String::from("    ("),
        String::from("      set -eu"),
    ];
    for line in btrfs_lines_of() {
        lines.push(format!("      {line}"));
    }
    lines.extend(vec![
        String::from("    ) > /tmp/btrfs.log 2>&1"),
        String::from("    btrfs_status=$?"),
        String::from("    btrfs_seconds=$(( $(date +%s) - btrfs_started ))"),
        format!(
            "    if [ $btrfs_status -eq 0 ] && grep --quiet --word-regexp btrfs /proc/filesystems && mountpoint --quiet {RENTED_BTRFS_ROOT}; then"
        ),
        String::from("      btrfs_ready=1"),
        String::from("    else"),
        String::from("      btrfs_ready=0"),
        String::from("      btrfs_status=1"),
        String::from("    fi"),
        String::from("    if [ $btrfs_ready -eq 0 ]; then"),
        String::from("      btrfs_reason=$(grep -a '^RENTED-MACHINE:' /tmp/btrfs.log | tail -n 1)"),
        String::from(
            "      if [ -z \"$btrfs_reason\" ]; then btrfs_reason=$(tail -n 1 /tmp/btrfs.log); fi",
        ),
        String::from("      clean /tmp/btrfs.log | tail -n 20"),
        String::from("    fi"),
        String::from("    echo \"BTRFS $((1 - btrfs_ready)) after $btrfs_seconds s\""),
        String::from("  fi"),
        String::from("  status=0"),
        String::from("  if [ -s /tmp/try-selected.txt ]; then"),
        String::from("    ordinary_status=0"),
        String::from("    if [ -s /tmp/try-ordinary.txt ]; then"),
        String::from("      if [ -s /tmp/try-btrfs.txt ]; then"),
        format!(
            "        ordinary_filter=$(awk {} /tmp/try-btrfs.txt)",
            shell_quote(NEGATIVE_FILTER_AWK)
        ),
        String::from(
            "        try_test_root=/home/ubuntu/git-tests try_real_btrfs_root= as_a_person cargo nextest run --locked --features test-only-switches --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail --failure-output final \"$@\" -E \"$ordinary_filter\" > /tmp/g.log 2>&1",
        ),
        String::from("      else"),
        String::from(
            "        try_test_root=/home/ubuntu/git-tests try_real_btrfs_root= as_a_person cargo nextest run --locked --features test-only-switches --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail --failure-output final \"$@\" > /tmp/g.log 2>&1",
        ),
        String::from("      fi"),
        String::from("      ordinary_status=$?"),
        String::from("    fi"),
        String::from("    btrfs_test_status=0"),
        String::from("    if [ -s /tmp/try-btrfs.txt ] && [ $btrfs_ready -eq 1 ]; then"),
        format!(
            "      btrfs_filter=$(awk {} /tmp/try-btrfs.txt)",
            shell_quote(POSITIVE_FILTER_AWK)
        ),
        format!(
            "      try_test_root={RENTED_BTRFS_ROOT} try_real_btrfs_root={RENTED_BTRFS_ROOT} as_a_person cargo nextest run --locked --features test-only-switches --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail --failure-output final \"$@\" -E \"$btrfs_filter\" >> /tmp/g.log 2>&1"
        ),
        String::from("      btrfs_test_status=$?"),
        String::from("    fi"),
        String::from("    if [ $ordinary_status -ne 0 ]; then status=$ordinary_status; fi"),
        String::from(
            "    if [ $btrfs_test_status -ne 0 ] && [ $status -eq 0 ]; then status=$btrfs_test_status; fi",
        ),
        String::from("  else"),
        String::from(
            "    try_test_root=/home/ubuntu/git-tests try_real_btrfs_root= as_a_person cargo nextest run --locked --features test-only-switches --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail --failure-output final \"$@\" > /tmp/g.log 2>&1",
        ),
        String::from("    status=$?"),
        String::from("  fi"),
        String::from("  echo \"TESTS $status after $(( $(date +%s) - test_started )) s\""),
        String::from("  clean /tmp/g.log"),
        String::from("  if [ -s /tmp/try-btrfs.txt ] && [ $btrfs_ready -eq 0 ]; then"),
        String::from("    while IFS= read -r left_control; do"),
        String::from("      printf 'BTRFS LEFT OUT: %s\\n' \"$left_control\""),
        String::from("    done < /tmp/try-btrfs.txt"),
        String::from("    left_count=$(wc -l < /tmp/try-btrfs.txt | tr -d ' ')"),
        String::from(
            "    printf 'BTRFS CONTROLS LEFT OUT: %s (%s)\\n' \"$left_count\" \"$btrfs_reason\"",
        ),
        String::from("  fi"),
        String::from("  try_test_root=/home/ubuntu/git-tests"),
        String::from("  try_real_btrfs_root="),
        String::from("}"),
    ]);
    return lines;
}
