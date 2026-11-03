mod containers {
    pub struct OpenBox<T> {
        pub contents: T,
    }

    pub struct ClosedBox<T> {
        contents: T,
    }

    impl<T> ClosedBox<T> {
        pub fn new(contents: T) -> Self {
            Self { contents }
        }

        pub fn contents(&self) -> &T {
            &self.contents
        }
    }
}

fn main() {
    let open_box = containers::OpenBox { contents: "public" };
    println!("Open box: {}", open_box.contents);

    // Private fields enforce construction through the public constructor
    // and access through the public method.
    let closed_box = containers::ClosedBox::new("encapsulated");
    println!("Closed box: {}", closed_box.contents());

    // These are rejected because `contents` is private:
    // let invalid = containers::ClosedBox { contents: "secret" };
    // println!("{}", closed_box.contents);
}
