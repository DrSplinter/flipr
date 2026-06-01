# AGENTS.md

Guidance for AI coding agents working on this repository.

## Project intent

`flipr` is a Rust project for experimenting with denotational design, functional programming, and image/array processing DSLs.

Core direction:

- model images/arrays mathematically;
- separate meaning from execution;
- describe algorithms once;
- interpret/compile them through multiple backends later, such as CPU, SIMD, multithreading, or GPU;
- keep domain concepts clean and algebraic.

## Working style

Prefer small, type-driven steps.

Before changing code:

1. Read `ARCHITECTURE.md`.
2. Check `DECISIONS.md`.
3. Add or update a decision when making architectural choices.
4. Keep `TODO.md` current.

## Rust guidelines

- Prefer explicit domain types over primitive-heavy APIs.
- Keep pure expression construction separate from interpretation/evaluation.
- Avoid leaking backend-specific details into the core DSL.
- Prefer traits for algebraic interfaces.
- Keep examples minimal and executable.
- Add tests for semantic behavior before optimization.

## Agent rules

When implementing:

- make the smallest coherent change;
- explain what changed;
- run formatting/tests when available;
- do not introduce large dependencies without recording why in `DECISIONS.md`;
- preserve existing public API unless explicitly changing it.

## Current architectural themes

Likely important concepts:

- expression normalization;
- simply typed lambda calculus;
- cartesian closed category structure;
- image transformations as composable functions;
- affine transforms;
- integration/summation over image domains;
- convolution/cross-correlation;
- backend-independent IR.
