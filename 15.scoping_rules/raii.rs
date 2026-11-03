fn allocate_and_release() {
    let _heap_value = Box::new(3_i32);
    // The box is dropped and its allocation freed at the end of this scope.
}

struct Tracked(&'static str);

impl Drop for Tracked {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}

fn main() {
    let _outer = Box::new(5_i32);
    {
        let _inner = Box::new(4_i32);
        let _tracked = Tracked("inner value");
    } // Inner values are dropped here.

    for _ in 0..10 {
        allocate_and_release();
    }
}
