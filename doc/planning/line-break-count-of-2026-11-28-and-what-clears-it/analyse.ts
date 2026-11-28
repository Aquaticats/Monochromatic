// Read the whole-repository linter run and print the counts the record needs.
import { readFileSync, writeFileSync } from 'node:fs'

const runPath: string = process.argv[2] ?? ''
const root: string = process.argv[3] ?? '.'
const ruleId: string = 'markdown/semantic-line-breaks'

type Finding = {
  code: string
  severity: string
  filename: string
  labels: { span: { line: number; column: number } }[]
}

const findings: Finding[] = readFileSync(runPath, 'utf8')
  .split('\n')
  .filter((line: string): boolean => line.length > 0)
  .map((line: string): Finding => JSON.parse(line) as Finding)

const rule: Finding[] = findings.filter((finding: Finding): boolean => finding.code === ruleId)

const countBy = (key: (finding: Finding) => string): [string, number][] => {
  const counts = new Map<string, number>()
  for (const finding of rule) {
    const name: string = key(finding)
    counts.set(name, (counts.get(name) ?? 0) + 1)
  }
  return [...counts.entries()].sort((left: [string, number], right: [string, number]): number => right[1] - left[1])
}

const topFolder = (filename: string): string => {
  const parts: string[] = filename.split('/')
  if (parts.length === 1) return '(repository root file)'
  return parts[0] ?? ''
}

const packageOf = (filename: string): string => {
  const parts: string[] = filename.split('/')
  if (parts[0] === 'package' && parts.length >= 4) return `${parts[0]}/${parts[1]}/${parts[2]}`
  if (parts[0] === 'package') return parts.slice(0, 2).join('/')
  if (parts.length === 1) return '(repository root file)'
  return parts[0] ?? ''
}

const kindOf = (filename: string): string => {
  const dot: number = filename.lastIndexOf('.')
  const extension: string = dot === -1 ? '(no extension)' : filename.slice(dot)
  if (extension === '.md') return 'Markdown (.md)'
  if (extension === '.mdx') return 'MDX (.mdx)'
  if (extension === '.rs') return 'Rust doc comments (.rs)'
  return `other (${extension})`
}

const severityCounts: Map<string, number> = new Map<string, number>()
for (const finding of rule) severityCounts.set(finding.severity, (severityCounts.get(finding.severity) ?? 0) + 1)

const perFile: Map<string, number> = new Map<string, number>()
for (const finding of rule) perFile.set(finding.filename, (perFile.get(finding.filename) ?? 0) + 1)

const lineCounts: Map<string, number> = new Map<string, number>()
for (const filename of perFile.keys()) {
  const text: string = readFileSync(`${root}/${filename}`, 'utf8')
  let lines: number = 1
  for (const character of text) if (character === '\n') lines += 1
  lineCounts.set(filename, lines)
}

const fileRows: { filename: string; findings: number; lines: number; ratio: number }[] = [...perFile.entries()]
  .map(([filename, count]: [string, number]) => {
    const lines: number = lineCounts.get(filename) ?? 0
    return { filename, findings: count, lines, ratio: count / lines }
  })
  .sort((left, right): number => right.findings - left.findings)

const tenth: typeof fileRows = fileRows.filter((row) => row.ratio > 0.1)
const quarter: typeof fileRows = fileRows.filter((row) => row.ratio > 0.25)
const half: typeof fileRows = fileRows.filter((row) => row.ratio > 0.5)

const format = (rows: [string, number][]): string =>
  rows.map(([name, count]: [string, number]) => `${String(count).padStart(7)}  ${name}`).join('\n')

const out: string[] = []
out.push(`run findings (every rule): ${findings.length}`)
out.push(`rule findings: ${rule.length}`)
out.push(`files with a finding of the rule: ${perFile.size}`)
out.push(`severity: ${format([...severityCounts.entries()])}`)
out.push('')
out.push('by top folder (findings, files):')
for (const [folder] of countBy((finding: Finding): string => topFolder(finding.filename))) {
  const files: number = new Set(rule.filter((f) => topFolder(f.filename) === folder).map((f) => f.filename)).size
  out.push(`${String(rule.filter((f) => topFolder(f.filename) === folder).length).padStart(7)}  ${String(files).padStart(4)}  ${folder}`)
}
out.push('')
out.push('by package (findings, files):')
for (const [name] of countBy((finding: Finding): string => packageOf(finding.filename))) {
  const files: number = new Set(rule.filter((f) => packageOf(f.filename) === name).map((f) => f.filename)).size
  out.push(`${String(rule.filter((f) => packageOf(f.filename) === name).length).padStart(7)}  ${String(files).padStart(4)}  ${name}`)
}
out.push('')
out.push('by kind (findings, files):')
for (const [kind] of countBy((finding: Finding): string => kindOf(finding.filename))) {
  const files: number = new Set(rule.filter((f) => kindOf(f.filename) === kind).map((f) => f.filename)).size
  out.push(`${String(rule.filter((f) => kindOf(f.filename) === kind).length).padStart(7)}  ${String(files).padStart(4)}  ${kind}`)
}
out.push('')
out.push(`files whose findings outnumber a tenth of their lines: ${tenth.length}`)
out.push(`(for comparison) more than a quarter: ${quarter.length}; more than a half: ${half.length}`)
out.push('')
out.push('ten largest files by findings:')
for (const row of fileRows.slice(0, 10)) {
  out.push(`${String(row.findings).padStart(7)}  of ${String(row.lines).padStart(6)} lines  ${(row.ratio * 100).toFixed(1)}%  ${row.filename}`)
}
out.push('')
out.push('files above a tenth of their lines:')
for (const row of tenth) {
  out.push(`${String(row.findings).padStart(7)}  of ${String(row.lines).padStart(6)} lines  ${(row.ratio * 100).toFixed(1)}%  ${row.filename}`)
}

writeFileSync(process.argv[4] ?? '/dev/stdout', `${out.join('\n')}\n`)
writeFileSync(
  process.argv[5] ?? '/dev/stdout',
  `filename\tfindings\tlines\tfindings-per-line\n${fileRows.map((row) => `${row.filename}\t${row.findings}\t${row.lines}\t${row.ratio.toFixed(6)}`).join('\n')}\n`,
)
