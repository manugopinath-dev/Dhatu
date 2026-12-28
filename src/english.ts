import type { Reading, Role } from './reading.ts'
import { findRoot } from './roots.ts'

/** Politeness, which carries no meaning for a tool. Longer ones come first. */
const NOISE =
  /^(?:(?:don't forget to|do not forget to|hey|hi|hello|ok|okay|please|kindly|just|now|then|also|so|well|and|google|alexa|siri|olly|can you|could you|would you|will you|can i|could i|may i|i want you to|i would like you to|i'd like you to|i want to|i would like to|i'd like to|i need you to|i need to|you should(?! not\b)|you must(?! not\b)|help me|let's|let us|go ahead and|make sure to|make sure that you|make sure you)(?:\s+|,\s*|$))+/i

const MARKERS = new Map<string, Role>(Object.entries<Role>({
  to: 'sampradana', for: 'sampradana',
  from: 'apadana',
  with: 'karana', using: 'karana', via: 'karana', by: 'karana', through: 'karana',
  in: 'adhikarana', on: 'adhikarana', at: 'adhikarana', into: 'adhikarana', inside: 'adhikarana', under: 'adhikarana', onto: 'adhikarana', near: 'adhikarana',
  about: 'karma', regarding: 'karma',
}))

const NUMBER = String.raw`(?:\d{1,2}(?:[:.]\d{2})?|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|(?:twenty|thirty|forty|fifty)(?: (?:one|two|three|four|five|six|seven|eight|nine))?|sixty|half|an?)`
const DAY = '(?:monday|tuesday|wednesday|thursday|friday|saturday|sunday)s?(?! meeting)'
const MONTH = '(?:january|february|march|april|may|june|july|august|september|october|november|december|jan|feb|mar|apr|jun|jul|aug|sept?|oct|nov|dec)'
const ORDINAL = String.raw`(?:\d{1,2}(?:st|nd|rd|th)?|first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth|eleventh|twelfth|(?:twenty|thirty)[ -]?(?:first|second|third|fourth|fifth|sixth|seventh|eighth|ninth)|twentieth|thirtieth)`
const PART = '(?:morning|afternoon|evening|night|noon|midnight|sunrise|sunset)'
const UNIT = '(?:seconds?|minutes?|hours?|days?|weeks?|months?|years?)'
const PERIOD = `(?:day|week|weekend|weekday|month|year|hour|${DAY}|${PART})`
const TIME = [
  `${NUMBER}(?: ${NUMBER})? ?(?:a\\. ?m\\.?|p\\. ?m\\.?|am|pm|o'?clock)`,
  `(?:half past|quarter past|quarter to) ${NUMBER}`,
  `(?:in )?${NUMBER} (?:and a half )?${UNIT}(?: from now| later)?`,
  `(?:the )?(?:rest|end|beginning|start) of (?:the |this |next )?${PERIOD}`,
  `(?:every|each|this|(?:the )?next|coming|(?:the )?following|the whole|all) (?:${NUMBER} )?${PERIOD}s?`,
  `(?:the )?day after tomorrow`,
  `(?:tomorrow|today|tonight|${DAY})(?: ${PART})?`,
  `(?:the )?${ORDINAL} (?:of )?${MONTH}(?: (?:\\d{4}|two thousand(?: and)? \\w+))?`,
  `${MONTH} (?:the )?(?:${ORDINAL}|${NUMBER})`,
  `${NUMBER} ${MONTH}`,
  `(?:in )?the ${PART}`,
  '(?:(?:twelve |12 )?(?:noon|midnight)|right now|daily|weekly)',
  String.raw`\d{1,2}:\d{2}`,
].join('|')
// "at ten" and "on the seventh" are times only after these words, and only when nothing follows that they count.
const BARE = `(?:(?:at|by|until|for) ${NUMBER}(?: ${NUMBER})?|on the ${ORDINAL})(?=$|[.,!?]| (?:and|on|in|at|from|to|for|with|please|tomorrow|today|tonight|every|this|next)\\b)`
const WHEN = new RegExp(`\\b(?:(?:(?:at|on|by|for|from|in|until|before|after) )?(?:${TIME})(?:'s)?|${BARE})(?!\\w)`, 'gi')
const LEADING = /^(?:at|on|by|for|from|in) /i
const TRAILING = /\s+(?:please|thanks|thank you|now|google|alexa|siri|olly)\W*$/i

export const DETERMINERS = new Set(['a', 'an', 'the', 'my', 'your', 'our', 'his', 'her', 'their', 'this', 'that', 'some', 'another', 'two', 'three'])
const PRONOUNS = new Set(['me', 'us', 'him', 'them', 'you'])
/** A no at the start of a sentence whose verb we don't know. */
const OPENS_WITH_NO = /^(?:(?:please|no|ok|okay|hey|and|but|you|we|let's) )*(?:don't|dont|do not|not|never|must not|should not|shouldn't|avoid|no need to) (?!forget\b|mind\b)/

const NEGATIONS = /\b(?:don't|dont|do not|never|no need to|not to|stop|won't|shouldn't|must not|should not)\s+(?:\w+ing\b|(?:ever |yet )?)/i
/** These say no only right before the verb. "I can't sleep, play music" still wants music, and "why not play it" is a yes. */
const NEGATED_VERB = /(?<!\bwhy )\b(?:not|can't|cannot|avoid) x$/
/** "Never forget to send it" and "why don't you send it" ask for the opposite. */
const REMINDERS = /\b(?:don't|dont|do not|must not|should not|never) forget\b|\bwhy (?:don't|dont) (?:you|we)\b|\bwon't you\b/g

const tidy = (text: string) => text.replace(/^[\s,.;:!?]+|[\s,.;:!?]+$/g, '').replace(/\s+/g, ' ')

/** Reads one English request: the verb first, and then what each part of the sentence does for it. */
export function readEnglish(text: string): Reading {
  const times: string[] = []
  const rest = text
    .replaceAll('’', "'")
    .replace(WHEN, (match) => {
      times.push(tidy(match).replace(LEADING, ''))
      return ' ⏱ '
    })
    .replace(/\s+/g, ' ')
    .trim()
    .replace(NOISE, '')
    .replace(TRAILING, '')
  const tokens = rest.match(/⏱|[^\s,;!?]+/g) ?? []
  const lower = tokens.map((token) => token.toLowerCase().replace(/\.+$/, ''))

  let at = 0
  let found: ReturnType<typeof findRoot> = null
  for (; at < tokens.length; at++) {
    // "the order" is a thing and "order it" is an action.
    if (at > 0 && DETERMINERS.has(lower[at - 1]!)) continue
    // In "do not send it" and "make sure you send it", the first word is not the verb.
    if ((lower[at] === 'do' && lower[at + 1] === 'not') || (lower[at] === 'make' && lower[at + 1] === 'sure')) continue
    // "turn the light off": the second half of the verb can come later.
    const near = lower.slice(at + 2, at + 7).findIndex((word, i) => /^(?:on|off|up|down)$/.test(word) && endsPhrase(lower, at + 2 + i))
    const later = at + 2 + near
    const split = near >= 0 ? findRoot(lower[at]!, lower[later]) : null
    if (split?.length === 2) {
      tokens.splice(later, 1)
      lower.splice(later, 1)
      found = { root: split.root, length: 1 }
    } else {
      found = findRoot(lower[at]!, lower[at + 1])
    }
    if (found) break
  }
  const reading: Reading = { root: found?.root ?? null, verb: null, roles: {}, time: times.join(' ') || null, isNegated: false }
  // "Weather in Delhi" has no verb, but Delhi is still the place.
  if (!found) {
    // "Don't feed the cat" is a no, also when nobody told Dhatu what feeding is.
    reading.isNegated = OPENS_WITH_NO.test(lower.join(' '))
    return fillRoles(reading, tokens, lower, 0)
  }

  let end = at + found.length
  const before = lower.slice(0, at).join(' ')
  reading.verb = lower.slice(at, end).join(' ')
  const sentence = `${before.replace(REMINDERS, '')} x`
  reading.isNegated = NEGATIONS.test(sentence) || NEGATED_VERB.test(sentence)

  const subject = lower.slice(0, at).filter((word) => !/^(?:please|don't|dont|do|not|never|to|will|should|must|has|have|did|⏱)$/.test(word))
  if (subject.length && !reading.isNegated) set(reading, 'karta', tokens.slice(at - subject.length, at))

  // "Send Priya the report" and "send me the report": the receiver stands before the thing.
  const [first, second] = [tokens[end], lower[end + 1]]
  if (first && second && (PRONOUNS.has(lower[end]!) || /^\p{Lu}/u.test(first)) && (DETERMINERS.has(second) || PRONOUNS.has(lower[end]!)) && !MARKERS.has(second)) {
    set(reading, 'sampradana', [first])
    end++
  }

  return fillRoles(reading, tokens, lower, end)
}

/** Each small word such as "to" or "from" gives a role to the words after it. What comes first is the thing itself. */
function fillRoles(reading: Reading, tokens: string[], lower: string[], from: number): Reading {
  let role: Role = 'karma'
  let part: string[] = []
  for (let i = from; i < tokens.length; i++) {
    const marker = MARKERS.get(lower[i]!)
    if (!marker || i === tokens.length - 1) {
      if (tokens[i] !== '⏱') part.push(tokens[i]!)
      continue
    }
    set(reading, role, part)
    role = marker
    part = []
  }
  set(reading, role, part)
  return reading
}

const endsPhrase = (lower: string[], i: number) => i === lower.length - 1 || lower[i + 1] === '⏱' || MARKERS.has(lower[i + 1]!)

const SPEAKER = /^(?:me|us)$/i
/** Keeps the first phrase with a role, because a second one mostly describes the first. "Me" gives way to anything. */
function set(reading: Reading, role: Role, tokens: string[]) {
  const text = tidy(tokens.join(' '))
  if (text && (!reading.roles[role] || SPEAKER.test(reading.roles[role]))) reading.roles[role] = text
}
