import { decide, inputsOf, read, type Decision } from './decide.ts'
import type { Grammar } from './grammar.ts'
import type { Skill, Source, Tool } from './skill.ts'

/** What Dhatu wants to know. */
export type Question = {
  /**
   * - `request`: what should happen? Dhatu has no guess.
   * - `tool`: is this the right tool? Answered with yes or no.
   * - `input`: what goes into `input`?
   * - `instead`: was that a new request, or the answer? Answered with yes (new) or no.
   */
  about: 'request' | 'tool' | 'input' | 'instead'
  tool: string | null
  input: string | null
}

/** The first request, kept until its question is answered. It is plain data, so you can store it as JSON. */
export type Waiting = {
  tool: string
  inputs: Record<string, string>
  /** The input that the question is about, or null while the tool itself is in doubt. */
  input: string | null
  /** The question about the tool or the input. */
  question: string
  /** What the person said that sounds like a new request. They are asked about it before the question above goes on. */
  instead: string | null
}

/** A decision, and the question to put to the person if there is one. */
export type Turn = Decision & { question: string | null }

export type TalkOptions = {
  grammar?: Grammar
  /** The inputs that each tool can't work without. Dhatu asks for these, and leaves the others in `missing`. */
  needs?: Record<string, string[]>
  /** Your own words for a question. Return nothing to keep Dhatu's. */
  wording?: (question: Question) => string | undefined
  /** `waiting` of an earlier talk, to go on after a restart. */
  waiting?: Waiting | null
}

export type Talk = {
  /** Takes a new request, or the answer to the question that is waiting. */
  say(text: string): Turn
  /** Asks about one input of a call, when your tool finds a doubt in the middle of its work. The answer gives the call again. */
  ask(call: Pick<Decision, 'tool' | 'inputs'>, input: string, question?: string): Turn
  /** The request that waits for an answer, or null. */
  readonly waiting: Waiting | null
  /** Drops the request that waits. */
  forget(): void
}

const END = String.raw`(?:[\s,.!]+(?:please|thanks|thank you))?[\s.!]*$`
const YES = /^(?:yes|yeah|yep|yup|sure|ok|okay|correct|right|exactly|go ahead|do it|please do|that's right|हाँ|हां|आम्)(?![\p{L}\p{M}])[\s,.!]*/iu
const NO = /^(?:no|nope|nah|नहीं|न)(?:$|[,.!]+\s*|\s+(?=(?:to|for|from|with|in|on|at|about|i|it's|please|send|play)\b))/iu
const CANCEL = new RegExp(`^(?:(?:no|ok|okay|please)[\\s,.]+)?(?:cancel|stop|never ?mind|forget|leave|drop|don't|do not|not now|no thanks|no thank you)(?: (?:it|that|this|about it|do it|do that))?${END}`, 'i')
/** Small words before the answer itself, as in "actually, it's Meera". */
const LEAD = /^(?:(?:um|uh|well|actually|sorry|i mean|i meant|it's|it is|that's|that is|make it)[\s,]+)+/i
/** "What do you mean?" and "I don't know" don't answer a question such as "to whom?". */
const NO_ANSWER = /^(?:(?:hmm+|i don't know|i'm not sure|not sure|no idea|don't know)[\s.!?]*$|(?:what|who|whom|why|how|when|where|which)\b|(?:is|are|was|do|does|did|can|will) (?:it|that|this|there|you|i|we|the)\b)/i
/** These point back to something that was already said. */
const POINTS_BACK = /^(?:it|this|that|them|one)$/i
/** Times that aren't on the clock or the calendar, such as "after lunch". */
const LOOSE_TIME = /^(?:after|before|when|once|as soon as|until|during|around|at|on|in|by|later|soon|now|any ?time|every|whenever)\b/i

const ASKS: Record<Source, string> = {
  karta: 'who?',
  karma: 'what?',
  karana: 'with what?',
  sampradana: 'to whom?',
  apadana: 'from where?',
  adhikarana: 'where?',
  time: 'when?',
}

/** A conversation about one request at a time: when something is unclear, it asks, waits for the answer, and goes on. */
export function talk(skill: Skill, options: TalkOptions = {}): Talk {
  const { grammar, needs = {}, wording } = options
  const toolOf = (name: string) => skill.tools.find((tool) => tool.name === name)
  let waiting = options.waiting && toolOf(options.waiting.tool) ? options.waiting : null

  function say(text: string): Turn {
    const said = text.replaceAll('’', "'").trim()
    const tool = waiting && toolOf(waiting.tool)
    if (!waiting || !tool) return start(said)
    if (CANCEL.test(said)) return stop(tool, said)
    if (waiting.instead !== null) return choose(waiting, waiting.instead, tool, said)
    return waiting.input === null ? confirm(waiting, tool, said) : fill(waiting, waiting.input, tool, said)
  }

  /** A new request. */
  function start(text: string): Turn {
    waiting = null
    const decision = decide(skill, text, grammar)
    const tool = decision.tool === null ? null : toolOf(decision.tool)
    // "Never mind" or "yes" when nothing waits. "Stop" can still be a request, and so can the verb of a tool.
    const isSure = decision.action === 'call' && decision.reading.root !== null
    if (!isSure && isOnlyReply(text) && !/\bstop\b/i.test(text)) return { ...decision, action: 'none', tool: null, inputs: {}, missing: [], question: null }
    if (decision.action === 'call' && tool) return goOn(tool, decision.inputs, decision.reading)
    if (decision.action !== 'ask') return { ...decision, question: null }
    // "Do you mean ...?" after "don't send it" would turn a yes into the opposite. Not doing it is always safe.
    if (decision.reading.isNegated) return { ...decision, action: 'stop', question: null }
    // Without a guess, there is nothing to hold on to: the next sentence is a new request.
    if (!tool) return { ...decision, question: wording?.({ about: 'request', tool: null, input: null }) ?? 'Sorry, can you say that in another way?' }
    return wait(tool, decision.inputs, null, decision.reading)
  }

  /** Calls the tool, or asks for the first input that it can't work without. */
  function goOn(tool: Tool, inputs: Record<string, string>, reading: Decision['reading']): Turn {
    const missing = missingOf(tool, inputs)
    const needed = (Object.hasOwn(needs, tool.name) ? needs[tool.name]! : []).find((name) => missing.includes(name))
    if (needed !== undefined) return wait(tool, inputs, needed, reading)
    waiting = null
    return { action: 'call', tool: tool.name, inputs, missing, reading, question: null }
  }

  function wait(tool: Tool, inputs: Record<string, string>, input: string | null, reading: Decision['reading'], own?: string, instead: string | null = null): Turn {
    const about = input === null ? 'tool' : 'input'
    waiting = { tool: tool.name, inputs, input, question: own ?? wording?.({ about, tool: tool.name, input }) ?? word(tool, input), instead }
    const other = instead === null ? null : decide(skill, instead, grammar).tool
    const question = other === null ? waiting.question : (wording?.({ about: 'instead', tool: other, input }) ?? `Shall I leave that, and ${nameOf(other)} now?`)
    return { action: 'ask', tool: tool.name, inputs, missing: missingOf(tool, inputs), reading, question }
  }

  function stop(tool: Tool, text: string): Turn {
    const inputs = waiting?.inputs ?? {}
    waiting = null
    return { action: 'stop', tool: tool.name, inputs, missing: missingOf(tool, inputs), reading: read(text, grammar), question: null }
  }

  /** The answer to "Do you mean this tool?" */
  function confirm(held: Waiting, tool: Tool, text: string): Turn {
    const yes = text.match(YES)
    if (yes) {
      const rest = text.slice(yes[0].length)
      const reading = read(rest, grammar)
      return goOn(tool, rest ? merge(tool, held.inputs, null, rest, reading) : held.inputs, reading)
    }
    const no = text.match(NO)
    if (no) return text.length > no[0].length ? start(text.slice(no[0].length)) : stop(tool, text)
    const next = decide(skill, text, grammar)
    // Only a clear request takes the place of the first one.
    if (next.action === 'call' || (next.tool !== null && next.reading.root)) return start(text)
    return wait(tool, held.inputs, null, next.reading, held.question)
  }

  /** The answer to a question about one input. */
  function fill(held: Waiting, input: string, tool: Tool, text: string): Turn {
    const no = text.match(NO)
    if (no && text.length === no[0].length) return stop(tool, text)
    const answer = text.slice(no?.[0].length ?? 0).replace(LEAD, '')
    const next = decide(skill, answer, grammar)
    if (next.reading.isNegated && next.reading.root === tool.root) return stop(tool, answer)
    // "Play some jazz" can be what to remind about, or a change of mind. Only the person knows.
    if (next.action === 'call' && next.tool !== tool.name && next.reading.root) return wait(tool, held.inputs, input, next.reading, held.question, answer)
    if (NO_ANSWER.test(answer) || answer.match(YES)?.[0] === answer) return wait(tool, held.inputs, input, next.reading, held.question)
    return take(held, input, tool, answer, next.action === 'call' && next.tool === tool.name)
  }

  function take(held: Waiting, input: string, tool: Tool, answer: string, isSameRequest = false): Turn {
    const reading = read(answer, grammar)
    const inputs = merge(tool, held.inputs, input, answer, reading, isSameRequest)
    // It didn't answer the question, so the same question waits.
    if (!Object.hasOwn(inputs, input)) return wait(tool, inputs, input, reading, held.question)
    return goOn(tool, inputs, reading)
  }

  /** The answer to "Is that a new request?" */
  function choose(held: Waiting, instead: string, tool: Tool, text: string): Turn {
    if (YES.test(text)) return start(instead)
    // "Play some jazz" can be what to remind about, but never a receiver.
    if (NO.test(text)) return held.input !== null && takes(tool, held.input, 'karma') ? take(held, held.input, tool, instead) : wait(tool, held.inputs, held.input, read(text, grammar), held.question)
    return wait(tool, held.inputs, held.input, read(text, grammar), held.question, instead)
  }

  return {
    say,
    ask(call, input, question) {
      const tool = toolOf(call.tool ?? '')
      if (!tool || !Object.hasOwn(tool.inputs ?? {}, input)) throw new Error(`No tool ${call.tool} with an input ${input}`)
      const { [input]: _, ...inputs } = call.inputs
      return wait(tool, inputs, input, read(''), question)
    },
    get waiting() {
      return waiting
    },
    forget() {
      waiting = null
    },
  }
}

const isOnlyReply = (text: string) => CANCEL.test(text) || [YES, NO].some((reply) => reply.test(text) && /^(?:(?:please|thanks|thank you)[\s.!]*)?$/i.test(text.replace(reply, '')))
const missingOf = (tool: Tool, inputs: Record<string, string>) => Object.keys(tool.inputs ?? {}).filter((name) => !Object.hasOwn(inputs, name))
const nameOf = (tool: string) => tool.replaceAll('_', ' ')

const takes = (tool: Tool, input: string, source: Source) => [tool.inputs?.[input] ?? []].flat().includes(source)

function word(tool: Tool, input: string | null): string {
  const name = nameOf(tool.name)
  if (input === null) return `Do you mean "${name}"?`
  return `${name[0]!.toUpperCase()}${name.slice(1)}: ${ASKS[[tool.inputs![input]!].flat()[0]!]}`
}

/** Adds what an answer says to the inputs. `asked` is the input that the question was about. */
function merge(tool: Tool, inputs: Record<string, string>, asked: string | null, answer: string, reading: Decision['reading'], isSameRequest = false): Record<string, string> {
  const merged = { ...inputs }
  // "Send it to Meera" says the whole request again, so its inputs count as they are.
  if (reading.root && (reading.root === tool.root || isSameRequest)) {
    for (const [name, value] of Object.entries(inputsOf(tool, reading))) {
      if (!POINTS_BACK.test(value) || !Object.hasOwn(merged, name)) merged[name] = value
    }
    return merged
  }
  // Another verb belongs to the answer, as in "water the plants" after "Remind: what?"
  const whole = answer.replace(/[\s.!?]+$/, '')
  if (reading.root && asked) {
    const value = takes(tool, asked, 'time') ? reading.time : whole
    return value ? { ...merged, [asked]: value } : merged
  }

  const isTime = asked !== null && takes(tool, asked, 'time')
  const added: Record<string, string> = {}
  let isAllUsed = true
  const parts = Object.entries({ ...reading.roles, ...(reading.time && { time: reading.time }) }) as [Source, string][]
  for (const [source, value] of parts) {
    const free = Object.keys(tool.inputs ?? {}).filter((name) => (name === asked || !Object.hasOwn(inputs, name)) && !Object.hasOwn(added, name))
    // A word on its own, such as "Meera", answers the question. "To Meera" and "tomorrow" say their own role.
    const isAnswer = asked !== null && free.includes(asked) && (takes(tool, asked, source) || (source === 'karma' && !isTime))
    const name = isAnswer ? asked : free.find((name) => takes(tool, name, source))
    if (name) added[name] = value
    // "To Meera tomorrow" names Meera, also for a tool that takes no time.
    else if (source !== 'time' || !asked || takes(tool, asked, 'karma')) isAllUsed = false
  }
  if (!asked || (isAllUsed && Object.hasOwn(added, asked))) return { ...merged, ...added }
  // Words that fit nowhere belong to the answer, as in "a friend from school". A time only answers "when?".
  const isWholeAnswer = isTime ? LOOSE_TIME.test(whole) : parts.some(([source]) => source !== 'time')
  if (isWholeAnswer) return { ...merged, [asked]: whole }
  return { ...merged, ...added }
}
