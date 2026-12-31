# Dhatu companion

A phone app that goes with Dhatu. It answers questions about ancient books in English, Hindi and Tamil. Every answer is a verse with its source, and nothing leaves the phone.

It is a first version. It isn't in an app store, and it can't talk to a board yet.

| Folder | What it is |
| --- | --- |
| `core` | Reads questions and looks them up. Plain Rust, without a screen, so it can be tested on any computer. |
| `parts` | What a board can have, and what people say to it. |
| `src-tauri` | Connects `core` to the screens, with [Tauri](https://tauri.app). |
| `src` | The screens, in React. |

## The library

Each book is a `.dhatu` file: an SQLite database with the verses, their translations, a dictionary and a search index. The app only reads it. `core/src/library.rs` says which tables it needs, and refuses a file with another layout number.

Add and remove books with the "Library" button, which also shows who made the texts. Files that you put in `companion/library` before you build are in the app from the start.

## Subjects and calculations

`subjects.json` says which books belong to a subject, what people call it, and what the app has to tell with every answer. "Do you know astrology?" opens those books.

Each file in `calculations` holds what one book can work out, as a list of steps. A new book needs its own file, written by someone who has read its verses; the app doesn't turn verses into formulas by itself. Add the file to `Calculations::starter` in `core/src/calculate.rs`.

- A number that the book spells in words stays in those words: `["rada", "32"], ["arṇava", "4"]`. The last digits come first, as in Sanskrit.
- Other steps are whole numbers with `+ - * / %`, `sine`, `arc`, `abs` and `sqrt`. There is no code, and anything else is refused.
- Every step names its verse. If a step isn't from the book, `says` tells it, and `by` tells it next to the answer. The app calculates only when the book is on the phone.
- A tool can use `minute`, the time since midnight in Ujjain. With `"needs": ["time", "place"]` it can use `north` and `east` too, and the app asks for what is missing. Times are Indian time.
- `towns.tsv` has about 7,000 Indian towns with their places, so nobody's place of birth leaves the phone. They are from [GeoNames](https://www.geonames.org) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), by way of the npm package [cities.json](https://www.npmjs.com/package/cities.json); the app shows this under "Library". `make-towns.ts` makes the file. `places.json` has the names of large cities in other languages.
- `only` lists the subjects that offer a tool. Without it, every subject with that book does.

The first two chapters of the Suryasiddhanta are in the library. Compared with a modern calculation:

- Over 3,000 days its tithi was the same on 9 days of 10, and never more than one away.
- In 3,000 charts between 1930 and 2030, the rising sign and the Sun's sign were the same in 99 of 100, those of the five planets in 95 of 100, and Rahu's in 93. The turns of Mercury, Venus, Jupiter, Saturn and Rahu have the small corrections of later almanac-makers, because the book alone is up to 6 degrees off on average.
- The Moon is up to about 4 degrees off, so a dasha is only a rough guide.

## Parts for a board

Each file in `parts` describes one part and its tools: a camera, a speaker, a microphone, a strip of 16 LEDs, another board, and a light or relay. Dhatu learns their example sentences when the app starts. `parts/other.json` has sentences that no part should act on.

The app understands these commands, but the firmware that drives the parts isn't written yet. To add a part, copy a file, change it and add it to `core/src/parts.rs`:

- `driver` is what the firmware has to have. A new driver needs new firmware, a new tool for an old driver doesn't.
- `uses` is `camera`, `microphone`, `movement` or `null`. The app has to ask before the first three.
- `examples` are 4 to 40 sentences that people would say. Ten work well.
- `inputs` says which word of the sentence goes where, as in Dhatu's own tools.

A part can't hold code. `Part::read` refuses files with unknown fields, unknown drivers, hidden characters or very long texts.

## Try it on a computer

```sh
cd core
cargo test
cargo run --release --example ask -- bhagavadgita.dhatu "What does the Gita say about anger?" "next verse"
```

With the screens, from this folder:

```sh
npm install
npm run tauri dev
```

## Make the Android app

You need Android Studio with its SDK and NDK, and `JAVA_HOME`, `ANDROID_HOME` and `NDK_HOME`, as in [Tauri's guide](https://v2.tauri.app/start/prerequisites/#android).

```sh
rustup target add aarch64-linux-android
npm run tauri android init
npm run tauri icon ../assets/icon.svg
npm run tauri android build -- --debug --apk --target aarch64
```

If the build asks for an Android platform that you don't have, install it in Android Studio, or lower `compileSdk` and `targetSdk` in `src-tauri/gen/android/app/build.gradle.kts`. 36 works.
