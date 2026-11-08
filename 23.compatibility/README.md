# Compatibility

Rust raw identifiers allow code to refer to identifiers that are also keywords.
This is especially useful when a library API uses a name that became a keyword
in a later edition: callers can spell it with the `r#` prefix.

Run the example and its test under several Rust editions with:

```sh
./23.compatibility/test.sh
```

The example uses `r#try`, `r#match`, and `r#type` as function and variable
names while preserving ordinary API behavior.
