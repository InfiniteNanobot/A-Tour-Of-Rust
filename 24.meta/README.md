# Meta: documentation and Playground

Rust documentation is written with `///` and `//!` comments. `cargo doc`
builds the generated reference in `target/doc`, and `cargo test --doc` compiles
and runs the examples embedded in documentation comments.

The library example in `src/lib.rs` includes runnable doctests, demonstrates a
re-export with `#[doc(inline)]`, hides an implementation helper with
`#[doc(hidden)]`, and sets `html_playground_url` so eligible rustdoc examples
can be opened in the Rust Playground.

The [Rust Playground](https://play.rust-lang.org/) lets readers run and modify
Rust code in a browser. mdBook also supports editable code fences. For example:

````markdown
```rust,editable
fn main() {
    println!("Hello from the Playground!");
}
```
````

Use `ignore` in the fence when an mdBook example is illustrative but should not
be compiled by mdBook. Run this chapter's checks with:

```sh
./24.meta/test.sh
```
