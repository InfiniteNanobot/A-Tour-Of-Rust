struct Droppable(&'static str);

impl Drop for Droppable {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}

fn main() {
    let outer = Droppable("outer");
    {
        let _first = Droppable("first");
        {
            let _second = Droppable("second");
            println!("leaving inner scope");
        }
        println!("left inner scope");
    }

    drop(outer); // `Drop::drop` runs immediately; it won't run again at scope end.
    println!("end of main");
}
