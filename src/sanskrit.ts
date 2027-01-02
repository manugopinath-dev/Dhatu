import { KINDS, parse, stemOf, type Grammar, type Word } from './grammar.ts'
import type { Reading, Role } from './reading.ts'

const VOWELS: Record<string, string> = { अ: 'a', आ: 'ā', इ: 'i', ई: 'ī', उ: 'u', ऊ: 'ū', ऋ: 'ṛ', ॠ: 'ṝ', ए: 'e', ऐ: 'ai', ओ: 'o', औ: 'au' }
const SIGNS: Record<string, string> = { 'ा': 'ā', 'ि': 'i', 'ी': 'ī', 'ु': 'u', 'ू': 'ū', 'ृ': 'ṛ', 'ॄ': 'ṝ', 'े': 'e', 'ै': 'ai', 'ो': 'o', 'ौ': 'au', '्': '' }
const CONSONANTS: Record<string, string> = {
  क: 'k', ख: 'kh', ग: 'g', घ: 'gh', ङ: 'ṅ', च: 'c', छ: 'ch', ज: 'j', झ: 'jh', ञ: 'ñ', ट: 'ṭ', ठ: 'ṭh', ड: 'ḍ', ढ: 'ḍh', ण: 'ṇ',
  त: 't', थ: 'th', द: 'd', ध: 'dh', न: 'n', प: 'p', फ: 'ph', ब: 'b', भ: 'bh', म: 'm', य: 'y', र: 'r', ल: 'l', व: 'v', श: 'ś', ष: 'ṣ', स: 's', ह: 'h', ळ: 'ḷ',
}
const OTHERS: Record<string, string> = { 'ं': 'ṃ', 'ः': 'ḥ', 'ँ': 'm̐', 'ऽ': "'", '।': '.' }

/** Devanagari to IAST, the usual way to write Sanskrit in Latin letters. Other text stays as it is. */
export function toIast(text: string): string {
  let out = ''
  const letters = [...text.normalize('NFC')]
  for (const [i, letter] of letters.entries()) {
    const consonant = CONSONANTS[letter]
    if (consonant) out += consonant + (SIGNS[letters[i + 1] ?? ''] === undefined ? 'a' : '')
    else out += VOWELS[letter] ?? SIGNS[letter] ?? OTHERS[letter] ?? letter
  }
  return out
}

/**
 * Each root with the forms people use to ask for it: "do it" (send!), "may it be done", and "he does it".
 * Without a learned grammar, only these forms are known. Add a line to teach more.
 */
const VERBS: Record<string, string> = {
  preṣ: 'preṣaya preṣayatu preṣayati',
  sthāpay: 'sthāpaya sthāpayatu sthāpayati',
  kṛ: 'kuru karotu karoti racaya racayatu racayati',
  yuj: 'yojaya yojayatu yojayati',
  lup: 'lopaya lopayatu lopayati',
  anviṣ: 'anviṣya anviṣyatu anviṣyati',
  dṛś: 'paśya paśyatu paśyati darśaya darśayatu darśayati',
  kath: 'kathaya kathayatu kathayati vada vadatu vadati',
  prach: 'pṛccha pṛcchatu pṛcchati',
  paṭh: 'paṭha paṭhatu paṭhati',
  likh: 'likha likhatu likhati',
  smṛ: 'smara smaratu smarati smāraya smārayatu smārayati',
  vāday: 'vādaya vādayatu vādayati',
  jāgṛ: 'jāgaraya jāgarayatu jāgarayati',
  udghāṭ: 'udghāṭaya udghāṭayatu udghāṭayati',
  pidhā: 'pidhehi pidadhātu pidadhāti',
  prajval: 'prajvālaya prajvālayatu prajvālayati',
  nirvāp: 'nirvāpaya nirvāpayatu nirvāpayati',
  krī: 'krīṇīhi krīṇātu krīṇāti',
  dā: 'dehi dadātu dadāti yaccha yacchatu yacchati',
  ānī: 'ānaya ānayatu ānayati',
  gam: 'gaccha gacchatu gacchati',
  parivṛt: 'parivartaya parivartayatu parivartayati',
}
/** The roots that Dhatu knows in Sanskrit without a grammar. */
export const SANSKRIT_ROOTS: ReadonlySet<string> = new Set(Object.keys(VERBS))

const ROOT_OF = new Map(Object.entries(VERBS).flatMap(([root, forms]) => forms.split(' ').map((form) => [form, root] as const)))

/** Singular case endings of the two most common kinds of noun: rāma and patra (-a), and mālā (-ā). */
const ENDINGS: [ending: string, role: Role, stem: string][] = [
  ['āyai', 'sampradana', 'ā'], ['āyām', 'adhikarana', 'ā'], ['āyāḥ', 'apadana', 'ā'], ['ayā', 'karana', 'ā'], ['ām', 'karma', 'ā'],
  ['āya', 'sampradana', 'a'], ['ena', 'karana', 'a'], ['eṇa', 'karana', 'a'], ['āt', 'apadana', 'a'], ['am', 'karma', 'a'], ['aḥ', 'karta', 'a'], ['e', 'adhikarana', 'a'], ['ā', 'karta', 'ā'],
]
const TIMES = new Set(['adya', 'śvaḥ', 'adhunā', 'idānīm', 'prātaḥ', 'sāyam', 'rātrau', 'pratidinam'])
const NOISE = new Set(['kṛpayā', 'bhoḥ', 'api', 'ca', 'tu', 'eva'])
const NOT = new Set(['mā', 'na', 'no'])
const VERB = KINDS.indexOf('verb')
const WHOLE = new Map<string, unknown>([...ROOT_OF, ...[...TIMES, ...NOISE, ...NOT].map((word) => [word, true] as const)])

const DEVANAGARI = /\p{Script=Devanagari}/u
const LATIN_SANSKRIT = /[āīūṛṝṅñṭḍṇśṣḥṃ]/

/** Reads a simple Sanskrit sentence, or gives null if it holds no Sanskrit verb that Dhatu knows. */
export function readSanskrit(text: string, grammar?: Grammar): Reading | null {
  if (!DEVANAGARI.test(text) && !LATIN_SANSKRIT.test(text)) return null
  // Before a pause or a vowel "patram" keeps its m, and elsewhere it is written with a dot. Both are the same word.
  const list = (toIast(text).toLowerCase().match(/[\p{L}\p{M}']+/gu) ?? []).map((word) => word.replace(/ṃ$/, 'm'))
  if (grammar) return readWithGrammar(parse(grammar, list, WHOLE), grammar)
  const verb = list.find((word) => ROOT_OF.has(word))
  if (!verb) return null

  const reading: Reading = { root: ROOT_OF.get(verb)!, verb, roles: {}, time: null, isNegated: list.some((word) => NOT.has(word)) }
  const times: string[] = []
  for (const word of list) {
    if (word === verb || NOT.has(word) || NOISE.has(word)) continue
    if (TIMES.has(word)) {
      times.push(word)
      continue
    }
    // The ending says the role, so the order of the words doesn't matter.
    const match = ENDINGS.find(([ending]) => word.length > ending.length + 1 && word.endsWith(ending))
    if (match && !reading.roles[match[1]]) reading.roles[match[1]] = word.slice(0, -match[0].length) + match[2]
  }
  reading.time = times.join(' ') || null
  return reading
}

/** Reads any line, with what the grammar knows about its words. A line without a verb has the root null. */
function readWithGrammar(words: Word[], grammar: Grammar): Reading {
  const verb = words.find(({ text }) => ROOT_OF.has(text)) ?? words.find(({ kind }) => kind === 'verb')
  const reading: Reading = { root: verb ? rootOf(verb, grammar) : null, verb: verb?.text ?? null, roles: {}, time: null, isNegated: words.some(({ text }) => NOT.has(text)) }
  const times: string[] = []
  let beginning = ''
  for (const word of words) {
    if (!word.isJoined) beginning = ''
    if (word === verb || NOT.has(word.text) || NOISE.has(word.text)) continue
    if (TIMES.has(word.text)) times.push(word.text)
    if (TIMES.has(word.text) || word.kind === 'verb' || word.kind === 'other' || word.kind === 'genitive' || word.kind === 'vocative') continue
    if (word.kind === 'compound') {
      beginning += `${word.stem}-`
      continue
    }
    // "patram" can be who or what. When someone asks for an action, it is what.
    const isThing = word.kind === 'karta' && word.text.endsWith('am') && ROOT_OF.has(verb?.text ?? '')
    reading.roles[isThing ? 'karma' : word.kind] ??= beginning + word.stem
    beginning = ''
  }
  reading.time = times.join(' ') || null
  return reading
}

/** Other forms of a verb that Dhatu knows lead to the same root: "pṛcchāmi" and "pṛccha" are both prach. */
function rootOf({ text, stem }: Word, { stems }: Grammar): string {
  return ROOT_OF.get(text) ?? [...ROOT_OF].find(([form]) => stemOf(stems, form, VERB) === stem)?.[1] ?? stem
}
