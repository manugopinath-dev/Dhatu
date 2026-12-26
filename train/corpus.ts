/** Reads the Ramayana and the Mahabharata from the Digital Corpus of Sanskrit (Oliver Hellwig, CC BY 4.0). */
import { execFileSync } from 'node:child_process'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

export type CorpusWord = {
  text: string
  kind: number
  /** Empty for participles, where the corpus gives the verb and not the stem. */
  stem: string
}
/** A word as it stands in the verse, and the words that it is made of. */
export type Joined = { text: string; parts: CorpusWord[] }

const FOLDER = fileURLToPath(new URL('data/dcs/', import.meta.url))
const FILES = 'dcs/data/conllu/files/'
export const EPICS = ['Rāmāyaṇa', 'Mahābhārata']
const CASES: Record<string, number> = { Nom: 0, Acc: 1, Ins: 2, Dat: 3, Abl: 4, Loc: 5, Gen: 6, Voc: 7, Cpd: 10 }

/** Downloads only the texts that are needed, about 260 MB. */
export function download(texts: string[]): void {
  const git = (...args: string[]) => execFileSync('git', ['-C', FOLDER, ...args], { stdio: 'inherit' })
  if (!existsSync(FOLDER)) execFileSync('git', ['clone', '--depth', '1', '--filter=blob:none', '--no-checkout', 'https://github.com/OliverHellwig/sanskrit.git', FOLDER], { stdio: 'inherit' })
  git('sparse-checkout', 'set', '--no-cone', ...texts.map((text) => `/${FILES}${text}/*.conllu`))
  git('checkout')
}

/** Of every ten chapters, one is for the final test and one for trying things out. Training never sees them. */
export function lines(text: string, part: 'train' | 'dev' | 'test' | 'all'): Joined[][] {
  const folder = `${FOLDER}${FILES}${text}/`
  const chapters = readdirSync(folder).filter((name) => name.endsWith('.conllu')).sort()
  return chapters.filter((_, i) => part === 'all' || part === ({ 0: 'test', 5: 'dev' }[i % 10] ?? 'train')).flatMap((name) => readLines(readFileSync(folder + name, 'utf8')))
}

function readLines(file: string): Joined[][] {
  const out: Joined[][] = []
  let line: Joined[] = []
  let last = 0
  for (const row of file.split('\n')) {
    if (row.startsWith('# text =')) {
      if (line.length) out.push(line)
      line = []
      last = 0
    }
    if (!/^\d/.test(row)) continue
    const cells = row.split('\t')
    const [id = '', form = '', stem = '', type, , marks = ''] = cells
    if (id.includes('-')) {
      last = Number(id.split('-')[1])
      line.push({ text: clean(form), parts: [] })
      continue
    }
    const kind = CASES[/Case=(\w+)/.exec(marks)?.[1] ?? ''] ?? (type === 'VERB' && marks.includes('Person') ? 8 : 9)
    const isParticiple = type === 'VERB' && kind < 8
    const word = { text: clean(/Unsandhied=([^|]*)/.exec(cells.at(-1)!)?.[1] || form), kind, stem: isParticiple ? '' : stem.replaceAll('ttr', 'tr') }
    if (Number(id) <= last) line.at(-1)!.parts.push(word)
    else line.push({ text: clean(form), parts: [word] })
  }
  if (line.length) out.push(line)
  return out
}

// The corpus writes pattra, and people today write patra.
const clean = (text: string) => text.toLowerCase().replaceAll(' ', '').replaceAll('ttr', 'tr').replace(/ṃ$/, 'm')
