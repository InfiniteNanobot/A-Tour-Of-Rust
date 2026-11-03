#[derive(Clone, Copy)]
struct Book {
    title: &'static str,
    year: u32,
}

fn borrow_book(book: &Book) {
    println!("{} ({})", book.title, book.year);
}

fn update_edition(book: &mut Book) {
    book.year = 2014;
}

fn main() {
    let immutable_book = Book { title: "Rust", year: 2010 };
    let mut mutable_book = immutable_book;

    borrow_book(&immutable_book);
    borrow_book(&mutable_book);
    update_edition(&mut mutable_book);
    borrow_book(&mutable_book);

    // update_edition(&mut immutable_book); // Cannot mutably borrow an immutable binding.
}
