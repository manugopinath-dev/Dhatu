# Dhatu in Rust

The Rust port of [Dhatu](../README.md), for apps and boards that run Rust. The TypeScript stays the source of truth: `test/rust.test.ts` gives both the same sentences and compares every answer.

```rust
let skill = dhatu::unpack_skill(packed)?; // the string from a QR code
let decision = dhatu::decide(&skill, "turn on the kitchen light");
// decision.action, decision.tool, decision.inputs
```

`learn` makes a skill from examples, as in TypeScript.

Not here yet: `talk`, `packSkill`, and the Sanskrit grammar from `dhatu/epics`. The verbs in `src/tables.rs` come from `src/roots.ts` with `npm run rust`.
