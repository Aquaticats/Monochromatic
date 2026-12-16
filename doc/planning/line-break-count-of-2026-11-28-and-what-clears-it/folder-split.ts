// Per-folder split of the rule's findings: how much sits in files no open branch changes.
import { readFileSync, writeFileSync } from 'node:fs'

const perFilePath: string = process.argv[2] ?? ''
const branchDetailPath: string = process.argv[3] ?? ''
const outPath: string = process.argv[4] ?? '/dev/stdout'

const perFile: Map<string, number> = new Map(
  readFileSync(perFilePath, 'utf8')
    .split('\n')
    .filter((line: string): boolean => line.length > 0)
    .map((line: string): [string, number] => {
      const parts: string[] = line.split('\t')
      return [parts[0] ?? '', Number(parts[1] ?? '0')]
    }),
)

const blocked: Set<string> = new Set(
  readFileSync(branchDetailPath, 'utf8')
    .split('\n')
    .filter((line: string): boolean => line.length > 0)
    .flatMap((line: string): string[] => (line.split(': ')[1] ?? '').split(' '))
    .filter((name: string): boolean => name.length > 0),
)

const folderOf = (filename: string): string => {
  const parts: string[] = filename.split('/')
  if (parts[0] === 'doc') return `doc/${parts[1] ?? ''}`
  if (parts[0] === 'package') return `package/${parts[1] ?? ''}/${parts[2] ?? ''}`
  if (parts[0] === '.agents') return '.agents/skills'
  return parts[0] ?? ''
}

type Row = { folder: string; findings: number; files: number; blockedFiles: number; blockedFindings: number }
const rows: Map<string, Row> = new Map()
for (const [filename, count] of perFile) {
  const folder: string = folderOf(filename)
  const row: Row = rows.get(folder) ?? { folder, findings: 0, files: 0, blockedFiles: 0, blockedFindings: 0 }
  row.findings += count
  row.files += 1
  if (blocked.has(filename)) {
    row.blockedFiles += 1
    row.blockedFindings += count
  }
  rows.set(folder, row)
}

const sorted: Row[] = [...rows.values()].sort((left: Row, right: Row): number => right.findings - left.findings)
const out: string[] = []
out.push('findings\tfiles\tbranch-blocked-files\tfindings-in-blocked-files\tfolder')
for (const row of sorted) {
  out.push(`${row.findings}\t${row.files}\t${row.blockedFiles}\t${row.blockedFindings}\t${row.folder}`)
}
const total: Row = sorted.reduce(
  (sum: Row, row: Row): Row => ({
    folder: 'all',
    findings: sum.findings + row.findings,
    files: sum.files + row.files,
    blockedFiles: sum.blockedFiles + row.blockedFiles,
    blockedFindings: sum.blockedFindings + row.blockedFindings,
  }),
  { folder: 'all', findings: 0, files: 0, blockedFiles: 0, blockedFindings: 0 },
)
out.push(`${total.findings}\t${total.files}\t${total.blockedFiles}\t${total.blockedFindings}\t(all)`)
out.push('')
out.push(`files no open branch changes: ${perFile.size - blocked.size}; findings in them: ${total.findings - total.blockedFindings}`)
out.push('files some open branch changes:')
for (const [filename, count] of perFile) if (blocked.has(filename)) out.push(`  ${count}\t${filename}`)
writeFileSync(outPath, `${out.join('\n')}\n`)
