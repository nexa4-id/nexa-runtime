# Nexa language specification draft 0.24

See the [0.24 extensions](independence-0.24.md) for class dispatch, function namespaces and expression recovery.

This draft documents the portable language surface for compatibility tests. The source grammar, runtime diagnostics and host API remain subject to change during alpha. Internal instruction encoding and native caches are implementation details.

## Source and declarations

Source is UTF-8. Identifiers begin with an ASCII letter or underscore and continue with ASCII letters, digits or underscores. Names are case sensitive. A double slash starts a line comment. Decimal integer and floating literals use ASCII digits. A fractional part requires digits after the decimal point. Double-quoted strings support newline, tab, carriage return, quote and backslash escapes.

A program has one zero-argument main function. Function names and arities are validated across definitions. Named functions support recursion. Struct constructors use declaration order for positional fields. Declare a struct before using its name in a type annotation. Imports are resolved by the project loader before compilation.

## Core grammar

The following grammar describes the statement and receiver-call subset. Quoted text is literal, square brackets denote optional syntax and braces denote repetition.

```ebnf
function = "fn" name [generics] "(" [parameter {"," parameter}] ")" ["->" type] block ;
generics = "<" generic {"," generic} ">" ;
generic = name [":" ("number" | "scalar")] ;
parameter = name [":" type] ;
type = name ["<" type {"," type} ">"] ;
block = "{" {statement} "}" ;
statement = "let" parameter "=" expression ";"
          | name "=" expression ";"
          | "print" "(" expression ")" ";"
          | "return" expression ";" | "throw" expression ";"
          | "break" ";" | "continue" ";"
          | "while" "(" expression ")" block | conditional ;
conditional = "if" "(" expression ")" block ["else" (block | conditional)] ;
recovery = "try" "{" expression "}" "catch" "(" name ")" "{" expression "}" ;
postfix = primary { "[" expression "]" | "." name ["(" [arguments] ")"] } ;
arguments = expression {"," expression} ;
```

Local declarations use lexical scope. Duplicate declarations in one scope are rejected. Inner blocks can shadow outer locals. Assignment updates the nearest visible binding. A function falling through produces integer zero, subject to its return guard. Break and continue require a surrounding loop.

## Expressions and types

Postfix access binds before unary minus. Multiplication and division bind before addition and subtraction. Comparisons share the lowest precedence. Binary operators associate to the left. Arithmetic on signed 64-bit integers is checked. Integer division truncates toward zero. Mixed numeric operations use finite binary64 arithmetic. Conditions accept booleans and integers with zero false. String addition concatenates values.

A receiver call `x.f(y)` resolves to the named function f with x followed by y. A receiver expression is evaluated once. A field access without parentheses performs a key lookup. Arrays use zero-based indices. An out-of-range index or missing key produces an error. Strict mode rejects a statically known missing record field.

Annotations constrain arguments, locals and returns. Generic parameters are inferred anew per call. Number bounds accept integer and float types. Scalar bounds also admit strings and booleans. See [type rules](types.md) for runtime shape checks and [0.17](alpha-0.17.md) for closures, variants and pattern matching.

## Execution and compatibility

Each run has its own task table. Async blocks capture local values at submission. Waiting consumes a task handle exactly once even through aliases. Worker results become visible through waits. Scheduling order and thread identities are unspecified. A closure captures values at creation. Task handles cannot be transferred by capture.

The VM is the reference for portable results. JIT compilation may fall back to the VM. AOT accepts a subset and reports unsupported instructions at build time. The candidate check compares stdout across the VM, bundled VM, JIT application and native executable. Exact diagnostic wording, timings, and scheduling are outside this draft's compatibility promise.

Before a stable release the project still needs a complete grammar for every extension, a versioned host contract, migration and deprecation policies, independent review and the platform evidence in [release requirements](release-policy.md).
