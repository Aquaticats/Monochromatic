// Check every quotation the two pages carry against the file it names.
// A quotation is compared with its source after the source's line justification is collapsed to single spaces,
// which is what the record's status block promises.
// The pages' own status block promises that a quotation is compared with its source after the
// source's line justification is collapsed to single spaces; this check does that, and it is the
// only check the pages rest on. One quotation comes from OpenZFS's source, which lives in a clone
// under a round's scratch folder and expires: pass its path to check that one, and the run says
// when it skipped it. Reading the journal unbounded once took over eight minutes on 2026-11-12,
// so this check reads it with --lines and, for the one line it compares, with --since and --until.
//
// Run from the repository root:
//   node --experimental-strip-types doc/troubleshooting/<record>-evidence/check-the-quotations.ts [path to zfs-2.4.4 source]
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const RECORD = 'doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset.md';
const PROPOSAL = 'doc/planning/where-round-worktrees-and-round-scratch-should-keep-their-bulk-data-so-home-s-hourly-snapshots-do-not-hold-it.md';
const JOINED = 'package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_other_file_systems.rs';
const UNFILLED = 'package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_unfilled_record_notices.rs';
const COPYING = 'package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/mod.rs';
const DECISION = 'doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md';
const DESIGN = 'doc/planning/cli-git-zfs-worktree-design-proposal.md';
const HOST_SETUP = 'doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md';
const SANOID = '/etc/sanoid/sanoid.conf';
const GUARD = '/usr/local/sbin/zfs-space-guard';
const RUNBOOK = 'doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md';
const WORKTREE_PLAN = 'doc/planning/cli-git-zfs-worktree.md';
const DESKTOP = 'doc/decision/cachyos-zfs-desktop.md';
const OLD_HANDOVER = 'doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md';
const README = 'package/git-policy/cli/README.md';
const subject = (commit: string): string =>
  execFileSync('git', ['log', '-1', '--format=%s', commit], { encoding: 'utf8' });

const collapse = (text: string): string => text.replace(/\s+/g, ' ').trim();
// Dataset names in the record are masked to a two-letter prefix per path component; apply the same
// shape to a source before comparing it with a masked quotation.
const maskDatasets = (text: string): string =>
  text.replace(/(?<![A-Za-z0-9_/.])([A-Za-z][A-Za-z0-9_-]*(?:\/[A-Za-z0-9_.-]+)+)(?=@|\b)/g, (dataset) =>
    dataset.split('/').map((part) => `${part.slice(0, 2)}…`).join('/'));
const maskBuildFolder = (text: string): string =>
  text.replace(/~\/\.cargo\/[a-z]+/g, '<build folder>');
const maskSources = (text: string): string => maskBuildFolder(maskDatasets(text));
const man = (page: string): string => execFileSync('man', [page], { encoding: 'utf8' });
const read = (path: string): string => readFileSync(path, 'utf8');
// The old handover is not on disk: it was sorted into records and its text stays at this commit.
// A clone without the commit answers nothing, and the check says it was skipped rather than passing.
const oldHandover = (): string => {
  try {
    return execFileSync('git', ['show', `c84e2f1dbf:${OLD_HANDOVER}`], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  } catch {
    return '';
  }
};

type Check = {
  /** The words the page quotes, as the page writes them. */
  quote: string;
  /** The file or command the page names beside the quotation. */
  source: string;
  text?: string;
};

const checks: Check[] = [
  {
    quote: 'Block cloning allows to create multiple references to a single block.  It is\nmuch faster than copying the data (as the actual data is neither read nor\nwritten) and takes no additional space.  Blocks can be cloned across datasets\nunder some conditions (like equal recordsize, the same master encryption key,\netc.).  ZFS tries its best to clone across datasets including encrypted ones.\nThis is limited for various (nontrivial) reasons depending on the OS and/or\nZFS internals.',
    source: 'man zpool-features',
    text: man('zpool-features'),
  },
  {
    quote: 'written\t\t   The amount of space referenced by this dataset, that\n\t\t\t   was\twritten\t since the previous snapshot (i.e. that\n\t\t\t   is not referenced by the previous snapshot).',
    source: 'man zfsprops',
    text: man('zfsprops'),
  },
  {
    quote: 'used\t\t   The amount of space consumed by this dataset and all\n\t\t\t   its descendants.  This is the value that is\tchecked\n\t\t\t   against  this dataset\u0027s quota and reservation.',
    source: 'man zfsprops',
    text: man('zfsprops'),
  },
  {
    quote: 'The\tused  space  of a snapshot (see the “Snapshots”\n\t\t\t   section of zfsconcepts(7)) is space that  is\t refer‐\n\t\t\t   enced  exclusively  by this snapshot.  If this snap‐\n\t\t\t   shot is destroyed, the amount of used space will  be\n\t\t\t   freed.   Space  that is shared by multiple snapshots\n\t\t\t   isn\u0027t accounted for in this metric.\tWhen a snapshot\n\t\t\t   is destroyed, space that was previously shared  with\n\t\t\t   this\t snapshot  can become unique to snapshots adja‐\n\t\t\t   cent to it, thus changing the used  space  of  those\n\t\t\t   snapshots.',
    source: 'man zfsprops',
    text: man('zfsprops'),
  },
  { quote: '# /home holds ~/temp/agent (1.5-2.5 TB, high churn). It keeps up to 25 hourlies;\n# zfs-space-guard deletes the oldest whenever the pool goes over 85% full.\n[zp…/RO…/co…/ho…]\n  use_template = home\n  recursive = yes', source: SANOID, text: read(SANOID) },
  { quote: '[template_home]\n  frequently = 0\n  hourly = 25\n  daily = 0\n  weekly = 0\n  monthly = 0\n  yearly = 0\n  autosnap = yes\n  autoprune = yes', source: SANOID, text: read(SANOID) },
  { quote: 'DATASET=${DATASET:-zp…/RO…/co…/ho…}\nLIMIT=${LIMIT:-85}         # percent of pool capacity\nKEEP=${KEEP:-1}            # newest snapshots that are never deleted', source: GUARD, text: read(GUARD) },
  { quote: '  if ! zfs destroy "${snaps[0]}"; then', source: GUARD, text: read(GUARD) },
  { quote: 'The owner did not decide this', source: DECISION, text: read(DECISION) },
  { quote: 'The dataset and its mount point stay, empty but for the folder `qcow2`', source: DECISION, text: read(DECISION) },
  { quote: 'still copies whatever large ignored file or mounted file system a checkout holds', source: DECISION, text: read(DECISION) },
  { quote: 'You apply, logged (Recommended)', source: HOST_SETUP, text: read(HOST_SETUP) },
  {
    quote: 'Every other change the route makes to this machine',
    source: HOST_SETUP,
    text: read(HOST_SETUP),
  },
  {
    quote: 'the agent runs each with sudo once its step is wired and proven in a guest',
    source: HOST_SETUP,
    text: read(HOST_SETUP),
  },
  {
    quote: 'No step of the route writes `sanoid.conf`,\nsets `com.sun:auto-snapshot`,\nor changes a property on an existing dataset here.',
    source: RUNBOOK,
    text: read(RUNBOOK),
  },
  {
    quote: '`~/temp/agent` stays snapshotted.',
    source: DESKTOP,
    text: read(DESKTOP),
  },
  {
    quote: 'A: <build folder> only (Recommended)',
    source: DESKTOP,
    text: read(DESKTOP),
  },
  {
    quote: 'Worktrees are not necessarily throwaway.',
    source: DESIGN,
    text: read(DESIGN),
  },
  {
    quote: 'Make home recursive and blocklist dirs and datasets that shouldn\u0027t be snapshoted.',
    source: WORKTREE_PLAN,
    text: read(WORKTREE_PLAN),
  },
  {
    quote: 'worktree clones are snapshotted like the rest of home,\nand whatever should not be snapshotted is excluded by name',
    source: WORKTREE_PLAN,
    text: read(WORKTREE_PLAN),
  },
  {
    quote: 'Home\u0027s entry becomes recursive;\nworktree clones and the pnpm store stay snapshotted',
    source: WORKTREE_PLAN,
    text: read(WORKTREE_PLAN),
  },
  {
    quote: 'Accepted 2026-11-19 in the question tool',
    source: DECISION.replace('owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md', 'cli-git-zfs-worktree-design.md'),
    text: read('doc/decision/cli-git-zfs-worktree-design.md'),
  },
  {
    quote: 'is removed by the next command',
    source: README,
    text: read(README),
  },
  {
    quote: 'when the record written beside the stage\u0027s claim names the object still standing at that name',
    source: README,
    text: read(README),
  },
  {
    quote: 'and the folder holds nothing that record cannot account for',
    source: README,
    text: read(README),
  },
  {
    quote: 'a stage nothing proves is named,\nleft whole,\nand keeps its claim',
    source: README,
    text: read(README),
  },
  {
    quote: 'Allow mounting on a busy directory or a directory which already contains files or directories.  This is the default mount behavior for Linux and FreeBSD file systems.  On these platforms the property is on by default.',
    source: 'man zfsprops',
    text: man('zfsprops'),
  },
  {
    quote: 'Perform an overlay mount.\nAllows mounting in non-empty mountpoint',
    source: 'man zfs-mount',
    text: man('zfs-mount'),
  },
  {
    quote: '`<build folder>` gets a snapshot-free dataset;\n`~/temp/agent` stays snapshotted.',
    source: DESKTOP,
    text: read(DESKTOP),
  },
  {
    quote: 'Superseded on 2026-09-14',
    source: DESKTOP,
    text: read(DESKTOP),
  },
  {
    quote: 'moved verbatim on 2026-11-23',
    source: DESKTOP,
    text: read(DESKTOP),
  },
  {
    quote: 'Answers through the question tool and words typed in the session',
    source: `git show c84e2f1dbf:${OLD_HANDOVER}`,
    text: oldHandover(),
  },
  {
    quote: 'the decided sanoid coverage no longer names the dataset destroyed on 2026-11-30',
    source: 'git log -1 --format=%s 3b10821a30',
    text: subject('3b10821a30'),
  },
  {
    quote: 'an ignored-state copy stays on the checkout\u0027s own file system',
    source: 'git log -1 --format=%s b7b0a0e627',
    text: subject('b7b0a0e627'),
  },
  {
    quote: 'An ignored-state copy leaves out files on another file system and is not made again once it has ended',
    source: 'git log -1 --format=%s 3d083152cc',
    text: subject('3d083152cc'),
  },
  {
    quote: 'a stage is removed once the process that made it is proved gone',
    source: 'git log -1 --format=%s dca708cc02',
    text: subject('dca708cc02'),
  },
  {
    quote: 'a stage a live command is filling is never removed',
    source: 'git log -1 --format=%s 30d7ee55b8',
    text: subject('30d7ee55b8'),
  },
  { quote: '`FICLONE` returns `EXDEV` across datasets,\nbut a successful `copy_file_range` can share blocks across datasets\nwith the same data key.\nAn encryption root alone is not the same key', source: DESIGN, text: read(DESIGN) },
  { quote: 'Each living clone pins its checkout origin', source: DESIGN, text: read(DESIGN) },
  { quote: 'stays on the checkout\u0027s own file system', source: JOINED, text: read(JOINED) },
  { quote: 'a mount point inside a checkout is left out whole and said in one line', source: JOINED, text: read(JOINED) },
  { quote: 'ended before it finished', source: UNFILLED, text: read(UNFILLED) },
  { quote: 'the clone request that copies its bytes when the filesystem can', source: COPYING, text: read(COPYING) },
  {
    quote: 'Nov 30 01:00:02 ... INFO: pruning zp…/RO…/co…/ho…@autosnap_2026-11-29_05:00:01_hourly ...',
    source: 'journalctl --no-pager --unit=sanoid-prune.service or prunings-of-home-2026-11-30.txt',
    text: (() => {
      const live = execFileSync('journalctl', ['--no-hostname', '--no-pager', '--unit=sanoid-prune.service', '--since', '2026-11-30 00:59:00', '--until', '2026-11-30 01:01:00', '--lines', '200'], { encoding: 'utf8' });
      return !live.includes('INFO: pruning') ? read('doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset-evidence/prunings-of-home-2026-11-30.txt') : live;
    })(),
  },
  {
    quote: 'Nov 30 02:15:00 ... INFO: pruning zp…/RO…/co…/ho…@autosnap_2026-11-29_06:00:00_hourly ...',
    source: 'journalctl --no-pager --unit=sanoid-prune.service or prunings-of-home-2026-11-30.txt',
    text: (() => {
      const live = execFileSync('journalctl', ['--no-hostname', '--no-pager', '--unit=sanoid-prune.service', '--since', '2026-11-30 02:14:00', '--until', '2026-11-30 02:16:00', '--lines', '200'], { encoding: 'utf8' });
      return !live.includes('INFO: pruning') ? read('doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset-evidence/prunings-of-home-2026-11-30.txt') : live;
    })(),
  },
  {
    quote: 'Nov 29 19:15:37 ... INFO: pruning zp…/RO…/co…/ho…@autosnap_2026-11-28_23:00:00_hourly ...',
    source: 'journalctl --no-pager --unit=sanoid-prune.service or prunings-of-home-2026-11-30.txt',
    text: (() => {
      const live = execFileSync('journalctl', ['--no-hostname', '--no-pager', '--unit=sanoid-prune.service', '--since', '2026-11-29 19:14:00', '--until', '2026-11-29 19:17:00', '--lines', '200'], { encoding: 'utf8' });
      return !live.includes('INFO: pruning') ? read('doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset-evidence/prunings-of-home-2026-11-30.txt') : live;
    })(),
  },
];

// `zpool history` is not run here: the brief for this round allows zfs list, zfs get, zpool list and
// zpool get, and no other zfs or zpool verb. The refusal the page quotes was observed by the first
// round and is not re-checked.

const openzfs = process.argv[2];
if (openzfs) {
  checks.push({
    quote: '\t/*\n\t * Cloning across encrypted datasets is possible only if they\n\t * share the same master key.\n\t */\n\tif (inos != outos && inos->os_encrypted &&\n\t    !dmu_objset_crypto_key_equal(inos, outos)) {\n\t\tzfs_exit_two(inzfsvfs, outzfsvfs, FTAG);\n\t\treturn (SET_ERROR(EXDEV));\n\t}',
    source: `${openzfs}/module/zfs/zfs_vnops.c`,
    text: read(`${openzfs}/module/zfs/zfs_vnops.c`),
  });
}

const pages: string = read(RECORD) + read(PROPOSAL);
const collapsedPages: string = collapse(maskSources(pages));
let failures = 0;
for (const check of checks) {
  const maskedQuote = maskSources(collapse(check.quote));
  const maskedText = maskSources(collapse(check.text ?? ''));
  const onPage = collapsedPages.includes(maskedQuote);
  const elided = maskedQuote.split(' ... ');
  const atSource = elided.length > 1
    ? elided.every((fragment) => maskedText.includes(fragment))
    : maskedText.includes(maskedQuote);
  const verdict = !onPage ? 'NOT ON THE PAGES' : atSource ? 'ok' : 'MISMATCH';
  if (verdict !== 'ok') failures += 1;
  console.log(`${verdict}\t${check.source}\t${collapse(check.quote).slice(0, 70)}`);
}
if (oldHandover() === '') {
  console.log(`SKIPPED\tgit show c84e2f1dbf:${OLD_HANDOVER}\tthe old handover's heading, absent from this clone`);
}
if (!openzfs) console.log('SKIPPED\tOpenZFS source (its clone has expired); pass the clone path to check that quotation');
console.log(failures === 0 ? 'every quotation checked out' : `${failures} quotation(s) did not`);
process.exitCode = failures === 0 ? 0 : 1;
