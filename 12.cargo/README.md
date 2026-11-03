# Cargo

These small packages demonstrate Cargo dependency management, project layout,
testing, and build scripts. All dependencies are local, so the workspace can
be built without fetching packages from the network.

Run every package's tests from this directory with:

```sh
cargo test --workspace
```

Run an individual example with `cargo run -p conventions --bin second` or
`cargo run -p build_script_example`.
