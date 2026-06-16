# Core Values

## Safety

- Safety goes hand-in-hand with correctness; building atop safe Rust code, we
must extend those guarantees (and not weaken them)
- As in rust: no null values, fine-grained memory control, rich pattern-matching
and error handling provide tools to safely control the flow of activity in a program
- Algebraic effects allow polymorphism over computation and control flow;
allowing one to reason about the potential dependencies and impacts of a
given unit of code before adoption

## Multi-Modality

- The core organizing unit of a rstrong module is a top-level `rstrong` effect invocation;
It declares all out-of-module imports and binds them for use in the return value
of the rstrong (see let-expr-tail-item/_subject_ below)
- The Modality system provides a way to specify fine-grained rstrong programs that
include platform, blocking behavior (e.g. generating code coupled to tokio vs all-sync)
along with "ground-level" effect handlers that reify these behaviors
- Modalities represent executable configurations and are `rstrong` modules with teleological
content
- Configuration reimagined:
  - all dependency-related information lives in `rstrong` modules
  - all bound identifiers are local except for keywords
  - delcarations are anonymous at the site of their declaration (`Self` is a "special"
  type that exists witin the context of type-definitions and refers to its own type)
  - platform/runtime level information lives within Modalities, which also define
  a Module entry point for a program
- Modalities can transform the _means_ of dependency management within modules
they reference
  - e.g. a "test runner" Modality would intercept and replace certain imported
  dependencies (i.e. effects) at compile-time to allow easy, testable dependency
  injection within codebases

## Full Solubility

- The language must care for the user and allow them to express themselves clearly
- It must accept a diversity of inputs and be built with a simple, but expression-based
syntax, including RTL and full grammar substitution in different scripts
- Working within the fine-grained scheme of `rstrong` modules, the rstrong tooling
provides tools to easily manage splitting, moving and refactoring dependencies
- The language promotes simplicity and austerity with things like:
  - rich pattern matching, as expected in a strongly-typed language
  - a minimum of control-flow constructs, with the rest managed through effects
  - simple memoizing (eg providing some, but not all, inputs to a function and
  getting back a function that accepts those "remaining" inputs)
  - all function kinds do no environment capture except from an enclosing `rstrong`
  - teleologies & dyads provide a foundation for user-driven DSLs
