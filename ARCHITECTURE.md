# Architecture

## Goal

Build a Rust library for image/array algorithms using denotational design.

The library should let us describe algorithms at a mathematical level and later interpret them using different execution strategies.

## Core idea

Separate three layers:

```text
Meaning / denotation
    ↓
Typed expression / IR
    ↓
Interpreter / compiler backend
```

The same algorithm should be usable for:

- direct evaluation;
- simplification / normalization;
- CPU execution;
- SIMD execution;
- multithreaded execution;
- GPU code generation.

## Mathematical model

An image can be modeled as a function:

```text
Image A = Domain -> A
```

For 2D images:

```text
Image A = R2 -> A
```

or, for sampled images:

```text
Image A = Z2 -> A
```

Transforms act by changing coordinates:

```text
transform : (Domain -> Domain) -> Image A -> Image A
transform f image = image . f
```

## Important operations

### Pixel mapping

Apply a value-level function to every pixel:

```text
map : (A -> B) -> Image A -> Image B
```

Examples:

- negative image;
- grayscale conversion;
- thresholding;
- color transforms.

### Domain transform

Apply coordinate transform:

```text
contramap : (D2 -> D1) -> Image D1 A -> Image D2 A
```

Examples:

- translation;
- rotation;
- scale;
- affine transform.

### Integration / summation

Reduce image over a domain:

```text
integral : Domain -> Image Scalar -> Scalar
sum      : DiscreteDomain -> Image Scalar -> Scalar
```

Used for:

- convolution;
- cross-correlation;
- feature matching;
- statistics.

### Convolution

For continuous images:

```text
(f * g)(x) = integral over u: f(u) * g(x - u)
```

For discrete images:

```text
(f * g)[x] = sum over u: f[u] * g[x - u]
```

### Cross-correlation

For feature matching:

```text
corr(f, g)(x) = sum over u: f[x + u] * g[u]
```

## Rust structure draft

Possible crate structure:

```text
crates/
  flipr-core/        # pure DSL, expressions, algebraic traits
  flipr-eval/        # simple interpreter
  flipr-image/       # image loading/saving adapters
  flipr-gpu/         # future GPU backend
examples/
  simple_eval.rs
  convolution.rs
```

## Design principles

- Core DSL should not depend on GPU, image codecs, or filesystem APIs.
- External images enter through adapters.
- Rendered images leave through adapters.
- Expressions should be normalizable.
- Backends should consume normalized IR where possible.
