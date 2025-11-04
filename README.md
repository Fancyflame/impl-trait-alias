# impl-trait-alias

A small utility that automatically generates trait implementations. Write the trait you need and this crate will produce the corresponding impl for you. See `examples/basic.rs` for a concrete usage example.

## Quick summary

- Purpose: auto-implement traits based on a trait definition and a small set of allowed patterns.
- Intended use: reduce boilerplate when many types must share the same trivial implementations.
- Important constraint: the generator works by token replacement, so only a restricted set of associated-type paths are supported (see "Path restrictions" below).

## Usage

See `examples/basic.rs` in this repository for a full example. Typical workflow:

1. Add the crate to your project (local path or publish).
2. Define the trait you want implemented.
3. Rely on this crate to generate the implementation following the allowed patterns.

Run the example or tests with:
- `cargo run --example basic`
- `cargo test`

## Path restrictions (critical)

Because the implementation uses token-level replacement, associated-type references must use one of the following forms:

- `Self::AssociateType`
- `<Self>::AssociateType`
- `<Self as ExactTraitName<...>>::AssociateType`

Examples (allowed):
```rust
type T1 = Self::Assoc;
type T2 = <Self>::Assoc;
type T3 = <Self as ExactTrait<'a, U>>::Assoc;
```

Examples (not allowed):
```rust
// NOT supported by this crate's replacement strategy:
type Bad = <Self as crate::ExactTrait<'a, U>>::Assoc;
type AlsoBad = <Self as some::module::ExactTrait>::Assoc;
```

Do not rely on more complex paths, macros, or extra qualifiers in the associated-type position; those forms cannot be recognized by the token-replacement implementation.

## Implementation notes

- The core replacement logic lives in `implement.rs`. It performs token-level substitutions rather than building a full semantic model of paths.
- This design keeps the generator simple but imposes the path restrictions above. If you need more flexible path handling, consider a different approach or extend the implementation.

## Contributing

- Check `examples/` and `implement.rs` for guidance when adding features.
- Keep changes compatible with the token-replacement model or document new limitations.