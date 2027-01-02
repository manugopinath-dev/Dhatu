/** The C++ version must decide like the TypeScript. This compiles it with new tables and compares the two. */
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { copyFileSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { after, before, test } from 'node:test'
import { DEVICES, makeSentences } from '../bench/devices.ts'
import { makeTables } from '../cpp/make-tables.ts'
import { decide, learn, ROOTS, talk, type Examples } from '../src/index.ts'
import { rank } from '../src/learn.ts'
import { features } from '../src/text.ts'

const compiler = process.env.CXX ?? 'c++'
const hasCompiler = spawnSync(compiler, ['--version']).status === 0
// On GitHub it always has to run.
const skip = !hasCompiler && !process.env.CI && 'there is no C++ compiler'
const folder = mkdtempSync(join(tmpdir(), 'dhatu-'))
const program = join(folder, 'compare')
after(() => rmSync(folder, { recursive: true }))

before(() => {
  if (skip) return
  for (const file of ['dhatu.h', 'dhatu_talk.h', 'compare.cpp']) copyFileSync(new URL(`../cpp/${file}`, import.meta.url), join(folder, file))
  writeFileSync(join(folder, 'dhatu_tables.h'), makeTables())
  execFileSync(compiler, ['-std=c++17', '-O2', '-Wall', '-Wextra', join(folder, 'compare.cpp'), '-o', program])
})

/** Both learn the same examples and decide about the same sentences. */
function compare(names: string[], examples: Examples, sentences: string[]) {
  const skill = learn(names.map((name) => ({ name })), examples)
  const lines = [`b\t${names.length}\t`]
  for (const [i, name] of names.entries()) for (const text of examples.tools[name] ?? []) lines.push(`e\t${i}\t${text}`)
  for (const text of examples.other ?? []) lines.push(`e\t-1\t${text}`)
  lines.push('l\t0\t', ...sentences.map((text) => `d\t0\t${text}`))
  const [sureFrom, ...answers] = execFileSync(program, { input: lines.join('\n'), encoding: 'utf8', maxBuffer: 1e8 }).trim().split('\n')
  assert.equal(Number(sureFrom), skill.sureFrom, 'sure from')
  assert.equal(answers.length, sentences.length)
  for (const [i, text] of sentences.entries()) {
    const [action, tool, lead, isNegated] = answers[i]!.split(' ')
    const wanted = rank(skill.weights, features(text), names.length + 1)
    assert.deepEqual([Number(tool), Number(lead)], [wanted.label === names.length ? -1 : wanted.label, wanted.lead], text)
    const decision = decide(skill, text)
    // Sanskrit has its own rules in TypeScript, and C++ leaves it out.
    if (/\p{Script=Devanagari}/u.test(text) || !decision.reading.root) continue
    assert.deepEqual([action, isNegated === '1'], [decision.action, decision.reading.isNegated], text)
  }
}

const VERBS = [...new Set(ROOTS.flatMap(({ verbs }) => verbs))]

test('C++ decides about devices like TypeScript', { skip }, () => {
  const { other, ...tools } = makeSentences(40)
  compare(DEVICES.map(({ name }) => name), { tools, other }, Object.values(makeSentences(60, 99)).flat())
})

test('C++ knows every verb, its forms and "not" like TypeScript', { skip }, () => {
  const examples = {
    tools: { send: ['send the report', 'email my boss', 'mail it to asha'], play: ['play some jazz', 'play the new album', 'put on a song'], open: ['open the door', 'unlock the gate'] },
    other: ['how tall is everest', 'what is the time', 'nice weather'],
  }
  const starts = ['', "don't ", 'dont ', 'do not ', 'never ', "please don't ", "won't ", 'you should not ', 'you must not ', "don't forget to ", 'do not forget to ', 'you must not forget to ', 'dont forget to ', 'never forget to ', 'please do not ', 'you should ', 'no need to ', 'the order ', 'my call never ', 'stop ',
    'can you not ', "let's not ", 'cannot ', "you can't ", "i can't sleep ", 'why not ', "why don't you ", 'why dont we ', "won't you ", 'please avoid ', 'make sure you ', "make sure you don't ", 'please make sure to ', "go ahead and don't "]
  const forms = VERBS.flatMap((verb) => [verb, `${verb}ing`, `${verb}s`, `${verb}ed`])
  compare(Object.keys(examples.tools), examples, [
    ...starts.flatMap((start) => forms.map((verb) => `${start}${verb} the song`)),
    ...starts.flatMap((start) => ['turn the light off', 'switch the lamp on please', 'wake my brother up tomorrow', 'shut it down in the kitchen'].map((text) => start + text)),
    ...'sent made did done built found saw seen told said wrote written woke bought got gave given paid brought went shown put set read'.split(' ').map((verb) => `we ${verb} it`),
  ])
})

test('C++ cuts every alphabet into words like TypeScript', { skip }, () => {
  const odd = [
    'CAFÉ cafe\u0301 Ünïcode', 'क़लम क\u093cलम ड़ र\u093c', 'നമസ്കാരം കഥ', 'வணக்கம் கதை', 'হ্যালো গল্প', 'ਗੱਲ ਸੁਣੋ', 'કહાની', 'తెలుగు కథ',
    'don’t stop 🙂 now', 'ŚRĪ ṚTA ĀNAYA', '१० मिनट', '½ cup', 'naïve\tco-operate', 'As\u200Bha\uFEFF', ' ', 'a', 'I', '...', "'", 'ÀÉÎÕÜ ŽŠČ ĳ', 'scheduling stopped making brought lights',
  ]
  const tools = { story: ['tell me a story', 'कहानी सुनाओ', ...odd.slice(0, 11)], light: ['turn the lights off', 'switch on the lamp', ...odd.slice(11)], call: ['call my brother', 'phone home', 'please ring ravi'] }
  compare(Object.keys(tools), { tools, other: ['what is this', 'nothing much'] }, [...odd, ...odd.map((text) => `${text} story`), 'tell stories', 'lights'])
})

const PUMP: Examples = {
  tools: {
    'start the pump': ['start the pump', 'turn on the pump', 'water the field', 'give the plants some water', 'run the pump', 'irrigate the field', 'water the north field for 5 minutes'],
    'stop the pump': ['stop the pump', 'turn off the pump', 'switch the water off', 'no more water', 'shut the pump down'],
    'open the gate': ['open the gate', 'unlock the gate', 'let me in', 'open up', 'get the gate open'],
  },
  other: ['what is the time', 'tell me a joke', 'how are you', 'play some music', 'call my brother', 'the soil is red'],
}
const NAMES = Object.keys(PUMP.tools)

/** Runs a conversation in C++. `setup` says what the tools need. */
function hear(setup: string[], sentences: string[]) {
  const input = [
    `b\t${NAMES.length}\t`, ...NAMES.map((name) => `n\t0\t${name}`),
    ...NAMES.flatMap((name, i) => PUMP.tools[name]!.map((text) => `e\t${i}\t${text}`)), ...PUMP.other!.map((text) => `e\t-1\t${text}`),
    'l\t0\t', 't\t0\t', ...setup, ...sentences.map((text) => (/^[a-z]\t/.test(text) ? text : `s\t0\t${text}`)),
  ]
  return execFileSync(program, { input: input.join('\n') + '\n', encoding: 'utf8' }).split('\n').slice(1, -1).map((line) => {
    const [action, tool, question, first, second, text, isWaiting] = line.split('\t')
    return { action, tool: Number(tool), question, values: [Number(first), Number(second)], text, isWaiting: isWaiting === '1' }
  })
}
const FIELD = '|\t0\tWhich field?\tnorth|south|the big field'
const MINUTES = '#\t0\tFor how many minutes?'

test('C++ asks for what a tool needs, waits, and goes on', { skip }, () => {
  const [first, second, third] = hear([FIELD, MINUTES], ['start the pump', 'north', 'twenty five minutes'])
  assert.deepEqual([first!.action, first!.question, first!.isWaiting], ['ask', 'Which field?', true])
  assert.equal(second!.question, 'For how many minutes?')
  assert.deepEqual([third!.action, third!.tool, third!.values, third!.isWaiting], ['call', 0, [0, 25], false])

  const values = (...sentences: string[]) => hear([FIELD, MINUTES], sentences).at(-1)!
  assert.deepEqual(values('start the pump', 'the north one for 10').values, [0, 10])
  assert.deepEqual(values('start the pump', 'the big field', 'a hundred').values, [2, 100])
  assert.deepEqual(values('start the pump', 'the big field', 'two hundred').values, [2, 200])
  // Two choices in one answer are a doubt too.
  assert.equal(values('start the pump', 'north or south').question, 'Which field?')
  assert.deepEqual(hear(['w\t2\tWho is there?'], ['open the gate', 'what?', "It's Meera"]).map((turn) => `${turn.action}${turn.text}`), ['ask', 'ask', "callIt's Meera"])
})

test('C++ keeps the signs around an answer out of it', { skip }, () => {
  for (const end of ['.', '।', ' ।', '。', '！', ' .', '…', '.”', ';', '\u200B']) {
    const [, answer] = hear(['w\t2\tWho is there?'], ['open the gate', `“Meera${end}`])
    assert.deepEqual([answer!.action, answer!.text], ['call', 'Meera'], end)
    assert.equal(hear(['w\t2\tWho is there?'], ['open the gate', `no${end}`])[1]!.action, 'stop', end)
  }
  assert.equal(hear(['w\t2\tWho is there?'], ['open the gate', 'आशा।'])[1]!.text, 'आशा')
})

test('C++ lets a running tool ask', { skip }, () => {
  const answers = hear([FIELD, MINUTES], ['start the pump', 'south for 90', 'a\t1\tThe tank lasts 20 minutes. How long?', 'hmm', 'twenty'])
  assert.deepEqual(answers.map(({ action }) => action), ['ask', 'call', 'ask', 'ask', 'call'])
  assert.equal(answers[3]!.question, 'The tank lasts 20 minutes. How long?')
  assert.deepEqual(answers[4]!.values, [1, 20])
})

test('C++ holds a conversation like TypeScript', { skip }, () => {
  const skill = learn(NAMES.map((name) => ({ name, inputs: { what: 'karma' as const } })), PUMP)
  // The TypeScript names the first input by its role, so give it the same question.
  const wording = ({ about, tool }: { about: string; tool: string | null }) => (about === 'input' ? 'Who is there?' : about === 'tool' ? `Do you mean "${tool}"?` : undefined)
  const starts = ['start the pump', 'water the field', 'stop the pump', 'something about the plants', 'maybe the gate', 'how are you', "don't start the pump", 'please never water that thing', 'never mind', 'yes', 'no', 'stop', 'cancel that please', '']
  const answers = ['yes', 'yes please', 'no', 'no thanks', 'hmm', "I don't know", 'never mind', 'forget it', 'cancel that please', 'open the gate', 'no, open the gate', 'stop the pump', 'what is the time', "don't start the pump", 'हाँ', 'नहीं', '', '?']
  for (const start of starts) {
    for (const answer of answers) {
      for (const last of ['yes', 'no', 'open the gate']) {
        const sentences = [start, answer, last]
        const conversation = talk(skill, { wording })
        const wanted = sentences.map((text) => {
          const { action, tool, question } = conversation.say(text)
          return [action, action === 'none' ? -1 : NAMES.indexOf(tool ?? ''), question ?? '', conversation.waiting !== null]
        })
        assert.deepEqual(hear([], sentences).map(({ action, tool, question, isWaiting }) => [action, tool, question, isWaiting]), wanted, sentences.join(' / '))
      }
    }
  }
})

test('C++ hears a no in front of a verb that nobody taught it, like TypeScript', { skip }, () => {
  const examples: Examples = { tools: { feed: ['feed the cat', 'give the cat some food', 'the cat is hungry', 'dinner for the cat'], tea: ['brew a cup of chai', 'I want tea', 'kettle on', 'some tea'] }, other: ['how are you', 'nice weather', 'who won', 'is it raining'] }
  const starts = ['', "don't ", 'dont ', 'do not ', 'never ', "please don't ", 'please do not ', 'you must not ', "you shouldn't ", 'you should not ', "let's not ", 'no need to ', 'avoid ', 'no, never ', 'ok ', "don't forget to ", 'never forget to ', 'do not forget to ', 'no ', 'please ']
  const skill = learn(Object.keys(examples.tools).map((name) => ({ name })), examples)
  const sentences = starts.flatMap((start) => ['feed the cat', 'brew some tea', 'zorp', ''].map((text) => (start + text).trim())).filter(Boolean)
  const input = ['b\t2\t', ...Object.values(examples.tools).flatMap((texts, i) => texts.map((text) => `e\t${i}\t${text}`)), ...examples.other!.map((text) => `e\t-1\t${text}`), 'l\t0\t', ...sentences.map((text) => `d\t0\t${text}`)]
  const answers = execFileSync(program, { input: input.join('\n'), encoding: 'utf8' }).trim().split('\n').slice(1)
  for (const [i, text] of sentences.entries()) {
    const { action, reading } = decide(skill, text)
    assert.equal(reading.root, null, text)
    const [cppAction, , , isNegated] = answers[i]!.split(' ')
    assert.deepEqual([cppAction, isNegated === '1'], [action, reading.isNegated], text)
  }
})
