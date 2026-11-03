fn main() {
    let value = 3;
    {
        let first_borrow = &value;
        println!("first borrow: {first_borrow}");
    }

    {
        let second_borrow = &value;
        println!("second borrow: {second_borrow}");
    }
    // Each borrow ends before `value` goes out of scope.
}
