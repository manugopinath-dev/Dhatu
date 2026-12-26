import type { Role } from './reading.ts'

export type Tool = {
  name: string
  /** The Sanskrit root of its action, such as `preṣ` for sending. It makes the tool work without examples, and in Sanskrit. */
  root?: string
  /** Where each input comes from: a role in the sentence, or the time in it. With a list, the first one that is there. */
  inputs?: Record<string, Source | Source[]>
}
export type Source = Role | 'time'

/** Everything Dhatu needs to understand requests for some tools. It holds no code, so it is safe to load from outside. */
export type Skill = {
  tools: Tool[]
  /** For each feature, a whole number per tool, and a last one for requests that no tool fits. */
  weights: Map<string, Int32Array>
  /** Below this lead per feature, Dhatu says that it isn't sure. */
  sureFrom: number
}

const MAX_TEXT = 2_000_000
const ROLES = new Set(['karta', 'karma', 'karana', 'sampradana', 'apadana', 'adhikarana', 'time'])

/**
 * Turns a skill into a short string of the 45 characters that QR codes store best. A QR code holds up to 4,296 of them.
 */
export async function packSkill({ tools, weights, sureFrom }: Skill): Promise<string> {
  const entries = [...weights].filter(([, row]) => row.some(Boolean)).sort(([a], [b]) => (a < b ? -1 : 1))
  const text = [
    JSON.stringify({ v: 1, sureFrom, tools }),
    entries.map(([feature]) => feature).join('\t'),
    entries.map(([, row]) => packRow(row)).join(' '),
  ].join('\n')
  return toBase45(await pipe(new TextEncoder().encode(text), new CompressionStream('deflate-raw'), Infinity))
}

/** Reads a packed skill. It throws if the string is damaged or isn't a skill. */
export async function unpackSkill(packed: string): Promise<Skill> {
  const bytes = await pipe(fromBase45(packed), new DecompressionStream('deflate-raw'), MAX_TEXT)
  const [head = '', features = '', rows = ''] = new TextDecoder().decode(bytes).split('\n')
  const { v, sureFrom, tools } = JSON.parse(head)
  if (v !== 1 || !Number.isInteger(sureFrom) || !Array.isArray(tools) || !tools.every(isTool)) throw new Error('This is not a Dhatu skill')
  const packedRows = rows.split(' ')
  const weights = new Map(features ? features.split('\t').map((feature, i) => [feature, unpackRow(packedRows[i] ?? '', tools.length + 1)] as const) : [])
  return { tools, sureFrom, weights }
}

function isTool(tool: Tool): boolean {
  return (
    typeof tool?.name === 'string' &&
    (tool.root === undefined || typeof tool.root === 'string') &&
    (tool.inputs === undefined || (typeof tool.inputs === 'object' && tool.inputs !== null && Object.values(tool.inputs).every((from) => [from].flat().every((source) => ROLES.has(source)))))
  )
}

/** Most numbers are zero, so only the others are written: "c3f-1" is 3 for the third tool and -1 for the sixth. */
const packRow = (row: Int32Array) => [...row].map((value, i) => (value ? letters(i) + value : '')).join('')
function unpackRow(text: string, size: number): Int32Array {
  const row = new Int32Array(size)
  for (const [, name = '', value] of text.matchAll(/([a-z]+)(-?\d+)/g)) {
    const index = [...name].reduce((sum, letter) => sum * 26 + letter.charCodeAt(0) - 96, 0) - 1
    if (index >= size) throw new Error('This is not a Dhatu skill')
    row[index] = Number(value)
  }
  return row
}
/** 0 is a, 25 is z, 26 is aa. */
const letters = (index: number): string => (index < 26 ? '' : letters(Math.trunc(index / 26) - 1)) + String.fromCharCode(97 + (index % 26))

export async function pipe(bytes: Uint8Array<ArrayBuffer>, through: CompressionStream | DecompressionStream, limit: number): Promise<Uint8Array<ArrayBuffer>> {
  const chunks: Uint8Array[] = []
  let size = 0
  for await (const chunk of new Blob([bytes]).stream().pipeThrough(through) as unknown as AsyncIterable<Uint8Array>) {
    size += chunk.length
    // A tiny string can unpack into gigabytes.
    if (size > limit) throw new Error('This skill is too large')
    chunks.push(chunk)
  }
  const all = new Uint8Array(size)
  let at = 0
  for (const chunk of chunks) {
    all.set(chunk, at)
    at += chunk.length
  }
  return all
}

// Base45, as in RFC 9285: two bytes become three characters.
const ALPHABET = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:'
function toBase45(bytes: Uint8Array): string {
  let out = ''
  for (let i = 0; i < bytes.length; i += 2) {
    const isPair = i + 1 < bytes.length
    let value = isPair ? bytes[i]! * 256 + bytes[i + 1]! : bytes[i]!
    for (let n = isPair ? 3 : 2; n > 0; n--) {
      out += ALPHABET[value % 45]
      value = Math.trunc(value / 45)
    }
  }
  return out
}
function fromBase45(text: string): Uint8Array<ArrayBuffer> {
  const out: number[] = []
  for (let i = 0; i < text.length; i += 3) {
    const digits = [...text.slice(i, i + 3)].map((char) => ALPHABET.indexOf(char))
    const value = digits.reduceRight((sum, digit) => sum * 45 + digit, 0)
    if (digits.length === 1 || digits.includes(-1) || value > (digits.length === 3 ? 0xffff : 0xff)) throw new Error('This is not a Dhatu skill')
    if (digits.length === 3) out.push(value >> 8)
    out.push(value & 255)
  }
  return new Uint8Array(out)
}
