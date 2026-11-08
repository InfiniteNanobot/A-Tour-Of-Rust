# Testing

This chapter covers unit tests, documentation tests, integration tests, and
development-only dependencies.

Run the Cargo suite (unit, doctest, integration, and dev-dependency examples):

```sh
cargo test --manifest-path 21.testing/Cargo.toml
```

A standalone unit-test example can also be compiled directly:

```sh
rustc --edition=2021 --test 21.testing/unit_testing.rs -o /tmp/unit_testing
/tmp/unit_testing
```

The `test-support` crate is listed under `[dev-dependencies]` and used only by
test code; it is not required by normal library builds.
