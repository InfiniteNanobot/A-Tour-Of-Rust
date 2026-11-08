# Error handling

Each `.rs` file is a standalone Rust program with assertions and focused unit tests.
Run every example and its tests with:

```sh
./18.error_handling/test.sh
```

The examples cover `panic!`, unwind versus abort strategies, `Option` (`?`,
`map`, `and_then`, and defaults), `Result` (mapping, aliases, early returns,
and `?`), composing and defining error types, boxed and wrapped errors, and
iterating over `Result` values.

The `abort_unwind.rs` example uses the default unwind strategy so it can safely
run in the test suite. To inspect its abort-mode configuration without running
a panicking binary, compile it separately with:

```sh
rustc --edition=2021 -C panic=abort abort_unwind.rs -o /tmp/abort_unwind
```

With `panic=abort`, a panic terminates the process; `catch_unwind` cannot recover
because the stack is not unwound.
