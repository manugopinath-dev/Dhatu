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
 * Only these forms are known. Add a line to teach more.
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
const ROOT_OF = new Map(Object.entries(VERBS).flatMap(([root, forms]) => forms.split(' ').map((form) => [form, root] as const)))

/** Singular case endings of the two most common kinds of noun: rāma and patra (-a), and mālā (-ā). */
const ENDINGS: [ending: string, role: Role, stem: string][] = [
  ['āyai', 'sampradana', 'ā'], ['āyām', 'adhikarana', 'ā'], ['āyāḥ', 'apadana', 'ā'], ['ayā', 'karana', 'ā'], ['ām', 'karma', 'ā'],
  ['āya', 'sampradana', 'a'], ['ena', 'karana', 'a'], ['eṇa', 'karana', 'a'], ['āt', 'apadana', 'a'], ['am', 'karma', 'a'], ['aḥ', 'karta', 'a'], ['e', 'adhikarana', 'a'], ['ā', 'karta', 'ā'],
]
const TIMES = new Set(['adya', 'śvaḥ', 'adhunā', 'idānīm', 'prātaḥ', 'sāyam', 'rātrau', 'pratidinam'])
const NOISE = new Set(['kṛpayā', 'bhoḥ', 'api', 'ca', 'tu', 'eva'])

const DEVANAGARI = /\p{Script=Devanagari}/u
const LATIN_SANSKRIT = /[āīūṛṝṅñṭḍṇśṣḥṃ]/

/** Reads a simple Sanskrit sentence, or gives null if it holds no Sanskrit verb that Dhatu knows. */
export function readSanskrit(text: string): Reading | null {
  if (!DEVANAGARI.test(text) && !LATIN_SANSKRIT.test(text)) return null
  // Before a pause or a vowel "patram" keeps its m, and elsewhere it is written with a dot. Both are the same word.
  const list = (toIast(text).toLowerCase().match(/[\p{L}\p{M}']+/gu) ?? []).map((word) => word.replace(/ṃ$/, 'm'))
  const verb = list.find((word) => ROOT_OF.has(word))
  if (!verb) return null

  const reading: Reading = { root: ROOT_OF.get(verb)!, verb, roles: {}, time: null, isNegated: list.some((word) => word === 'mā' || word === 'na') }
  const times: string[] = []
  for (const word of list) {
    if (word === verb || word === 'mā' || word === 'na' || NOISE.has(word)) continue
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
