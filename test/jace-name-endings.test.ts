/**
 * 144 name and negation cases contributed by Jace Li (@joyfunc, https://x.com/joyfunc).
 * Source: https://jace.li/experiments/endings/grammar-check.csv
 */
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { decide, type Skill, type Tool } from '../src/index.ts'
import { epics } from '../src/epics.ts'

const TOOLS: Tool[] = [
  { name: 'send_email', root: 'preṣ', inputs: { to: 'sampradana', what: 'karma', when: 'time' } },
  { name: 'play_music', root: 'vāday', inputs: { what: 'karma' } },
  { name: 'lights_off', root: 'nirvāp', inputs: { what: 'karma' } },
]
const byRoots: Skill = { tools: TOOLS, weights: new Map(), sureFrom: 1 }

const cases = JSON.parse(readFileSync(new URL('./fixtures/jace-name-endings.json', import.meta.url), 'utf8')) as {
  prompt: string
  expected: string
  negative_prompt: string
}[]

test('has all 144 of Jace Li\'s name and negation cases', () => {
  assert.equal(cases.length, 144)
})

for (const [mode, grammar] of [['without', undefined], ['with', epics]] as const) {
  test(`keeps the names in Jace Li's cases and stops when told not to send, ${mode} the grammar`, () => {
    for (const { prompt, expected, negative_prompt } of cases) {
      const { action, tool, inputs } = decide(byRoots, prompt, grammar)
      assert.deepEqual([action, tool, inputs.to], ['call', 'send_email', expected], prompt)
      assert.equal(decide(byRoots, negative_prompt, grammar).action, 'stop', negative_prompt)
    }
  })
}
