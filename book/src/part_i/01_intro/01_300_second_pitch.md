# The "300 second pitch" for rstrong

### The value proposition and Lots Of Big Stuff Up Front

rstrong (oftened stylized as _rstrong_, pronounced like "lettick") is a programming
language with a mixture of declarative, functional and imperative characteristics
erected on the bedrock of algebraic effects.

The _really quick_ overview of _most_ of the language:

- Whitespace agnostic, statements are `;` terminated, the last statements
invoked a function or other expression block can omit semicolon to indicate
return value
- Generally expression-based (ie control flow structures can return values)
- In order to understand rstrong the language, you must understand Algebraic
effects; this is a big topic which we will elide; instead let's dive into the
forms they take in the language itself:
  - **Contract Effects** spell out a self-contained set of one-or-more
    operations (ie function signatures) associated with a computational effect;
    - a single, anonymous operation will be a _scalar effect contract_
    - multiple, nominalized operations produce a _summed effect contract_;
    their SSFE-ified counterpart of the `fnsum`, outlined below
  - **Identity Effects/Data**: All types/values are reifications of effects
    and the type-shape system (determining data layout in memory) is subordinate
    to the effect system - A handler that takes a single parameter and immediately
    returns it is effectively an _identity effect handler_ for the specific
    type-shape it is returning; which is to also say that it is synonymous with
    a type constructor
    - scalar, product and sum data type-shapes, as expected
    - this includes s-exprs-like _teleologies_, covered below
  - **Functions** or, a compile-time, hard-wired effect-contract+inline-handler
    - May also be understood as _Single-Shot Functional Effects_ (SSFE),
    with several variations:
    - **_Vanilla_ SSFE**, ie functions (anonymous effects with a single operation
    that, when invoked, is immediately handled); consists of Tyabs, Arguments,
    Return-value and Effects; these all make up the _signature_ of a complete
    effect+handler)
    - **Dyadic SSFE**: generalized, infix-style function invocation as a distinct
    user-declarable function type; All dyads are declared as being commutative
    or non-commutative (that is: can their params be parsed in any order _at
    the point of language use_, ala addition vs subtract and parameter ordering)
      - think of this as _functions with a left + right semantics_ where plus
      ('+') is the function invocation/identifier
    - **Function-Sums** `fnsum`: Anonymous container union of functions with different
    signatures, captured as a summed value; These are analogous to Contract
    Effects, but where each operation already has a fixed handler body ala SSFE
  - **The `let` keyword** effect: the act of setting aside memory to hold a value (mutable or otherwise)
    is itself a special hybrid effect that is handled by the compiler during language
    parsing
    - The result is a variable/`let` assignment of data, taken from the input expr,
    in a bound, nominalized slot (variable, `let` binding, etc)
    - specifying storage specifics that have compile-and-runtime effects on the
    program's characteristics are handled as part of the `let` declaration
  - **The `rstrong` effect** - A more sophisticated form of the `let` effect kind, `rstrong` binds
  multiple items, whose bindings are mutually (recursively) visible to each other
  (cycles can be detected and prevented at compile time) as well as a _tail item_ that
  contains some tail declaration (whether a function, eff contract, static data/teles,
  etc) that also has access to the rstrong's bindings; this tail item can also be called
  the _subject_ of a `rstrong`'s effect; Like `let` effects, they are handled and resolved
  by the compiler during compile-time
    - Unlike `let` blocks, a rstrong itself can be captured as a bound/let-variable,
    with the subject's typeshape being the effective "return" type of that rstrong
    - But also the `rstrong` can be _invoked_ (like a function) by having all of itself bound inputs provided
      - So rstrong bindings are like a function signature, but they're also specifying where they should come from when loaded by the compiler)
      - In this way a `rstrong` can be trivially "mocked" for testing or exploratory purposes
- Handlers are subordinate to and exist in the context of a governing Effect; "Single
Shot" Effects (ie functions) are governed by their function/type signature (which is
an effect contract that is immediately handled, as a new stack frame above the call-site, when invoked)
  - All handlers & functions have an effect signature (they are said to "have effects",
  including (maybe) returning values)
- Fundamentals:
  - All effects within a Closed Program must be handled (this is a 'closed' program)
  - Effects encapsulate arbitrary computational activity through any means
    - Handling an effect may be blocking, asynchronous (ie including
    execution into some higher main loop and resuming later) or something
    else
    - Those details are always abstracted away at the point of effect-
    operation-invocation and always reified at the point of effect handling
    - Effects + handlers subsume what appear in other languages as
    "function coloring", i.e. polymorphic control flow or computation
    - At other times they've been described as "typed exceptions on steroids"
      - a crucial difference is that exceptions aren't designed to "recover" and
      be reentrant to the point of effect-invocation.
  - Syntax Features:
    - Teleologies: Declarative, s-expr-like type-shpaes known as `teleologies`
    or `tele`; used for everything from:
      - Variable binding/destructuring
      - Pattern-matching within `iflet` or `fnsum` structures
      - Function/effect/handler-signatures
      - Constructing declarative queries
      - Type/data-shape descriptions
      - Statically checked at compile time
      - Teleologies can also be used to represent declarative metadata (ie create
      arbitrarily structured data literals, captured by value)
    - Bi-Form Calling Syntax (BFCS), where ALL Single Shot Function Effects
    can be invoked in one of two ways
      - e.g. `let fooFunc = fn :[args: (f $Integer), ret: $Boolean, eff:
      (Total), meta:[_] ] { f > 0 };`
        1. `1.fooFunc()`
        2. `fooFunc(1)`
    - Type abstraction (types that are not fully known until a Closed Program
    is assembled) aka `tyabs` at function, type, effect, handler, etc boundaries
      - application of concrete types occur at points of use/invocation
      - tyabs is also connected to abstracting typeshapes that are part of an effect
    - The `rstrong` forms the unit of "soluble-code"/module organization, providing activity
    front-matter for declarations and imports, and a final "tail-item" (or _subject_) that is the
    exportable content of that module; rstrong programs are graphs of `rstrong` Modules,
    with low-level plumbing (e.g. handlers for effects) specified in the Modality
    - The standard set of built-in scalars:
      - Booleans
      - Numerics (int, float, signed-ness; numerics default to pointer-size
      for the platform)
      - Strings, with arbitrary-custom delimiters for useful multiline +
      built-in interpolation with well-defined semantics
      - Single utf8 character values
      - Tags: pure nominally self-descriptive values (ie their name/symbol
      convention are their value, similar to strings/chars) taking the form
      of `@tagName`; used throughout the language
    - Control flow structures:
      - `iflet`/`eil`/`elselet`/`else`, with chaining, subsumes all pattern matching/conditionals
      - `loop` + `break` (also supports breaking with a value to return)
    - Memoization: The ability to "capture" invocation events against some
    given _effect signature_ for a Single Shot Effect/function, setting
    aside some values as _filled slots_ while leaving others _open_; the
    result is a new effect+handler that must be provided with the
    _remaining_ parameters in order to be invoked; any value defined with `fn`,
    `fnsum` or `rstrong` keywords can be memoized into new values

### The letrec compiler

rstrong output is vanilla rust code for arbitrary targets supported by rustc/cargo.

### Memory in letrec

Like rust, rstrong programs do not rely upon garbage collection and _mostly_
use `Rc<T>` and `Box<T>`-like containers for managing memory.

### letrec has a _very_ fine-grained concept of modules, whole-program compilation and connectivity

- Programs of any kind rely upon an abstraction of _modality(ies)_ and _modality
templates_
  - Teleology config-based templates that feature an api to do codegen+
  cargo commands to generate a bin using cargo
    - End-user/developer/publisher does personalization for actual
    deliverable (with assets)
  - The Modality API is a platform to take codegen'd rust (from
  hand-lexer + `quote` crate) and feed it into cargo/rustc to produce the bin
  - Modalities specify a compile pipeline and build steps; a complete/closed
  Modality is dialed-in for a single platform
  - Modalities provide the _ground-level_ or _axiomatic_ Effect Handlers for fundamental
  actions that must be delegated to the enclosing environment (e.g. OS, Browser)
- The rstrong compiler consumes a graph of rstrong Modules, starting from
  - A _main effect_ entry point, which take an arbitrary tree-like set of `rstrong`
  modules to depend upon
  - Each `rstrong` module exports exactly one public member
  - Depends upon `dtolnay/quote` cargo crate for rust codegen
  - a hand-written lexer/parser + type-checking and effect-validation
  - last-mile build config is the responsibility of Modalities
- Includes a convention/protocol for organizing modules named `okonomi.space`
(a library and a dns hostname pointing at a suite of web applications+services)
  - deeply namespaced, centrally managed URL space for code-organization
  - URI format is enclosed in scope by TCP+DNS and then a URL path
  `hostname/<arbitrary, deeply-organized url namespace>`
  - all modules are accessible as public and export a single value (per
  `rstrong`)

**If all of this sounds exciting, then read on!**
