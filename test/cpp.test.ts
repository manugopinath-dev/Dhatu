/** The C++ version must decide like the TypeScript. This compiles it with new tables and compares the two. */
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { copyFileSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { after, before, test } from 'node:test'
import { DEVICES, makeSentences } from '../bench/devices.ts'
import { makeTables } from '../cpp/make-tables.ts'
import { decide, learn, ROOTS, type Examples } from '../src/index.ts'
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
  for (const file of ['dhatu.h', 'compare.cpp']) copyFileSync(new URL(`../cpp/${file}`, import.meta.url), join(folder, file))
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
    'don’t stop 🙂 now', 'ŚRĪ ṚTA ĀNAYA', '१० मिनट', '½ cup', 'naïve\tco-operate', ' ', 'a', 'I', '...', "'", 'ÀÉÎÕÜ ŽŠČ ĳ', 'scheduling stopped making brought lights',
  ]
  const tools = { story: ['tell me a story', 'कहानी सुनाओ', ...odd.slice(0, 11)], light: ['turn the lights off', 'switch on the lamp', ...odd.slice(11)], call: ['call my brother', 'phone home', 'please ring ravi'] }
  compare(Object.keys(tools), { tools, other: ['what is this', 'nothing much'] }, [...odd, ...odd.map((text) => `${text} story`), 'tell stories', 'lights'])
})
