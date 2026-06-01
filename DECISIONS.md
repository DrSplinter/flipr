# Architecture Decisions

## ADR-0001: Repository docs as shared AI/project memory

Status: accepted

Date: 2026-06-01

### Context

ChatGPT and coding agents may not share conversation memory reliably. Project knowledge should live in the repository.

### Decision

Keep durable project context in markdown files:

- `AGENTS.md` for agent instructions;
- `ARCHITECTURE.md` for design overview;
- `DECISIONS.md` for architectural decisions;
- `TODO.md` for active next steps.

### Consequences

Agents should read these files before making changes. Important design choices should be recorded here.

---

## ADR-0002: Separate denotation, typed expression, and backend execution

Status: proposed

Date: 2026-06-01

### Context

We want algorithms described once and interpreted multiple ways.

### Decision

The core should separate:

1. mathematical meaning;
2. typed expression / IR;
3. interpreters and compilers.

### Consequences

The core DSL stays backend-independent. Backend-specific optimizations happen after expression construction and normalization.
