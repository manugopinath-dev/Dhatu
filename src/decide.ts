import { readEnglish } from './english.ts'
import type { Grammar } from './grammar.ts'
import { rank } from './learn.ts'
import type { Reading } from './reading.ts'
import { readSanskrit, SANSKRIT_ROOTS } from './sanskrit.ts'
import type { Skill, Tool } from './skill.ts'
import { clean, features } from './text.ts'

export type Decision = {
  /**
   * - `call`: use `tool` with `inputs`.
   * - `none`: no tool fits this request.
   * - `stop`: the person said not to do it.
   * - `ask`: not sure. Ask the person or an LLM. `tool` is the best guess, or null.
   */
  action: 'call' | 'none' | 'stop' | 'ask'
  tool: string | null
  inputs: Record<string, string>
  /** Inputs of the tool that the sentence doesn't give. */
  missing: string[]
  reading: Reading
}

/** Reads what a sentence asks for, in English or Sanskrit. With the grammar from `dhatu/epics`, it reads far more Sanskrit. */
export function read(text: string, grammar?: Grammar): Reading {
  const plain = clean(text)
  return sanskritOf(plain, grammar) ?? readEnglish(plain)
}

/** "Send Priyā the report" has a Sanskrit letter, but an English verb. */
// A Sanskrit reading counts only when it has a verb. "Send the report to आशा" has Devanagari but an English verb, so it is English.
const sanskritOf = (text: string, grammar?: Grammar) => {
  const english = readEnglish(text)
  if (!/\p{Script=Devanagari}/u.test(text) && english.root) return null
  const reading = readSanskrit(text, grammar)
  // With the grammar, any word can look like a verb, so "report" was read as one. Only a known Sanskrit root counts against an English verb.
  if (!reading?.root || (english.root && !SANSKRIT_ROOTS.has(reading.root))) return null
  return reading
}

/** Decides which tool a request needs, without a network or an LLM. */
export function decide(skill: Skill, text: string, grammar?: Grammar): Decision {
  const plain = clean(text)
  const sanskrit = sanskritOf(plain, grammar)
  const reading = sanskrit ?? readEnglish(plain)
  const byRoot = reading.root ? skill.tools.filter(({ root }) => root === reading.root) : []

  // The examples are in another language than a Sanskrit sentence, but its root is the same in every language.
  if (sanskrit || !skill.weights.size) {
    const tool = byRoot[0]
    if (!tool) return result('none', null, reading)
    return result(byRoot.length > 1 ? 'ask' : reading.isNegated ? 'stop' : 'call', tool, reading)
  }

  const { label, lead } = rank(skill.weights, features(plain), skill.tools.length + 1)
  const tool = skill.tools[label] ?? null
  // When the verb points to the same tool as the examples do, half the lead is enough.
  const isAgreed = byRoot.length === 1 && byRoot[0] === tool
  if (lead < (isAgreed ? skill.sureFrom >> 1 : skill.sureFrom)) return result('ask', tool, reading)
  if (!tool) return result('none', null, reading)
  return result(reading.isNegated ? 'stop' : 'call', tool, reading)
}

function result(action: Decision['action'], tool: Tool | null, reading: Reading): Decision {
  const inputs = tool ? inputsOf(tool, reading) : {}
  const missing = Object.keys(tool?.inputs ?? {}).filter((name) => !Object.hasOwn(inputs, name))
  return { action, tool: tool?.name ?? null, inputs, missing, reading }
}

/** The inputs of a tool that a sentence gives. */
export function inputsOf(tool: Tool, { roles, time }: Reading): Record<string, string> {
  const inputs: Record<string, string> = {}
  for (const [name, from] of Object.entries(tool.inputs ?? {})) {
    const value = [from].flat().map((source) => (source === 'time' ? time : roles[source])).find(Boolean)
    if (value) inputs[name] = value
  }
  return inputs
}
