# Standard library types

Each Rust example is standalone and contains a small unit test. Run the chapter
checks with:

```sh
./19.std_types/test.sh
```

The samples demonstrate heap allocation with `Box`, growable `Vec` and `String`,
`Option` and `Result` (including `?`), panic unwinding and `Drop`, `HashMap`
with custom keys, `HashSet` operations, single-threaded shared ownership with
`Rc`, and thread-safe shared ownership with `Arc`.
