#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

fn main() {
    let maybe_number = Some(7);

    // `if let` handles a matching pattern without an exhaustive `match`.
    if let Some(number) = maybe_number {
        println!("Got a number: {number}");
    } else {
        println!("No number found");
    }

    let message = Message::Move { x: 3, y: 4 };
    if let Message::Move { x, y } = message {
        println!("Move to ({x}, {y})");
    }

    if let Message::Write(text) = Message::Write(String::from("hello")) {
        println!("Message: {text}");
    }
    if let Message::Quit = Message::Quit {
        println!("Quit");
    }
}
