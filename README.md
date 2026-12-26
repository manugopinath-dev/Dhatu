# Dhatu

**A small intent engine for TypeScript, built on Sanskrit grammar.** The verb picks the tool. The other words fill its inputs. An LLM joins only when it's needed.

*Dhātu* (धातु) is the Sanskrit word for a verb root. About 2,500 years ago, the grammarian Pāṇini described sentences as an action, with every other word playing a role in it: who does it, what it is done to, who receives it, with what, from where, and when. That is also what a tool call is.

```
"Send the invoice to Meera tomorrow"

  send          → preṣ (send)          → send_email
  the invoice   → karma (the thing)    → what
  to Meera      → sampradāna (receiver) → to
  tomorrow      → time                 → when
```

- **Quick:** about 0.05 ms per request on one CPU core. No network, no GPU.
- **Small:** 14 kB, with no dependencies. It runs in Node, in browsers and on edge workers.
- **Plain:** whole numbers only, and the same input always gives the same answer.
- **Honest:** it says when it isn't sure, so that a person or an LLM can decide.
- **Portable:** a trained skill with ten tools fits in one QR code.

## Start

```sh
npm install dhatu
```

Give your tools a few examples, and some requests that no tool should take:

```ts
import { decide, learn } from 'dhatu'

const skill = learn(
  [
    { name: 'send_email', root: 'preṣ', inputs: { to: 'sampradana', what: 'karma', when: 'time' } },
    { name: 'play_music', root: 'vāday', inputs: { what: 'karma' } },
  ],
  {
    tools: {
      send_email: ['email the report to asha', 'send a mail to my boss', 'write to the team'],
      play_music: ['play some jazz', 'put on my workout songs', 'play the new album'],
    },
    other: ['what is the time', 'how tall is everest', 'tell me a joke'],
  },
)

const { action, tool, inputs } = decide(skill, 'send the invoice to Meera tomorrow')
// call, send_email, { to: 'Meera', what: 'the invoice', when: 'tomorrow' }
```

`action` tells you what to do next:

| `action` | Meaning |
| --- | --- |
| `call` | Use `tool` with `inputs`. `missing` lists the inputs that the sentence doesn't give. |
| `none` | No tool fits this request. |
| `stop` | The person said not to do it, as in "don't play the news". |
| `ask` | Not sure. Ask the person, or pass the request to an LLM. `tool` is the best guess. |

For steps that can't be undone, such as payments, ask the person to confirm even when Dhatu is sure.

## The roles

| Role | In a sentence | Usual input |
| --- | --- | --- |
| `karta` | who does it | |
| `karma` | what it is done to | `what` |
| `karana` | with or by what | `with` |
| `sampradana` | to or for whom | `to` |
| `apadana` | from where | `from` |
| `adhikarana` | in or at which place | `where` |
| `time` | when (added by Dhatu) | `when` |

An input can have a list of roles, such as `['adhikarana', 'sampradana']`. The first one in the sentence is used. `ROOTS` lists the verb roots that Dhatu knows.

## Sanskrit

Sanskrit marks each role with the ending of the word, so the order of the words is free. Dhatu reads simple sentences in Devanagari and in Latin letters, and they reach the same tools:

```ts
read('पत्रं मित्राय प्रेषय').roles // { karma: 'patra', sampradana: 'mitra' }
```

## A skill in a QR code

```ts
import { learn, packSkill, unpackSkill } from 'dhatu'

const small = learn(tools, examples, { maxFeatures: 330, maxWeight: 5 })
const text = await packSkill(small) // up to 4,296 characters fit in one QR code
const skill = await unpackSkill(text)
```

Someone scans the code, and their device has the skill, even offline. A skill holds only words and numbers, never code. Treat a skill from a stranger like any other input: check that its tool names are ones that you offer.

## How well does it work?

All results are on sentences that Dhatu had never seen. Run `npm run data` and `npm run bench` to repeat them.

**An assistant with ten tools.** 2,974 real requests, of which 70% need none of the tools.

| | Right | Time per request |
| --- | --- | --- |
| Dhatu | 92.6% | 0.05 ms |
| Dhatu, skill in one QR code | 88.3% | 0.03 ms |
| NLP.js, with tuned settings | 92.5% | 0.02 ms |

Dhatu was sure about 85% of the requests, and right in 97% of those. When it called a tool, it was right 94% of the time. It put the right words into the right input for 76% of the inputs.

**With an LLM.** On 200 of these requests, `gpt-oss-120b` without examples got 93% right and Dhatu 91%. With the LLM only for the requests where Dhatu wasn't sure, about one in five, the two together got 93%. So this pair is as good as the LLM alone, with about 80% fewer LLM calls. 200 requests is a small test, so read these as close to each other.

**Other tests**

| | Right | Sure about | Right when sure |
| --- | --- | --- | --- |
| 77 kinds of questions to a bank | 90.7% | 88% | 96% |
| 60 intents, English | 84.5% | 43% | 98% |
| 60 intents, Hindi | 82.3% | 21% | 98% |
| 60 intents, Malayalam | 81.9% | 24% | 99% |

NLP.js got 87.6% on the bank questions and 82.8% on the 60 English intents.

## Good to know

- **Examples matter.** With 50 examples per tool, Dhatu caught about half of the requests that need a tool, and with 200 about two thirds.
- **Give many examples of `other`.** They teach it to stay out of the rest. With thousands of them, about nine in ten of its tool calls were right, even with only 10 examples per tool. With few of both, it can be sure and wrong.
- **One action per sentence.** "Book a taxi and tell Asha" needs an LLM, or two sentences.
- **Roles are read in English and simple Sanskrit.** In other languages, Dhatu picks the tool, and the inputs are up to you.
- **It understands requests. It doesn't write text or reason.** That is what the LLM is for.

## Join in

A new verb is one line, and a very good first contribution. [CONTRIBUTING.md](CONTRIBUTING.md) shows how.

## Thanks

- Pāṇini, for the *Aṣṭādhyāyī*, and Frank Rosenblatt, for the perceptron (1958).
- [MASSIVE](https://github.com/alexa/massive) by Amazon and [BANKING77](https://github.com/PolyAI-LDN/task-specific-datasets) by PolyAI, both CC BY 4.0, for the test sentences. `examples/assistant.skill.txt` is trained on MASSIVE.
- [NLP.js](https://github.com/axa-group/nlp.js), which showed how far small models go in Node.

Made by [Manu Gopinath](https://www.manugopinath.in) with Claude. [MIT license](LICENSE).
