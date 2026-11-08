#![doc(html_playground_url = "https://play.rust-lang.org/")]
//! Documentation and playground integration examples.
//!
//! The crate-level playground URL enables Run links for eligible code blocks
//! in generated documentation. See the repository README for mdBook's
//! `editable` code-fence syntax.
//!
//! ```
//! use rust_by_example_meta::greet;
//! assert_eq!(greet("Rust"), "Hello, Rust!");
//! ```

/// Creates a short greeting.
///
/// # Examples
///
/// ```
/// assert_eq!(rust_by_example_meta::greet("world"), "Hello, world!");
/// ```
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

/// An API module whose selected item is re-exported into the crate root.
pub mod api {
    /// A small value type documented at its original definition.
    pub struct Message(pub String);
}

/// Re-export a public API and inline its docs at the re-export location.
#[doc(inline)]
pub use api::Message;

/// Re-export another name but keep rustdoc's normal external link behavior.
#[doc(no_inline)]
pub use api::Message as LinkedMessage;

/// Documentation helper intentionally hidden from generated API docs.
#[doc(hidden)]
pub fn internal_doc_helper() -> &'static str {
    "hidden from rustdoc output"
}

#[cfg(test)]
mod tests {
    use super::{greet, Message};

    #[test]
    fn greeting_and_reexported_type_are_usable() {
        assert_eq!(greet("tests"), "Hello, tests!");
        let message = Message(String::from("documented"));
        assert_eq!(message.0, "documented");
    }
}
