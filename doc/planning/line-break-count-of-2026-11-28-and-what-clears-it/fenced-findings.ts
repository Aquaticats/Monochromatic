// How many of the rule's findings sit inside a fenced code block, per folder.
import { readFileSync, writeFileSync } from 'node:fs'

const root: string = process.argv[2] ?? ''
const runPath: string = process.argv[3] ?? ''
const outPath: string = process.argv[4] ?? '/dev/stdout'

type Finding = { code: string; filename: string; labels: { span: { line: number } }[] }
const findings: Finding[] = readFileSync(runPath, 'utf8')
  .split('\n')
  .filter((line: string): boolean => line.length > 0)
  .map((line: string): Finding => JSON.parse(line) as Finding)
  .filter((finding: Finding): boolean => finding.code === 'markdown/semantic-line-breaks')

const fenceMaskCache: Map<string, boolean[]> = new Map()
const fenceMask = (filename: string): boolean[] => {
  const cached: boolean[] | undefined = fenceMaskCache.get(filename)
  if (cached !== undefined) return cached
  const lines: string[] = readFileSync(`${root}/${filename}`, 'utf8').split('\n')
  const mask: boolean[] = []
  let inFence: boolean = false
  for (const line of lines) {
    if (/^[ \t]*(```|~~~)/.test(line)) {
      mask.push(true)
      inFence = !inFence
      continue
    }
    mask.push(inFence)
  }
  fenceMaskCache.set(filename, mask)
  return mask
}

let insideFence: number = 0
let outsideFence: number = 0
const perFile: Map<string, { inside: number; outside: number }> = new Map()
for (const finding of findings) {
  const mask: boolean[] = fenceMask(finding.filename)
  const line: number = finding.labels[0]?.span.line ?? 0
  const inside: boolean = mask[line - 1] === true
  if (inside) insideFence += 1
  else outsideFence += 1
  const row = perFile.get(finding.filename) ?? { inside: 0, outside: 0 }
  if (inside) row.inside += 1
  else row.outside += 1
  perFile.set(finding.filename, row)
}

const out: string[] = []
out.push(`findings: ${findings.length}`)
out.push(`findings whose line sits inside a fenced code block: ${insideFence}`)
out.push(`findings in prose: ${outsideFence}`)
out.push('')
out.push('files holding a finding inside a fence (inside, outside, file):')
for (const [filename, row] of [...perFile.entries()].sort((left, right): number => right[1].inside - left[1].inside)) {
  if (row.inside === 0) continue
  out.push(`${row.inside}\t${row.outside}\t${filename}`)
}
writeFileSync(outPath, `${out.join('\n')}\n`)
