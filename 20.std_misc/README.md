# Standard library miscellany

Each `.rs` file is a standalone Rust program with assertions and focused tests.
Run the full chapter suite with:

```sh
./20.std_misc/test.sh
```

Examples cover OS threads and map-reduce, channels, `Path`/`PathBuf`, file
open/create and buffered line reading, child processes (pipes and waiting),
filesystem operations, command-line argument parsing, and a small C FFI example.
Temporary files are created under the system temporary directory and cleaned up.
