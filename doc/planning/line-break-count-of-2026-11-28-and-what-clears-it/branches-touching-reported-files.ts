// Which open branches on the remote change any file the rule reports today.
import { readFileSync, writeFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'

const reportedListPath: string = process.argv[2] ?? ''
const outPath: string = process.argv[3] ?? '/dev/stdout'

const run = (args: string[]): string => {
  try {
    return execFileSync('git', args, { encoding: 'utf8', maxBuffer: 512 * 1024 * 1024 })
  } catch {
    return ''
  }
}

const reported: Set<string> = new Set(
  readFileSync(reportedListPath, 'utf8')
    .split('\n')
    .filter((line: string): boolean => line.length > 0),
)

const branches: string[] = run(['for-each-ref', '--format=%(refname:short)%09%(committerdate:iso-strict)', 'refs/remotes/origin'])
  .split('\n')
  .filter((line: string): boolean => line.length > 0)
  .map((line: string): string => line.split('\t')[0] ?? '')
  .filter((name: string): boolean => name !== 'origin' && name !== 'origin/HEAD')

const rows: string[] = []
const detail: string[] = []
for (const branch of branches) {
  const date: string = run(['log', '-1', '--format=%cI', branch]).trim()
  const changed: string[] = run(['diff', '--name-only', '--no-renames', `origin/main...${branch}`])
    .split('\n')
    .filter((line: string): boolean => line.length > 0)
  const touched: string[] = changed.filter((filename: string): boolean => reported.has(filename))
  rows.push(`${branch.replace(/^origin\//, '')}\t${date}\t${changed.length}\t${touched.length}`)
  if (touched.length > 0) detail.push(`${branch.replace(/^origin\//, '')}: ${touched.join(' ')}`)
}

writeFileSync(
  outPath,
  `branch\tcommitter-date\tfiles-changed\tfiles-the-rule-reports\n${rows.join('\n')}\n`,
)
writeFileSync(`${outPath}.reported-files-per-branch.txt`, `${detail.join('\n')}\n`)
