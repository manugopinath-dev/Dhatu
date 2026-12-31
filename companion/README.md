# Dhatu companion

A phone app that goes with Dhatu. It answers questions about ancient books in English, Hindi and Tamil. Every answer is a verse with its source, and nothing leaves the phone.

It is a first version. It isn't in an app store, and it can't talk to a board yet.

| Folder | What it is |
| --- | --- |
| `core` | Reads questions and looks them up. Plain Rust, without a screen, so it can be tested on any computer. |
| `src-tauri` | Connects `core` to the screens, with [Tauri](https://tauri.app). |
| `src` | The screens, in React. |

## The library

Each book is a `.dhatu` file: an SQLite database with the verses, their translations, a dictionary and a search index. The app only reads it. `core/src/library.rs` says which tables it needs, and refuses a file with another layout number.

Add and remove books with the "Library" button, which also shows who made the texts. Files that you put in `companion/library` before you build are in the app from the start.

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
