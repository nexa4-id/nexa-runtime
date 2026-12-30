# Type inference and generic functions in 0.15 alpha

Nexa supports optional annotations on named function parameters, results and local variables. Run the example from the repository root.

```sh
nexa check examples/generics.nx --strict
nexa run examples/generics.nx
```

The example prints 42 and then ready. The same source works with the portable VM and with the JIT command. Typed functions currently use VM guards and can fall back to interpreted execution.

## One definition, different calls

```nx
fn choose<T>(flag: bool, a: T, b: T) -> T {
    if (flag) { return a; }
    return b;
}

fn main() {
    let n = choose(true, 42, 7);
    let label: string = choose(false, "idle", "ready");
    print(n);
    print(label);
}
```

The first call infers int for T and the second infers string. A call such as `choose(true, 42, "ready")` is rejected because the last two arguments must agree. Declare independent parameters using `fn first<A, B>(a: A, b: B) -> A { return a; }`. Each type parameter must appear in at least one parameter annotation. Arguments determine the substitution at each call. Different generic parameters can have the same actual type.

## Checks and runtime values

- The annotation names are `int`, `float`, `bool`, `string`, `array`, `map`, `closure`, `task` and `null`. They describe the outer runtime value. A struct is a map and a unit enum variant is a string.
- Annotations require exact types. Mixed numeric arithmetic still follows Nexa conversion rules. Use `std.convert.float(x)` when a float annotation needs an integer converted explicitly.
- Annotated declarations, writes, function arguments and returns get runtime guards. A missing explicit return produces the existing integer zero and must satisfy the result annotation.
- The compiler checks known types across reachable branches, loop edges and calls. It infers the results of expressions and simple helper functions. It analyzes nested closures and worker bodies. Passing a value of unknown type into an annotated boundary defers verification until execution.
- `nexa check FILE --strict` also checks unannotated code for incompatible operands, invalid conditions, non-callable locals, invalid await operands and incompatible reassignments when types are known. The Rust equivalent is `nexa_runtime::compiler::compile_strict(source)`. Ordinary unannotated programs retain the dynamic behavior of 0.14.
- A type error known at compilation prevents execution, including inside a try expression. Use `try { checked(input()) }` to handle a runtime mismatch from external data.

## Inference limits

Inference widens conflicting paths to an unknown type. It uses bounded passes over forward references, so deep call chains and recursion may retain dynamic values. The checker does not infer element types, field schemas, closure signatures or the contents of tasks. Generic functions use one shared body and per-call type bindings. This release has no type bounds, generic structs or explicit type arguments at the call site. Unconstrained type parameters cannot be assumed to support arithmetic.

Package documentation includes generic parameters and result annotations. The generated reference keeps anonymous closure bodies private.
