<p align="center">
  <img src="https://raw.githubusercontent.com/manugopinath-dev/Dhatu/main/assets/logo.png" width="160" height="160" alt="The Dhatu logo: a saffron bow in the shape of a D, with an arrow">
</p>

# Dhatu

[![npm](https://img.shields.io/npm/v/dhatu)](https://www.npmjs.com/package/dhatu) [![CI](https://github.com/manugopinath-dev/Dhatu/actions/workflows/ci.yml/badge.svg)](https://github.com/manugopinath-dev/Dhatu/actions/workflows/ci.yml)

**A small intent engine for TypeScript, built on Sanskrit grammar.** The verb picks the tool. The other words fill its inputs. An LLM joins only when it's needed.

**[See it work](https://www.manugopinath.in/dhatu)**, on a farm, in a hospital and in ten more places, by voice or text.

*Dhātu* (धातु) is the Sanskrit word for a verb root. About 2,500 years ago, the grammarian Pāṇini described sentences as an action, with every other word playing a role in it: who does it, what it is done to, who receives it, with what, from where, and when. That is also what a tool call is.

```
"Send the invoice to Meera tomorrow"

  send          → preṣ (send)          → send_email
  the invoice   → karma (the thing)    → what
  to Meera      → sampradāna (receiver) → to
  tomorrow      → time                 → when
```

- **Quick:** about 0.05 ms per request on one CPU core. No network, no GPU.
- **Small:** the engine is 14 kB, with no dependencies. It runs in Node, in browsers and on edge workers.
- **Plain:** whole numbers only, and the same input always gives the same answer.
- **Honest:** it says when it isn't sure, so that a person or an LLM can decide.
- **Portable:** a trained skill with ten tools fits in one QR code.

## Start

```sh
npm install dhatu
```

It is [on npm](https://www.npmjs.com/package/dhatu), and [what changed](CHANGELOG.md) is listed for each version.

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
| `stop` | The person said not to do it, as in "don't play the news", "do not play it" or "you can't play it". |
| `ask` | Not sure. Ask the person, or pass the request to an LLM. `tool` is the best guess. [`talk`](#ask-and-wait) can ask for you. |

For steps that can't be undone, such as payments, ask the person to confirm even when Dhatu is sure.

## Ask and wait

*New in 0.5.1.* `decide` reads one sentence and forgets it. `talk` holds a conversation: when something is unclear, it asks a question, waits, and then goes on with the first request.

```
You    send the invoice
Dhatu  Send email: to whom?
You    to Meera tomorrow
Dhatu  call send_email { what: 'the invoice', to: 'Meera', when: 'tomorrow' }
```

### Why it is here

`decide` has always said `ask` when it wasn't sure, and listed the inputs that were `missing`. The rest was up to you: write the question, wait, remember the first request, and fit "to Meera" into it. That is easy to get wrong:

- "To Meera" has no verb. On its own, no tool fits it.
- The answer can hold more than you asked for, as in "to Meera tomorrow".
- People change their minds. They say "never mind", or ask for something else instead.
- A doubt can come up late, when your tool finds two people called Meera.

Every app needed the same steps, so now they are in one place. A short question is better than a wrong guess, and it often saves a call to an LLM.

It is something you switch on by calling `talk`. `decide` works exactly as before, so nothing changes for the code you already have. `talk` adds about 2 kB, compressed, and only when you import it.

### Use it

```ts
import { talk } from 'dhatu'

const conversation = talk(skill, { needs: { send_email: ['to', 'what'] } })

conversation.say('send the invoice')
// { action: 'ask', question: 'Send email: to whom?', tool: 'send_email', inputs: { what: 'the invoice' }, … }

conversation.say('to Meera')
// { action: 'call', question: null, tool: 'send_email', inputs: { what: 'the invoice', to: 'Meera' }, … }
```

`needs` lists the inputs that a tool can't work without. Dhatu asks only for those, one at a time. The others stay in `missing`, as with `decide`.

`say` gives the same answer as `decide`, with a `question` added. Show or speak the question when `action` is `ask`, and pass the reply to `say`. Dhatu waits as long as it takes. Use one conversation for each person.

| The person says | What Dhatu does |
| --- | --- |
| "Meera", "to Meera", "it's for Meera", "send it to Meera" | Fills the input and goes on. |
| "Tomorrow", when it asked "to whom?" | Keeps the time, and asks again. |
| "Hmm", "I don't know", "what do you mean?" | Asks again. |
| "No", "never mind", "cancel", "don't send it" | Drops the request, with `stop`. |
| "Play some jazz" | Asks "Shall I leave that, and play music now?", and waits for a yes or no. |

When it isn't sure about the tool itself, it asks `Do you mean "send email"?` first. When it has no guess at all, it asks the person to say it in another way, and nothing waits. That is a good moment for an LLM.

### Ask in the middle of the work

Your tool can have a doubt too. Give the call back with `ask`, and the answer brings the same call again with the new input:

```ts
const turn = conversation.say('send the invoice to Meera')

if (turn.action === 'call' && peopleCalled(turn.inputs.to).length > 1) {
  conversation.ask(turn, 'to', 'Meera Nair or Meera Das?')
}

conversation.say('Meera Das')
// call, send_email, { what: 'the invoice', to: 'Meera Das' }
```

Dhatu doesn't run your tools, so it can't pause one that is already working. Ask before the step that matters.

### Your own words, and restarts

```ts
const conversation = talk(skill, {
  needs: { send_email: ['to'] },
  wording: ({ about, tool, input }) => (input === 'to' ? 'Who should get it?' : undefined),
  waiting: saved, // from conversation.waiting
})
```

- `wording` writes the questions, also in another language. `about` is `request`, `tool`, `input` or `instead`. Return `undefined` to keep Dhatu's own words.
- `conversation.waiting` is the open question as plain data, or `null`. Save it as JSON between two web requests, and pass it back later.
- `conversation.forget()` drops what waits, for example after a few minutes of silence.

Try it with `node examples/talk.ts`.

### Good to know

- It holds one request at a time.
- It takes an answer as the person gives it. Check that "Meera" is someone you know.
- It understands answers in English, and yes, no and simple answers in Sanskrit. A yes or no in Hindi works too.
- For steps that can't be undone, still ask the person to confirm the final call.
- When it isn't sure what you said no to, it stops and doesn't ask. A question there could turn a yes into the opposite.
- [The C++ has it too](#ask-and-wait-in-c), for numbers, choices and names.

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

Sanskrit marks each role with the ending of the word, so the order of the words is free. Dhatu reads simple requests in Devanagari and in Latin letters, and they reach the same tools:

```ts
read('पत्रं मित्राय प्रेषय').roles // { karma: 'patra', sampradana: 'mitra' }
```

For real Sanskrit, add the grammar that Dhatu learned from the Ramayana and the Mahabharata:

```ts
import { read } from 'dhatu'
import { epics } from 'dhatu/epics'

read('रामो रावणं बाणेन जघान', epics)
// Rama killed Ravana with an arrow:
// root: 'han', roles: { karta: 'rāma', karma: 'rāvaṇa', karana: 'bāṇa' }

decide(skill, 'मित्राय सन्देशं प्रेषयिष्यामि', epics)
// call, send_email, { to: 'mitra', what: 'sandeśa' }
```

It splits joined words (*nāsti* is *na* and *asti*), finds the role of each word, and finds the root of a verb in forms that nobody listed. Like the rest of Dhatu, it uses only whole numbers. It takes 0.8 MB, so it is a separate import.

Every tenth chapter was kept away from the training, to test on:

| | Chapters it hadn't seen | Hitopadesha, a different book |
| --- | --- | --- |
| Role of the word | 91% | 90% |
| Root of the verb | 88% | 85% |
| Splits a new word correctly | 79% | 70% |

A short table of endings, which Dhatu used before, found the right role for 43% of the words in the same chapters.

It reads grammar. It doesn't know the stories, and it doesn't translate. In passive sentences, the doer stands in the third case, and Dhatu calls it `karana`. Many modern words are new to it.

## A skill in a QR code

```ts
import { learn, packSkill, unpackSkill } from 'dhatu'

const small = learn(tools, examples, { maxFeatures: 330, maxWeight: 5 })
const text = await packSkill(small) // up to 4,296 characters fit in one QR code
const skill = await unpackSkill(text)
```

Someone scans the code, and their device has the skill, even offline. A skill holds only words and numbers, never code. Treat a skill from a stranger like any other input: check that its tool names are ones that you offer.

## Devices, robots and the mouse

`examples/devices.skill.txt` knows 17 actions: water a field, switch lights, call for help, bring, place, start, stop, open, close, inspect, set a temperature, clean, click, scroll, type and change a slide. `bench/devices.ts` makes its training sentences from patterns, so copy it to teach your own devices.

It got 93% of 491 requests right. Another AI wrote them, but the patterns were improved on those same requests, so expect less on yours. Of 2,754 unrelated requests from MASSIVE, 3% would have moved something. Let a person confirm anything that could hurt someone, and keep the real emergency stop.

## On an ESP32, in C++

`cpp/dhatu.h` is Dhatu for small chips. It learns from your examples on the chip itself, and works without Wi-Fi.

You need an ESP32 board, a USB cable that carries data, and the [Arduino IDE](https://www.arduino.cc/en/software).

1. In the Arduino IDE, open **Boards Manager**, search for **esp32** and install the one by Espressif Systems.
2. [Download this repo](https://github.com/manugopinath-dev/Dhatu/archive/refs/heads/main.zip) and unzip it.
3. Copy `dhatu.h` and `dhatu_tables.h` from `cpp` into `cpp/esp32`, next to `esp32.ino`.
4. Open `esp32.ino`. Under **Tools > Board**, choose **ESP32 Dev Module**, or **ESP32S3 Dev Module** for an S3. Under **Tools > Port**, choose your board.
5. If your board has no LED on pin 2, connect one: pin 2, a 220 ohm resistor, the long leg of the LED, and its short leg to GND. For another pin, change `LED` at the top.
6. Press **Upload**. If it waits at "Connecting...", hold the BOOT button on the board until it goes on.
7. Open the **Serial Monitor**, choose **115200 baud** and **New Line**, and type a sentence:

```
Learned 28 examples in ... ms. Type a sentence.
> please switch the light off
Done: light off
> you can't switch the lamp off
Okay, not this: light off
> what is the time
That is not about the light.
```

Nothing in the Serial Monitor? On an S3 board with only its own USB port, set **Tools > USB CDC On Boot** to **Enabled** and upload again.

### Your own tools

Change the list of examples in `esp32.ino`. This is all that Dhatu needs:

```cpp
#include "dhatu.h"

dhatu::Brain brain;
brain.begin(memory, bytes, 2); // Your memory, and the number of tools
brain.example("play some jazz", 0);
brain.example("email my boss", 1);
brain.example("how tall is everest", -1); // No tool
brain.learn(); // false if the memory is too small

dhatu::Decision d = brain.decide("play my songs"); // d.action, d.tool, d.lead, d.isNegated
```

`d.action` is `CALL`, `NONE`, `STOP` or `ASK`, with the same meaning as above. Give each tool ten or more different sentences, and add some that no tool should take. With few examples, it asks more often.

### Ask and wait in C++

`cpp/dhatu_talk.h` lets a board ask back. `cpp/esp32_pump` is a complete example, a water pump with two fields:

```
> start the pump
Which field, north or south?
> north
For how many minutes?
> ninety
The tank has water for 20 minutes. How long shall I run?
> ten
Watering the north field for 10 minutes.
```

Say what each tool can't work without. Dhatu then finds it in the request or asks for it:

```cpp
#include "dhatu_talk.h"

const char *const NAMES[] = {"start the pump", "stop the pump"};
dhatu::Talk talk(brain, NAMES);
talk.needChoice(0, "Which field, north or south?", "north|south");
talk.needNumber(0, "For how many minutes?");

dhatu::Turn turn = talk.say("water the south field"); // ASK, "For how many minutes?"
turn = talk.say("ten");                               // CALL
talk.value(0); // 1, the second choice
talk.value(1); // 10
```

- `needText` takes the whole answer, for a name. Read it with `text(i)`.
- To ask in the middle of the work, call `talk.ask(i, "...")` with the number of the need.
- `forget()` drops what waits, for example after a minute of silence.
- It uses about 1 kB, and no heap. Numbers can be digits or English words.
- It has no roles, so it can't tell "from the north to the south" apart. It asks when it finds two choices.

To try it, follow the steps above with `cpp/esp32_pump`, and copy `dhatu_talk.h` too. `cpp/browser.cpp` runs the same sketch in a web page, without a board.

### Memory

Memory that it needs, for short sentences and as many without a tool as for each tool:

| | 8 examples each | 16 examples each |
| --- | --- | --- |
| 2 tools | 52 kB | 88 kB |
| 5 tools | 144 kB | 160 kB |
| 10 tools | 240 kB | 448 kB |
| 20 tools | 768 kB | 832 kB |

A plain ESP32 has about 100 kB free in one piece. For more, take a board with PSRAM, such as an ESP32-S3 N16R8, and switch PSRAM on under **Tools**. The example then uses it.

The C++ reads text only. For speech, add something that turns it into text. It leaves out Sanskrit, roles, time and packed skills. The examples compile for the ESP32 and were run on a simulated one. They haven't been tried on a real board yet, so [tell us how it goes](https://github.com/manugopinath-dev/Dhatu/issues).

Verbs, words and numbers come from `src` with every `npm run build`, and after every merge. The tests compare both versions, so a change to how Dhatu decides can't pass until the C++ does the same.

## In Rust, and on a phone

[`rust/`](rust) has Dhatu for Rust programs. It decides like the TypeScript, and a test compares the two. [`companion/`](companion) is the start of a phone app that uses it: it answers questions about ancient books in English, Hindi and Tamil, on the phone itself.

## How well does it work?

All results are on sentences that Dhatu had never seen. Run `npm run data` and `npm run bench` to repeat them.

**An assistant with ten tools.** 2,974 real requests, of which 70% need none of the tools.

| | Right | Time per request |
| --- | --- | --- |
| Dhatu | 93.1% | 0.05 ms |
| Dhatu, skill in one QR code | 88.6% | 0.03 ms |
| NLP.js, with tuned settings | 92.5% | 0.02 ms |

Dhatu was sure about 83% of the requests, and right in 97% of those. When it called a tool, it was right 94% of the time. It put the right words into the right input for 76% of the inputs.

**With an LLM.** On 200 of these requests, `gpt-oss-120b` without examples got 93% right and Dhatu 91%. With the LLM only for the requests where Dhatu wasn't sure, about one in five, the two together got 93%. So this pair is as good as the LLM alone, with about 80% fewer LLM calls. 200 requests is a small test, so read these as close to each other.

**Other tests**

| | Right | Sure about | Right when sure |
| --- | --- | --- | --- |
| 77 kinds of questions to a bank | 90.8% | 88% | 96% |
| 60 intents, English | 84.6% | 38% | 98% |
| 60 intents, Hindi | 82.4% | 21% | 98% |
| 60 intents, Malayalam | 81.9% | 24% | 99% |

NLP.js got 87.6% on the bank questions and 82.8% on the 60 English intents.

## Good to know

- **Examples matter.** With 50 examples per tool, Dhatu caught about half of the requests that need a tool, and with 200 about two thirds.
- **Give many examples of `other`.** They teach it to stay out of the rest. With thousands of them, about nine in ten of its tool calls were right, even with only 10 examples per tool. With few of both, it can be sure and wrong.
- **One action per sentence.** "Book a taxi and tell Asha" needs an LLM, or two sentences.
- **Roles are read in English and Sanskrit.** In other languages, Dhatu picks the tool, and the inputs are up to you.
- **It understands requests. It doesn't write text or reason.** That is what the LLM is for.

## Join in

A new verb is one line, and a very good first contribution. [CONTRIBUTING.md](CONTRIBUTING.md) shows how.

## Thanks

- Vālmīki and Vyāsa, for the *Rāmāyaṇa* and the *Mahābhārata*, and Oliver Hellwig, whose [Digital Corpus of Sanskrit](https://github.com/OliverHellwig/sanskrit) (CC BY 4.0) marks the grammar of every word in them. `dhatu/epics` is learned from it.
- Pāṇini, for the *Aṣṭādhyāyī*, and Frank Rosenblatt, for the perceptron (1958).
- [MASSIVE](https://github.com/alexa/massive) by Amazon and [BANKING77](https://github.com/PolyAI-LDN/task-specific-datasets) by PolyAI, both CC BY 4.0, for the test sentences. `examples/assistant.skill.txt` is trained on MASSIVE, and `examples/devices.skill.txt` partly.
- [NLP.js](https://github.com/axa-group/nlp.js), which showed how far small models go in Node.
- [@joyfunc](https://x.com/joyfunc/status/2139270392791662903), who found that the full stop changed a name, fixed in 0.5.4: "Changing only the full stop gave me three different values for “to”. […] Should all three give just “Asha”?"
- Jace Li ([@joyfunc](https://x.com/joyfunc)), who shared [144 test cases](https://jace.li/experiments/endings/grammar-check.csv) for names and negated requests in `test/jace-name-endings.test.ts`.

Made by [Manu Gopinath](https://www.manugopinath.in) with Claude. [MIT license](LICENSE).
