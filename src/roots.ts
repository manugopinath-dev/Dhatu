/**
 * Verb roots (dhātu). Each line is a root, its meaning, and the English verbs that ask for the same action.
 * To teach Dhatu a verb, add it here. Phrasal verbs are written with a space.
 */
const TABLE = `
preṣ | send | send email mail text message forward deliver
sthāpay | set up | set up set schedule arrange book reserve plan
kṛ | do, make | make create do build generate prepare
yuj | join, add | add include put insert append attach place load mount
lup | remove | delete remove cancel erase clear drop
anviṣ | look for | find search look up look for locate
dṛś | see | show see view display check
kath | tell | tell say explain describe
prach | ask | ask
paṭh | read | read
likh | write | write draft compose note type
smṛ | remember | remind remember
vāday | play (music) | play
jāgṛ | wake | wake wake up
udghāṭ | open | open launch unlock
pidhā | close | close shut lock
prajval | light up | turn on switch on light up enable activate power up
nirvāp | put out | turn off switch off shut off disable deactivate kill
ārabh | begin | start restart begin resume reboot run
stambh | stop | stop halt pause freeze shut down
sic | water | water irrigate sprinkle spray
mārjay | clean | clean mop sweep wash wipe scrub disinfect sanitize sanitise tidy
parīkṣ | examine | inspect scan survey examine monitor patrol
spṛś | touch | click tap press double-click right-click
sṛp | glide | scroll
krī | buy | buy order purchase get
dā | give | give pay transfer refund
ānī | bring | bring fetch call carry pick up grab collect retrieve take
gam | go | go
parivṛt | change | change convert update edit move rename
`

export type Root = { root: string; meaning: string; verbs: string[] }

const PARTICLES = new Set(['up', 'for', 'on', 'off', 'down'])

export const ROOTS: Root[] = TABLE.trim().split('\n').map((line) => {
  const [root = '', meaning = '', verbs = ''] = line.split(' | ')
  return { root, meaning, verbs: splitVerbs(verbs) }
})

/** "look up look for" is two verbs of two words. */
function splitVerbs(text: string): string[] {
  const verbs: string[] = []
  for (const word of text.split(' ')) {
    if (PARTICLES.has(word)) verbs.push(`${verbs.pop()} ${word}`)
    else verbs.push(word)
  }
  return [...new Set(verbs)]
}

const BY_VERB = new Map(ROOTS.flatMap(({ root, verbs }) => verbs.map((verb) => [verb, root] as const)))
const BY_ROOT = new Map(ROOTS.map((entry) => [entry.root, entry]))
export const rootMeaning = (root: string): string | undefined => BY_ROOT.get(root)?.meaning

export const IRREGULAR = new Map(Object.entries({
  sent: 'send', made: 'make', did: 'do', done: 'do', built: 'build', found: 'find', saw: 'see', seen: 'see', told: 'tell', said: 'say',
  wrote: 'write', written: 'write', woke: 'wake', bought: 'buy', got: 'get', gave: 'give', given: 'give', paid: 'pay', brought: 'bring',
  went: 'go', shown: 'show', put: 'put', set: 'set', read: 'read',
}))

export const ENDINGS = ['ing', 'ed', 'es', 's', 'd']

/** The forms a verb may have been written from: "scheduling" gives "schedul" and "schedule". */
function baseForms(word: string): string[] {
  const forms = [word]
  const irregular = IRREGULAR.get(word)
  if (irregular) forms.push(irregular)
  for (const ending of ENDINGS) {
    if (!word.endsWith(ending) || word.length - ending.length < 2) continue
    const stem = word.slice(0, -ending.length)
    forms.push(stem, `${stem}e`)
    if (stem.at(-1) === stem.at(-2)) forms.push(stem.slice(0, -1))
  }
  return forms
}

/** The root of an English verb, which may be two words long. `next` is the word after it. */
export function findRoot(word: string, next?: string): { root: string; length: 1 | 2 } | null {
  for (const form of baseForms(word)) {
    const pair = next && BY_VERB.get(`${form} ${next}`)
    if (pair) return { root: pair, length: 2 }
  }
  for (const form of baseForms(word)) {
    const root = BY_VERB.get(form)
    if (root) return { root, length: 1 }
  }
  return null
}
