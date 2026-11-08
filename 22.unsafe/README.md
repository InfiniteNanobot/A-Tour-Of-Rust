# Unsafe operations

Each `.rs` file is a standalone example with safety comments and a focused unit
test. Run the chapter checks with:

```sh
./22.unsafe/test.sh
```

Examples cover raw-pointer dereferencing, unsafe functions and their caller
contracts, mutable statics, unsafe traits, and inline assembly. Keep unsafe
blocks small and document the invariant that makes each operation sound. An
`unsafe` block transfers responsibility to the programmer; it does not make an
invalid operation safe.

The inline assembly sample uses x86-64 `asm!` when built for that architecture
and falls back to ordinary Rust elsewhere.
