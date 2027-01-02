import assert from 'node:assert/strict'
import { test } from 'node:test'
import { decide, learn, talk, type Tool, type Waiting } from '../src/index.ts'

const TOOLS: Tool[] = [
  { name: 'send_email', root: 'preṣ', inputs: { to: 'sampradana', what: 'karma', when: 'time' } },
  { name: 'remind', root: 'smṛ', inputs: { what: 'karma', when: 'time' } },
  { name: 'play_music', root: 'vāday', inputs: { what: 'karma' } },
]
const skill = learn(TOOLS, {
  tools: {
    send_email: ['email the report to asha', 'send a mail to my boss', 'write to the team', 'send the invoice to priya'],
    remind: ['remind me tomorrow', 'set a reminder', 'remind me about the meeting', 'remind me at five'],
    play_music: ['play some jazz', 'put on my workout songs', 'play the new album', 'play a song'],
  },
  other: ['what is the time', 'how tall is everest', 'tell me a joke', 'who won the match'],
})
const needs = { send_email: ['to', 'what'], remind: ['when'] }
const INVOICE = { what: 'the invoice' }

/** Says each sentence, and saves and restores what waits in between, as a server would. */
function hear(...sentences: string[]) {
  let waiting: Waiting | null = null
  let turn
  for (const sentence of sentences) {
    const conversation = talk(skill, { needs, waiting: JSON.parse(JSON.stringify(waiting)) })
    turn = conversation.say(sentence)
    waiting = conversation.waiting
    assert.equal(turn.action === 'ask', turn.question !== null)
  }
  const { action, tool, inputs, question } = turn!
  return { action, tool, inputs, question, isWaiting: waiting !== null }
}
/** A request that Dhatu isn't sure about. */
const DOUBT: Waiting = { tool: 'send_email', inputs: INVOICE, input: null, question: 'Do you mean "send email"?', instead: null }

test('asks for a needed input, waits, and goes on with the first request', () => {
  assert.deepEqual(hear('send the invoice'), { action: 'ask', tool: 'send_email', inputs: INVOICE, question: 'Send email: to whom?', isWaiting: true })
  for (const answer of ['Meera', 'to Meera', "It's for Meera.", 'actually, to Meera', 'send it to Meera']) {
    assert.deepEqual(hear('send the invoice', answer), { action: 'call', tool: 'send_email', inputs: { ...INVOICE, to: 'Meera' }, question: null, isWaiting: false }, answer)
  }
})

test('takes more than it asked for, and keeps it when the question is still open', () => {
  assert.deepEqual(hear('send the invoice', 'to Meera tomorrow').inputs, { ...INVOICE, to: 'Meera', when: 'tomorrow' })
  assert.equal(hear('send the invoice', 'tomorrow').action, 'ask')
  assert.deepEqual(hear('send the invoice', 'tomorrow', 'no, to Ravi').inputs, { ...INVOICE, to: 'Ravi', when: 'tomorrow' })
  assert.deepEqual(hear('send the invoice', 'a friend of mine from school').inputs, { ...INVOICE, to: 'a friend of mine from school' })
  assert.deepEqual(hear('remind me', 'after lunch').inputs.when, 'after lunch')
})

test('signs around an answer are not part of it', () => {
  for (const end of ['.', '।', ' ।', '。', '！', ';', ' .', '…', '.”']) {
    assert.deepEqual(hear('send the invoice', `Asha${end}`).inputs, { ...INVOICE, to: 'Asha' }, end)
    assert.deepEqual(hear('send the invoice', `a friend from school${end}`).inputs, { ...INVOICE, to: 'a friend from school' }, end)
    assert.equal(hear('send the invoice', `no${end}`).action, 'stop', end)
    assert.equal(hear('send the invoice', `never mind${end}`).action, 'stop', end)
    assert.equal(hear('send the invoice', `I don’t know${end}`).action, 'ask', end)
  }
})

test('asks again after something that is no answer', () => {
  for (const answer of ['', '?', 'yes', 'हाँ', 'hmm', "I don't know", 'what is the time', 'what do you mean?']) {
    assert.deepEqual(hear('send the invoice', answer), hear('send the invoice'), answer)
  }
  assert.equal(hear('remind me', 'the garden').question, 'Remind: when?')
})

test('drops the request when the person says no', () => {
  for (const answer of ['no', 'No thanks', 'cancel', 'cancel that please', 'never mind', 'forget it', 'stop', "don't send it", 'नहीं']) {
    const { action, isWaiting } = hear('send the invoice', answer)
    assert.deepEqual({ action, isWaiting }, { action: 'stop', isWaiting: false }, answer)
  }
  assert.equal(hear('send the invoice', 'Nora').inputs.to, 'Nora')
})

test('a no stays a no, also when it is not sure', () => {
  for (const text of ["don't send anything about that maybe", 'never email the garden song', "please don't write songs"]) {
    const decision = decide(skill, text)
    assert.equal(decision.reading.isNegated, true, text)
    const { action, isWaiting } = hear(text)
    assert.deepEqual({ action, isWaiting }, { action: decision.action === 'none' ? 'none' : 'stop', isWaiting: false }, text)
  }
  assert.ok(["don't send anything about that maybe", 'never email the garden song', "please don't write songs"].some((text) => decide(skill, text).action === 'ask'))
})

test('asks before it leaves one request for another', () => {
  const doubt = hear('send the invoice', 'play some jazz')
  assert.equal(doubt.question, 'Shall I leave that, and play music now?')
  assert.deepEqual(hear('send the invoice', 'play some jazz', 'yes').inputs, { what: 'some jazz' })
  assert.equal(hear('send the invoice', 'play some jazz', 'no').question, 'Send email: to whom?')
  assert.deepEqual(hear('send the invoice', 'play some jazz', 'no', 'Meera').inputs, { ...INVOICE, to: 'Meera' })
})

test('asks whether a guess is right', () => {
  const answer = (text: string) => {
    const { action, tool, inputs } = talk(skill, { needs, waiting: DOUBT }).say(text)
    return { action, tool, inputs }
  }
  assert.deepEqual(answer('yes, to Meera'), { action: 'call', tool: 'send_email', inputs: { ...INVOICE, to: 'Meera' } })
  assert.deepEqual(answer('yes please'), { action: 'ask', tool: 'send_email', inputs: INVOICE })
  assert.equal(answer('no').action, 'stop')
  assert.deepEqual(answer('no, play a song'), { action: 'call', tool: 'play_music', inputs: { what: 'a song' } })
  assert.deepEqual(answer('hmm'), { action: 'ask', tool: 'send_email', inputs: INVOICE })
})

test('a running tool can ask, and goes on with the answer', () => {
  const conversation = talk(skill, { needs })
  const call = conversation.say('send the invoice to Meera tomorrow')
  assert.equal(call.action, 'call')
  assert.equal(conversation.ask(call, 'to', 'Meera Nair or Meera Das?').question, 'Meera Nair or Meera Das?')
  assert.equal(conversation.say('hmm').question, 'Meera Nair or Meera Das?')
  assert.deepEqual(conversation.say('Meera Das').inputs, { ...INVOICE, to: 'Meera Das', when: 'tomorrow' })
  assert.throws(() => conversation.ask(call, 'from'), /no tool|input/i)
})

test('uses your own words, and forgets when you say so', () => {
  const conversation = talk(skill, { needs, wording: ({ about, input }) => (about === 'input' && input === 'to' ? 'Who is it for?' : undefined) })
  assert.equal(conversation.say('send the invoice').question, 'Who is it for?')
  conversation.forget()
  assert.equal(conversation.waiting, null)
  // A request that waits for a tool that is gone is dropped.
  assert.equal(talk(skill, { waiting: { ...DOUBT, tool: 'old_tool' } }).waiting, null)
})

test('asks nothing about inputs unless you say that they are needed', () => {
  const { reading, ...plain } = decide(skill, 'send the invoice')
  const { reading: same, question, ...turn } = talk(skill).say('send the invoice')
  assert.deepEqual(turn, plain)
  assert.equal(question, null)
})

test('works for tools without a root or a time', () => {
  const office = learn([{ name: 'send', inputs: { to: 'sampradana', what: 'karma' } }, { name: 'play', inputs: { what: 'karma' } }], {
    tools: { send: ['email the report to asha', 'send a mail to my boss', 'mail the slides', 'send the invoice to priya'], play: ['play some jazz', 'put on my workout songs', 'play the new album', 'play a song'] },
    other: ['what is the time', 'how tall is everest', 'tell me a joke', 'who won the match'],
  })
  const say = (...sentences: string[]) => {
    const conversation = talk(office, { needs: { send: ['to'] } })
    return sentences.map((text) => conversation.say(text)).at(-1)!
  }
  assert.deepEqual(say('send the invoice', 'to Meera tomorrow').inputs, { what: 'the invoice', to: 'Meera' })
  // Saying the request again isn't an answer, but the new words count.
  assert.deepEqual([say('send the invoice', 'send the slides').action, say('send the invoice', 'send the slides').inputs], ['ask', { what: 'the slides' }])
  assert.deepEqual(say('send the invoice', 'send the slides to Meera').inputs, { what: 'the slides', to: 'Meera' })
})

test('a reply with nothing waiting does nothing', () => {
  for (const text of ['never mind', 'yes', 'no', 'No thanks.', 'cancel']) {
    const { action, tool, isWaiting } = hear(text)
    assert.deepEqual([action, tool, isWaiting], ['none', null, false], text)
  }
})
