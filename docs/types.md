# Type inference and generic functions in 0.17 alpha

Nexa supports optional annotations on named function parameters, results and local variables. Run the example from the repository root.

```sh
nexa check examples/generics.nx --strict
nexa run examples/generics.nx
```

The example prints 42 and then ready. The same source works with the portable VM and with the JIT command. The VM checks annotations at runtime. The JIT can specialize straight-line numeric functions whose checks are proven by the input and operand types. Other functions continue to run through the VM.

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

## Typed arrays, records and numeric constraints

```nx
struct Pair<T> { left: T, right: T }

fn square<T: number>(x: T) -> T {
    return x * x;
}

fn main() {
    let scores: array<int> = [7, 9];
    let pair: Pair<int> = Pair(scores[0], scores[1]);
    print(square(pair.left));
}
```

This prints 49. Run `nexa check examples/typed-data.nx --strict` for a longer example, then `nexa jit examples/typed-data.nx --stats`. It prints demo, 49, 42 and 5 on separate lines. Windows x64 compiled two numeric functions in this example.

- Use `array<T>` for homogeneous elements and `array<array<float>>` for nested values. Empty arrays are valid. A generic parameter that appears only inside an empty input has no runtime binding until another argument supplies a value. A guard that needs a still-unbound parameter reports an error.
- A bare `array` continues to accept heterogeneous JSON values. A typed array uses the existing JSON representation and checks elements at typed boundaries. Checking a large dynamic array costs time proportional to its contents.
- Define a typed struct before referring to its type. Constructor calls infer type arguments from positional fields. Type annotations require explicit arguments such as `Pair<int>`. Generic fields can contain arrays or earlier typed records. Type annotations support up to 32 nested levels.
- Structs keep the map representation. At compile time the checker distinguishes declared record names. At runtime a JSON object is accepted when all required fields are present and valid. Extra keys are allowed. No record tag is added to serialized values.
- A parameter declared as `T: number` accepts either int or float and supports arithmetic. Repeated occurrences of T must agree within one call. No implicit int-to-float conversion is performed at a typed boundary.
- A runtime variable like `T` binds to the outer value kind. Use explicit nested annotations when the shape of external data matters. The compiler tracks known literal field and array element types. Dynamic keys can still require runtime checks.

## Inference limits

Inference widens conflicting paths to an unknown type. It uses bounded passes over forward references, so deep call chains and recursion may retain dynamic values. The checker tracks directly annotated local closures. Dynamic closure signatures and the contents of tasks can remain unknown. Generic functions use one shared body and per-call type bindings. The number and scalar bounds are available. See the [0.17 guide](alpha-0.17.md). Function calls infer their type arguments. Unconstrained type parameters cannot be assumed to support arithmetic.

Package documentation includes generic parameters and result annotations. The generated reference keeps anonymous closure bodies private.
