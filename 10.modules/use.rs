mod deeply {
    pub mod nested {
        pub fn function() {
            println!("called deeply::nested::function");
        }
    }
}

// Import a path under a local alias.
use crate::deeply::nested::function as other_function;

mod facade {
    // Re-export an item as part of this module's public interface.
    pub use crate::deeply::nested::function;
}

fn function() {
    println!("called the local function");
}

fn main() {
    other_function();

    // A `use` declaration can also be limited to a block.
    {
        use crate::deeply::nested::function;
        function();
    }

    function(); // The block-local import did not shadow this name here.
    facade::function();
}
