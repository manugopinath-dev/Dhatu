import { readEnglish } from './english.ts'
import type { Grammar } from './grammar.ts'
import { rank } from './learn.ts'
import type { Reading } from './reading.ts'
import { readSanskrit } from './sanskrit.ts'
import type { Skill, Tool } from './skill.ts'
import { features } from './text.ts'

export { learn, type Examples, type LearnOptions } from './learn.ts'
export type { Grammar } from './grammar.ts'
export type { Reading, Role } from './reading.ts'
export { ROOTS, rootMeaning, type Root } from './roots.ts'
export { toIast } from './sanskrit.ts'
export { packSkill, unpackSkill, type Skill, type Source, type Tool } from './skill.ts'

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
export const read = (text: string, grammar?: Grammar): Reading => sanskritOf(text, grammar) ?? readEnglish(text)

/** "Send Priyā the report" has a Sanskrit letter, but an English verb. */
const sanskritOf = (text: string, grammar?: Grammar) => (/\p{Script=Devanagari}/u.test(text) || !readEnglish(text).root ? readSanskrit(text, grammar) : null)

/** Decides which tool a request needs, without a network or an LLM. */
export function decide(skill: Skill, text: string, grammar?: Grammar): Decision {
  const sanskrit = sanskritOf(text, grammar)
  const reading = sanskrit ?? readEnglish(text)
  const byRoot = reading.root ? skill.tools.filter(({ root }) => root === reading.root) : []

  // The examples are in another language than a Sanskrit sentence, but its root is the same in every language.
  if (sanskrit || !skill.weights.size) {
    const tool = byRoot[0]
    if (!tool) return result('none', null, reading)
    return result(byRoot.length > 1 ? 'ask' : reading.isNegated ? 'stop' : 'call', tool, reading)
  }

  const { label, lead } = rank(skill.weights, features(text), skill.tools.length + 1)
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
