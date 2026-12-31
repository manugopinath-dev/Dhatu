/** Writes the verbs for the Rust version from the TypeScript, so that they never differ. `npm run build` runs it. */
import { writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { IRREGULAR, ROOTS } from '../src/roots.ts'

export const makeRustTables = () => `// Made by rust/make-tables.ts from src/roots.ts. Don't edit it here.
pub const VERBS: &[(&str, &str)] = &[
${ROOTS.flatMap(({ root, verbs }) => verbs.map((verb) => `    (${JSON.stringify(verb)}, ${JSON.stringify(root)}),`)).join('\n')}
];
pub const IRREGULAR: &[(&str, &str)] = &[
${[...IRREGULAR].map(([from, to]) => `    (${JSON.stringify(from)}, ${JSON.stringify(to)}),`).join('\n')}
];
`

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) writeFileSync(new URL('src/tables.rs', import.meta.url), makeRustTables())
