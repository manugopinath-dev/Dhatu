import type { Grammar } from './grammar.ts'
import { pipe } from './skill.ts'

/** Sorted words share their beginnings, so each one says how many letters to keep from the word before it. */
function packKeys(keys: string[]): string {
  return keys.map((key, i) => {
    const before = keys[i - 1] ?? ''
    let same = 0
    while (same < 35 && same < key.length && key[same] === before[same]) same++
    return same.toString(36) + key.slice(same)
  }).join('\n')
}
function unpackKeys(text: string): string[] {
  let before = ''
  return text.split('\n').map((line) => (before = before.slice(0, parseInt(line[0]!, 36)) + line.slice(1)))
}

/** Points go from -12 to 12, so a letter is enough for each. Zeros in a row become a number. */
const packRow = (row: Int8Array) => [...row].map((value) => (value ? String.fromCharCode(value < 0 ? 96 - value : 64 + value) : '.')).join('').replace(/\.+$/, '').replace(/\.{2,}/g, (dots) => String(dots.length))
function unpackRow(text: string): Int8Array {
  const dots = text.replace(/\d+/g, (count) => '.'.repeat(Number(count)))
  return Int8Array.from(dots, (letter) => (letter === '.' ? 0 : letter > 'Z' ? 96 - letter.charCodeAt(0) : letter.charCodeAt(0) - 64))
}

const sorted = <T>(map: Map<string, T>) => [...map].sort(([a], [b]) => (a < b ? -1 : 1))

export async function packGrammar({ words, letters, splits, kinds, stems }: Grammar): Promise<string> {
  const points = [splits, kinds].flatMap((map) => {
    const rows = sorted(map)
    return [packKeys(rows.map(([key]) => key)), rows.map(([, row]) => packRow(row)).join('\n')]
  })
  const rules = sorted(stems)
  const wordList = sorted(words)
  const text = [JSON.stringify([...letters]), ...points, packKeys(rules.map(([key]) => key)), rules.map(([, rule]) => rule).join('\n'), packKeys(wordList.map(([word]) => word)), wordList.map(([, parts]) => parts).join('\n')].join('\0')
  const bytes = await pipe(new TextEncoder().encode(text), new CompressionStream('deflate-raw'), Infinity)
  let binary = ''
  for (const byte of bytes) binary += String.fromCharCode(byte)
  return btoa(binary)
}

export async function unpackGrammar(packed: string): Promise<Grammar> {
  const bytes = Uint8Array.from(atob(packed), (letter) => letter.charCodeAt(0))
  const parts = new TextDecoder().decode(await pipe(bytes, new DecompressionStream('deflate-raw'), Infinity)).split('\0')
  const [letters = '[]', splitKeys = '', splitRows = '', kindKeys = '', kindRows = '', stemKeys = '', rules = '', wordKeys = '', wordParts = ''] = parts
  const rows = (keys: string, values: string) => {
    const list = values.split('\n')
    return new Map(unpackKeys(keys).map((key, i) => [key, unpackRow(list[i]!)]))
  }
  const pairs = (keys: string, values: string) => {
    const list = values.split('\n')
    return new Map(keys ? unpackKeys(keys).map((key, i) => [key, list[i]!]) : [])
  }
  return {
    words: pairs(wordKeys, wordParts),
    letters: new Map(JSON.parse(letters)),
    splits: rows(splitKeys, splitRows),
    kinds: rows(kindKeys, kindRows),
    stems: pairs(stemKeys, rules),
  }
}
