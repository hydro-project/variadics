# variadics

Variadic generics on stable Rust using tuple lists, originally developed as part of the
[Hydro Project](https://hydro.run/).

| Crate | Description |
|---|---|
| [`variadics`](variadics/) ([crates.io](https://crates.io/crates/variadics), [docs.rs](https://docs.rs/variadics)) | Tuple-list variadics: the `var_expr!`, `var_type!`, and `var_args!` macros and the `Variadic` traits. |
| [`variadics_macro`](variadics_macro/) ([crates.io](https://crates.io/crates/variadics_macro)) | Procedural macros for `variadics`, such as `tuple!`. |

See [`variadics/README.md`](variadics/README.md) for an overview.

This repository was split out of [hydro-project/hydro](https://github.com/hydro-project/hydro) with its
history preserved; `#123`-style references in older commit messages have been rewritten to
`hydro-project/hydro#123`.

## Development

```sh
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo clippy -p variadics --lib --no-default-features -- -D warnings  # `no_std` (tests require `std`)
cargo clippy -p variadics --lib --no-default-features --features alloc -- -D warnings
cargo +nightly fmt --all
```
