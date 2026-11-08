//! Helpers used only from the parent package's tests.

/// Assert that a piece of text contains an expected fragment.
pub fn assert_description_contains(description: &str, fragment: &str) {
    assert!(
        description.contains(fragment),
        "{description:?} did not contain {fragment:?}"
    );
}
