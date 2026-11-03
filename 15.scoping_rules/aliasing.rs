struct Point { x: i32, y: i32, z: i32 }

fn main() {
    let mut point = Point { x: 0, y: 0, z: 0 };

    {
        let first = &point;
        let second = &point;
        println!("({}, {}, {})", first.x, second.y, point.z);
        // let mutable = &mut point; // Shared borrows prevent a mutable borrow.
        println!("Still borrowed: ({}, {}, {})", first.x, second.y, point.z);
    }

    // The shared borrows have ended, so a unique mutable borrow is allowed.
    let mutable = &mut point;
    mutable.x = 5;
    mutable.y = 2;
    mutable.z = 1;
    println!("Updated: ({}, {}, {})", mutable.x, mutable.y, mutable.z);

    let view = &point;
    println!("Final: ({}, {}, {})", view.x, view.y, view.z);
}
