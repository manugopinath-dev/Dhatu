/** The Rust version must decide like the TypeScript. This runs both on the same sentences and compares every answer. */
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { before, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { DEVICES, makeSentences } from '../bench/devices.ts'
import { makeRustTables } from '../rust/make-tables.ts'
import { decide, learn, ROOTS, unpackSkill, type Decision, type Examples, type LearnOptions, type Skill, type Tool } from '../src/index.ts'

const folder = fileURLToPath(new URL('../rust', import.meta.url))
const file = (path: string) => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8')
const hasCargo = spawnSync('cargo', ['--version']).status === 0
// On GitHub it always has to run.
const skip = !hasCargo && !process.env.CI && 'there is no Rust compiler'

type Job = { packed?: string; tools?: Tool[]; examples?: Examples; sentences: string[] } & LearnOptions

function compare(skill: Skill, job: Job) {
  const { status, stdout, stderr } = spawnSync('cargo', ['run', '--quiet', '--release', '--example', 'compare'], { cwd: folder, input: `${JSON.stringify(job)}\n`, encoding: 'utf8', maxBuffer: 1e9 })
  assert.equal(status, 0, stderr)
  const { sureFrom, decisions } = JSON.parse(stdout) as { sureFrom: number; decisions: Decision[] }
  assert.equal(sureFrom, skill.sureFrom, 'sure from')
  assert.equal(decisions.length, job.sentences.length)
  for (const [i, text] of job.sentences.entries()) assert.deepEqual(decisions[i], decide(skill, text), text)
}

const VERBS = [...new Set(ROOTS.flatMap(({ verbs }) => verbs))]
const STARTS = ['', "don't ", 'do not ', 'never ', "please don't ", 'you should not ', "don't forget to ", 'never forget to ', 'you should ', 'no need to ', 'the order ', 'my call never ', "let's not ", "you can't ", "i can't sleep ", 'why not ', "why don't you ", "won't you ", 'please avoid ', 'make sure you ', "make sure you don't ", 'Asha will ', 'hey google, could you ']
const ENDS = ['the song', 'it', 'Meera the report tomorrow at 5 pm', 'me the news every monday morning', 'the light off in the kitchen', 'it up with a cloth, please', 'the invoice to Asha’s boss on the seventh of march', 'milk from the shop at ten and bread', 'about the trip for two weeks from now', '']
const SANSKRIT = ['पत्रं मित्राय प्रेषय', 'पत्रं मा प्रेषय', 'श्वः पुस्तकं पठ', 'mālāṃ rāmāya dehi', 'दीपं प्रज्वालय कृपया', 'Send Priyā the report', 'नमस्ते', 'send पत्रं to Asha', 'rāmaḥ vanāt phalam ānayati']
const ODD = ['', ' ', '...', '?!', "don't feed the cat", 'weather in Delhi', 'to to to', 'on', 'turn off', 'turn', 'लाइट बंद करो', 'விளக்கை அணை', '⏱ send it', 'SEND IT TO US', 'send me it to Asha', 'do not', 'make sure', "'''", 'email 😀 to Bob the pdf', 'İstanbul send', 'send\u00a0the\tfile\nto Bo.', 'every 3 days open the gate', 'set it for 12:30', 'three days later close the door', 'monday meeting notes, send them',
  ...['.', '।', ' ।', '॥', '。', '｡', '．', '۔', '…', '！', '？', '؟', ';', '；', '؛', '：', '，', '、', ' . .', '.”', '\u200B', '\uFEFF'].flatMap((end) => [`Send the report to Asha${end}`, `Call Asha at ten${end}`, `Turn the light off${end}`, `रामाय पुस्तकं देहि${end}`, `send it to Asha${end}please tell Ravi`]),
  '“Send the report to Asha.”', 'Call Asha at 5：30。', 'Send it to Jose\u0301。', '? . send « it » to Dr. Rao ,', 'As\u200Bha will send it']

const EXAMPLES: Examples = {
  tools: { send: ['send the report', 'email my boss', 'mail it to asha'], play: ['play some jazz', 'play the new album', 'put on a song'], open: ['open the door', 'unlock the gate'] },
  other: ['how tall is everest', 'what is the time', 'nice weather'],
}
const TOOLS: Tool[] = [
  { name: 'send', root: 'preṣ', inputs: { to: 'sampradana', what: 'karma', when: 'time', where: ['adhikarana', 'apadana'] } },
  { name: 'play', root: 'vāday', inputs: { what: 'karma' } },
  { name: 'open' },
]

// New verbs reach the Rust by themselves.
before(() => {
  if (!skip && file('rust/src/tables.rs') !== makeRustTables()) writeFileSync(new URL('../rust/src/tables.rs', import.meta.url), makeRustTables())
})

test('Rust reads sentences like TypeScript', { skip }, () => {
  const forms = VERBS.flatMap((verb) => [verb, `${verb}ing`, `${verb}ed`])
  const sentences = [
    ...STARTS.flatMap((start) => forms.map((verb, i) => `${start}${verb} ${ENDS[i % ENDS.length]}`)),
    ...STARTS.flatMap((start) => ENDS.flatMap((end) => ['send', 'Turn', 'wake'].map((verb) => `${start}${verb} ${end}`))),
    ...SANSKRIT, ...ODD,
  ]
  compare(learn(TOOLS, EXAMPLES), { tools: TOOLS, examples: EXAMPLES, sentences })
  // Without examples, only the roots choose the tool.
  const none = { tools: {} }
  compare(learn(TOOLS, none), { tools: TOOLS, examples: none, sentences: [...SANSKRIT, ...ODD, 'send it to Asha'] })
})

test('Rust learns like TypeScript, also a small skill', { skip }, () => {
  const { other, ...tools } = makeSentences(40)
  const names: Tool[] = DEVICES.map(({ name }) => ({ name }))
  const sentences = Object.values(makeSentences(60, 99)).flat()
  for (const options of [{}, { maxFeatures: 300, maxWeight: 3 }]) {
    compare(learn(names, { tools, other }, options), { tools: names, examples: { tools, other }, ...options, sentences })
  }
})

test('Rust reads packed skills', { skip }, async () => {
  for (const path of ['examples/devices.skill.txt', 'examples/assistant.skill.txt']) {
    const packed = file(path).trimEnd()
    compare(await unpackSkill(packed), { packed, sentences: [...Object.values(makeSentences(40, 7)).flat(), ...SANSKRIT, ...ODD] })
  }
})
