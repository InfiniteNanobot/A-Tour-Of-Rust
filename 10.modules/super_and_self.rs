fn function() {
    println!("called the crate-root function");
}

mod outer {
    fn function() {
        println!("called outer::function");
    }

    pub mod inner {
        pub fn function() {
            println!("called outer::inner::function");
        }
    }

    pub fn demonstrate_paths() {
        // `self` refers to this module; `super` refers to its parent.
        self::function();
        super::function();
        self::inner::function();
    }
}

fn main() {
    outer::demonstrate_paths();
}
