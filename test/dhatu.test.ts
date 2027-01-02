import { readFileSync } from 'node:fs'
import jsQR from 'jsqr'
import QRCode from 'qrcode'
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { decide, learn, packSkill, read, toIast, unpackSkill, type Skill, type Tool } from '../src/index.ts'
import { epics } from '../src/epics.ts'

const TOOLS: Tool[] = [
  { name: 'send_email', root: 'preṣ', inputs: { to: 'sampradana', what: 'karma', when: 'time' } },
  { name: 'play_music', root: 'vāday', inputs: { what: 'karma' } },
  { name: 'lights_off', root: 'nirvāp', inputs: { what: 'karma' } },
]
const byRoots: Skill = { tools: TOOLS, weights: new Map(), sureFrom: 1 }

test('reads the verb and the roles of an English request', () => {
  const { root, roles, isNegated } = read('Email the report to Priya from my drafts')
  assert.equal(root, 'preṣ')
  assert.deepEqual(roles, { karma: 'the report', sampradana: 'Priya', apadana: 'my drafts' })
  assert.equal(isNegated, false)
})

test('signs at the end of a sentence never stay in a name, a place or a time', () => {
  const ends = ['', '.', '।', '॥', '。', '｡', '．', '۔', '…', '...', '!', '！', '?', '？', '؟', ';', '；', '؛', ':', '：', ',', '，', '、', '،', '?!', '।।', '."', '.”', '。」', '\u200B', '.\uFEFF']
  for (const end of ends.flatMap((sign) => [sign, ` ${sign}`, `${sign} `, ` ${sign}\n`, `\u00A0${sign}`])) {
    const named = JSON.stringify(end)
    assert.deepEqual(read(`Send the report to Asha${end}`).roles, { karma: 'the report', sampradana: 'Asha' }, named)
    assert.deepEqual(read(`Send Asha${end}`).roles, { karma: 'Asha' }, named)
    assert.deepEqual(read(`Turn on the lamp in the kitchen${end}`).roles, { karma: 'the lamp', adhikarana: 'the kitchen' }, named)
    assert.deepEqual(read(`Get the parcel from Ravi${end}`).roles, { karma: 'the parcel', apadana: 'Ravi' }, named)
    assert.equal(read(`Turn the light off${end}`).root, 'nirvāp', named)
    for (const time of ['ten', '5 pm', '5:30']) {
      const reading = read(`Call Asha at ${time}${end}`)
      assert.deepEqual([reading.roles, reading.time], [{ karma: 'Asha' }, time], `${time} ${named}`)
    }
    assert.deepEqual(read(`रामाय पुस्तकं देहि${end}`).roles, { sampradana: 'rāma', karma: 'pustaka' }, named)
  }
})

test('reads signs of other scripts inside a sentence too', () => {
  assert.deepEqual(read('“Send the report to Asha.”').roles, { karma: 'the report', sampradana: 'Asha' })
  assert.deepEqual(read('Send the report to "Asha"').roles, { karma: 'the report', sampradana: 'Asha' })
  assert.deepEqual(read('Send the report，to Asha，please。').roles, { karma: 'the report', sampradana: 'Asha' })
  assert.deepEqual(read('Send the report to Asha।Thanks').roles, { karma: 'the report', sampradana: 'Asha' })
  assert.equal(read('Call Asha at 5：30。').time, '5:30')
  assert.deepEqual([read('Call Asha at ten । and Ravi').time, read('Call Asha at ten; then Ravi').time], ['ten', 'ten'])
  // The same name, typed with the mark apart from its letter
  assert.equal(read('Send the report to Jose\u0301。').roles.sampradana, 'José')
  // These belong to the name
  for (const name of ['Dr. Rao', "O'Brien", 'asha@example.com', 'Node.js', 'team-a']) assert.equal(read(`Send the report to ${name}।`).roles.sampradana, name)
})

test('an English request with a Devanagari name still reads the English verb, with or without the grammar', () => {
  for (const grammar of [undefined, epics]) {
    assert.equal(read('Send the report to आशा', grammar).root, 'preṣ')
    assert.equal(read('Send the report to आशा।', grammar).roles.sampradana, 'आशा')
  }
})

test('finds the receiver before the thing', () => {
  assert.deepEqual(read('Can you please send Priya the report').roles, { sampradana: 'Priya', karma: 'the report' })
})

test('keeps "not", the time and both halves of a verb', () => {
  assert.equal(read("Don't send it").isNegated, true)
  assert.equal(read("Don't forget to send it").isNegated, false)
  for (const text of ['do not send the report', 'Please do not send it', 'you must not send it', 'You should not send it']) {
    const { root, isNegated } = read(text)
    assert.deepEqual([root, isNegated], ['preṣ', true], text)
  }
  for (const text of ['you must send it', 'do not forget to send it', 'you must not forget to send it']) assert.equal(read(text).isNegated, false, text)
  assert.equal(read('wake me up at five am tomorrow').time, 'five am tomorrow')
  const lights = read('turn the kitchen lights off')
  assert.equal(lights.root, 'nirvāp')
  assert.equal(lights.roles.karma, 'the kitchen lights')
})

test('knows a no from a polite request', () => {
  for (const text of ["You can't send it", 'cannot send it', 'can you not send it', "let's not send it", "make sure you don't send it", 'avoid sending it']) {
    assert.equal(read(text).isNegated, true, text)
  }
  for (const text of ["I can't sleep, send it", 'why not send it', "why don't you send it", "won't you send it", 'make sure to send it', 'never forget to send it']) {
    const { root, isNegated } = read(text)
    assert.deepEqual([root, isNegated], ['preṣ', false], text)
  }
})

test('names that every JavaScript object has are only words', () => {
  assert.deepEqual(read('constructor prototype').roles, { karma: 'constructor prototype' })
  const skill = learn([{ name: 'constructor' }, { name: 'play', inputs: { toString: 'karma' as const } }], { tools: { play: ['play it', 'play this'] }, other: ['hello there'] })
  const { tool, missing } = decide(skill, 'play')
  assert.deepEqual([tool, missing], ['play', ['toString']])
})

test('reads very long text quickly', () => {
  const start = performance.now()
  read('at '.repeat(20_000) + 'send')
  assert.ok(performance.now() - start < 1000)
})

test('a noun after "the" is not the verb', () => {
  assert.equal(read('send the order to Asha').roles.karma, 'the order')
})

test('reads Sanskrit by its endings, in any word order and in both scripts', () => {
  const expected = { karta: 'rāma', sampradana: 'mitra', karma: 'patra' }
  for (const text of ['रामः मित्राय पत्रं प्रेषयति', 'पत्रं रामः प्रेषयति मित्राय', 'preṣayati patraṃ mitrāya rāmaḥ']) {
    const { root, roles } = read(text)
    assert.equal(root, 'preṣ', text)
    assert.deepEqual(roles, expected, text)
  }
  assert.equal(read('मा पत्रं प्रेषय').isNegated, true)
})

test('writes Devanagari in Latin letters', () => {
  assert.equal(toIast('संस्कृतम्'), 'saṃskṛtam')
  assert.equal(toIast('कृपया'), 'kṛpayā')
})

test('works from roots alone, without examples', () => {
  const decision = decide(byRoots, 'Send the invoice to Asha tomorrow')
  assert.equal(decision.action, 'call')
  assert.equal(decision.tool, 'send_email')
  assert.deepEqual(decision.inputs, { to: 'Asha', what: 'the invoice', when: 'tomorrow' })
  assert.equal(decide(byRoots, 'गीतं वादय').tool, 'play_music')
  assert.equal(decide(byRoots, "don't send the invoice").action, 'stop')
  assert.equal(decide(byRoots, 'lovely day').action, 'none')
  assert.deepEqual(decide(byRoots, 'send it').missing, ['to', 'when'])
})

const examples = {
  tools: {
    send_email: ['email the report to anna', 'send a mail to my boss', 'write to john that i am late', 'send an email to the team', 'mail the invoice to sam'],
    play_music: ['play some jazz', 'play my favourite song', 'put on some music', 'i want to hear the beatles', 'play the next song'],
    lights_off: ['turn off the lights', 'switch the lamp off', 'lights out please', 'turn the kitchen light off', 'make it dark in here'],
  },
  other: ['what is the time', 'tell me a joke', 'how tall is mount everest', 'who won the match', 'good morning'],
}

test('learns from examples, and gives the same skill each time', async () => {
  const skill = learn(TOOLS, examples)
  assert.equal(decide(skill, 'i would like to hear some jazz').tool, 'play_music')
  assert.equal(await packSkill(skill), await packSkill(learn(TOOLS, examples)))
  for (const row of skill.weights.values()) for (const value of row) assert.ok(Number.isInteger(value))
})

test('a packed skill decides the same, and fits in a QR code when small', async () => {
  const skill = learn(TOOLS, examples, { maxFeatures: 60, maxWeight: 3 })
  const packed = await packSkill(skill)
  assert.match(packed, /^[0-9A-Z $%*+\-./:]+$/)
  assert.ok(packed.length < 4296)
  const copy = await unpackSkill(packed)
  assert.deepEqual(copy, skill)
})

test('refuses strings that are not a skill', async () => {
  await assert.rejects(unpackSkill('HELLO WORLD'))
  await assert.rejects(unpackSkill('not a skill'))
  const packed = await packSkill({ ...byRoots, tools: [{ name: 'x', inputs: { a: 'nonsense' as 'time' } }] })
  await assert.rejects(unpackSkill(packed), /not a Dhatu skill/)
})

test('refuses a small string that unpacks into something huge', async () => {
  const bomb = await packSkill({ ...byRoots, tools: [{ name: 'a'.repeat(3_000_000) }] })
  assert.ok(bomb.length < 10_000)
  await assert.rejects(unpackSkill(bomb), /too large/)
})

test('survives odd input', () => {
  const skill = learn(TOOLS, examples)
  for (const text of ['', '   ', '⏱', '!!!', 'a'.repeat(50_000), 'to to to', 'send', "don't", '\u0000', '🙏', 'constructor __proto__']) {
    assert.ok(['call', 'none', 'stop', 'ask'].includes(decide(skill, text).action), text.slice(0, 20))
    decide(byRoots, text)
  }
})

test('a trained skill travels in one QR code', async () => {
  const packed = readFileSync(new URL('../examples/assistant.skill.txt', import.meta.url), 'utf8')
  const { modules } = QRCode.create([{ data: packed, mode: 'alphanumeric' }], { errorCorrectionLevel: 'L' })
  const [scale, border] = [3, 4]
  const width = (modules.size + 2 * border) * scale
  const pixels = new Uint8ClampedArray(width * width * 4).fill(255)
  for (let y = 0; y < width; y++) {
    for (let x = 0; x < width; x++) {
      const [row, column] = [Math.floor(y / scale) - border, Math.floor(x / scale) - border]
      const isInside = Math.min(row, column) >= 0 && Math.max(row, column) < modules.size
      if (isInside && modules.get(row, column)) pixels.fill(0, (y * width + x) * 4, (y * width + x) * 4 + 3)
    }
  }
  const readCode = jsQR as unknown as typeof jsQR.default
  const skill = await unpackSkill(readCode(pixels, width, width)!.data)
  const { action, tool, inputs } = decide(skill, 'add milk to my shopping list')
  assert.deepEqual({ action, tool, inputs }, { action: 'call', tool: 'add_to_list', inputs: { what: 'milk', list: 'my shopping list' } })
  assert.equal(decide(skill, 'who is the prime minister').action, 'none')
})

test('reads new forms of a verb with the grammar of the epics', () => {
  const { root, roles } = read('रामो रावणं बाणेन जघान', epics)
  assert.equal(root, 'han')
  assert.deepEqual(roles, { karta: 'rāma', karma: 'rāvaṇa', karana: 'bāṇa' })
  assert.equal(read('राजा ब्राह्मणेभ्यो धनं ददौ', epics).root, 'dā')
  assert.equal(read('मित्राय सन्देशं प्रेषयिष्यामि', epics).root, 'preṣ')
})

test('splits joined words', () => {
  const { root, roles, isNegated } = read('नास्ति मम धनम्', epics)
  assert.deepEqual([root, roles, isNegated], ['as', { karta: 'dhana' }, true])
})

test('an English request with a Sanskrit name stays English', () => {
  assert.deepEqual(read('send Priyā the report', epics).roles, { sampradana: 'Priyā', karma: 'the report' })
})

test('a Sanskrit request in a new form reaches the tool', () => {
  const { action, tool, inputs } = decide(byRoots, 'मित्राय सन्देशं प्रेषयिष्यामि', epics)
  assert.deepEqual([action, tool, inputs], ['call', 'send_email', { to: 'mitra', what: 'sandeśa' }])
})

test('hears a no in front of a verb that it does not know', () => {
  for (const no of ["Don't", 'Please do not', 'Never', "You shouldn't", 'No need to']) assert.equal(read(`${no} feed the cat`).isNegated, true, no)
  for (const yes of ['Feed the cat', "Don't forget to feed the cat", 'No, feed the cat']) assert.equal(read(yes).isNegated, false, yes)
})
