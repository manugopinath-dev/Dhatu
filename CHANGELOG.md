# Changelog

What changed in Dhatu, newest first. Versions follow [semantic versioning](https://semver.org).

## Unreleased

### Added

- 144 tests for names in many scripts, with different sentence endings, and for requests that say not to send. Contributed by Jace Li ([@joyfunc on X](https://x.com/joyfunc)).

## 0.5.5

### Fixed

- "Send the report to आशा" said "no tool is needed" when the grammar was loaded, because a Devanagari name sent the whole sentence down the Sanskrit path. An English verb with a Devanagari name is read as English again, with or without the grammar.

## Unreleased

### Fixed

- "Send the report to आशा" said "no tool is needed" when the grammar was loaded, because a Devanagari name sent the whole sentence down the Sanskrit path. An English verb with a Devanagari name is read as English again, with or without the grammar.

### Added

- Dhatu in Rust, in `rust/`. It decides, learns and reads packed skills like the TypeScript, and a test compares the two. `talk` and the grammar from `dhatu/epics` aren't in it yet. The npm package is the same as before.
- The start of a phone companion, in `companion/`: it answers questions in English, Hindi and Tamil with verses from a library on the phone, without a network or a model.
- The companion knows six parts of an ESP32 board (camera, speaker, microphone, a strip of 16 LEDs, another board, a switch) and understands commands for them. It does not send them to a board yet.
- "Do you know astrology?" turns the companion to the books of a subject, until you ask for all books. It knows astronomy, astrology, mathematics, Ayurveda, the Ramayana, the Gita, the Mahabharata and the Tirukkural.
- The companion does 25 calculations of the Suryasiddhanta, and shows every step with its numbers and its verse. A step that isn't from the book says so.
  - For astrology: birth chart with houses, rising sign, Sun sign (Indian and Western), Moon sign, first dasha and the panchang.
  - For astronomy: true places of five planets with their backward motion, Rahu and Ketu, length of the day in a city, of the year and of the month, and the size of the Earth.
- It reads a time and 79 Indian cities, as in "birth chart for 15 August 1947, 5:30 am in Chennai".
- "Sunsign", "moonsign" and "birthstar" work as one word too. "What is my sunsign" without a date asks for the date of birth.
- "Check for updates" in the companion gets new and changed books without a new app. Each list of books is signed, and the app refuses anything else.

### Fixed

- The companion answered almost only from the Tirukkural, because a translated book gets more points than one that isn't yet. Every book now has its turn, and a question can name any book in the library, such as "the Yoga Sutra" or "the Katha Upanishad".
- An update of the companion now brings its newer books. Before, only the first start did.

## 0.5.4

### Fixed

- "Send the report to Asha।" and "Asha。" kept the sign in the name, and so did "Asha ।", "Asha！", "Asha…" and a whole sentence in quotes. Every sentence now goes through one cleaning step first, which knows the full stops, commas and quotes of other scripts, spaces before them, and invisible letters from copied text. So names, places, times ("at ten।"), verbs ("turn the light off।") and the answers in `talk` are all read from clean text. TypeScript, Rust and C++ do the same.
  - Double quotes are no longer part of an input: `play "Hello"` gives Hello.
  - Found by [@joyfunc on X](https://x.com/joyfunc/status/2139270392791662903), thank you: "Changing only the full stop gave me three different values for “to”."

## 0.5.3

### Added

- Dhatu has a logo: a bow in the shape of a D, with its arrow on the way to the target. It is in `assets/`. The code is the same as in 0.5.2.

## 0.5.2

### Fixed

- "Don't feed the cat" was read as "feed the cat" when Dhatu didn't know the verb. A no at the start now counts with any verb.

## 0.5.1

### Added

- Ask and wait in C++: `cpp/dhatu_talk.h`, with an ESP32 example in `cpp/esp32_pump`. `cpp/browser.cpp` runs that example in a web page.

### Fixed

- `talk` asked "Do you mean "send email"?" after "don't send it" when it wasn't sure about the tool, so a "yes" could send it. Now it stops and doesn't ask.
- "Never mind" or "yes" with nothing waiting could be read as a request.
- "To Meera tomorrow" became the whole name when the tool takes no time.
- Saying the request again, as in "send the slides" after "to whom?", counted as the answer when the tool had no `root`.

## 0.5.0

Not on npm. Use 0.5.1.

### Added

- `talk`: when Dhatu has a doubt or an input is missing, it asks a question, waits for the answer and goes on with the first request. Your own tool can ask in the middle of its work too. `decide` works as before, so nothing changes until you call `talk`. The README explains [why and how](README.md#ask-and-wait).
- An example in `examples/talk.ts`.

## 0.4.0

The first version on npm: `npm install dhatu`.

### Added

- Dhatu in C++, in `cpp/`, for small chips such as an ESP32. `npm run build` and every merge update its verbs, words and numbers, and the tests compare its answers with the TypeScript. ([#1](https://github.com/manugopinath-dev/Dhatu/pull/1))
- An example for the ESP32 in `cpp/esp32`, and a guide in the README.

### Fixed

- "Do not send it", "you must not send it" and "you should not send it" were read as "send it". ([#1](https://github.com/manugopinath-dev/Dhatu/pull/1))
- So were "you can't send it", "can you not send it", "let's not send it" and "avoid sending it".
- "Never forget to send it", "why don't you send it" and "won't you send it" were read as a no.
- In "make sure to send it", the verb is now "send".
- The word "constructor" could turn into a role, and a tool with that name stopped `learn` with an error. An input named like something that every JavaScript object has, such as `toString`, was never listed in `missing`.
- The C++ missed "you can't switch the lamp off", where the two halves of the verb stand apart, and used more stack than an ESP32 has.
- `read` took seconds for a text of 20,000 words. It now takes milliseconds.

## 0.3.0

- A small intent engine for English, with tools, roles and time.
- Sanskrit in both scripts, with grammar learned from the Ramayana and the Mahabharata in `dhatu/epics`.
- 17 actions for devices, robots and the mouse.
- Skills that fit in one QR code.
