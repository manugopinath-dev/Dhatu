# Welcome to Dhatu

Thank you for being here. You don't need to know Sanskrit or machine learning to help.

## Set up

You need Node 22.18 or newer. Node runs the TypeScript files directly, so there is no build step while you work.

```sh
npm install
npm test
npm run check
node examples/assistant.ts "wake me up at five am"
```

## Good first contributions

- **Add a verb.** In `src/roots.ts`, each line is a root, its meaning and its English verbs. Add your verb to the line with the same action. For a new action, add a line with its Sanskrit root. If you aren't sure of the root, open the pull request anyway and we'll find it together.
- **Report a sentence that Dhatu misreads.** Open an issue with the sentence, what you got and what you expected.
- **Add a Sanskrit form.** `src/sanskrit.ts` has the forms that people use to ask for something. The grammar in `dhatu/epics` is learned, so improve it in `train/epics.ts`, which explains its steps. Try your ideas with `npm run epics dev`, and keep `npm run epics test` for the very end.
- **Teach it the roles of your language.** `src/english.ts` shows how one language does it. Hindi, Malayalam, Tamil and others mark roles with endings or small words after the noun, which suits Dhatu well.

## Before you open a pull request

1. Add a test with a real sentence to `test/dhatu.test.ts`.
2. Run `npm test` and `npm run check`.
   If a C++ or Rust test fails, you changed how Dhatu decides. Make the same change in `cpp/dhatu.h` and `rust/src`, or ask for help in the pull request. New verbs reach both by themselves.
3. Add a line to `CHANGELOG.md` under "Unreleased", update `README.md` if people will notice the change, and mention both in the pull request.
4. If you changed how Dhatu learns or reads, run `npm run data` once and then `npm run bench`, and put the numbers from before and after in the pull request. Please don't tune Dhatu on the test sentences.

Three things keep Dhatu what it is: no dependencies, whole numbers only, and saying "not sure" instead of guessing.

Be kind and patient with each other. Questions are as welcome as code.
