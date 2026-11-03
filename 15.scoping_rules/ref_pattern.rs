#[derive(Clone, Copy)]
struct Point { x: i32, y: i32 }

fn main() {
    let letter = 'Q';
    let ref by_pattern = letter;
    let by_expression = &letter;
    assert_eq!(*by_pattern, *by_expression);

    let point = Point { x: 0, y: 0 };
    let copied_x = {
        let Point { x: ref borrowed_x, y: _ } = point;
        *borrowed_x
    };

    let mut mutable_point = point;
    {
        let Point { x: _, y: ref mut borrowed_y } = mutable_point;
        *borrowed_y = 1;
    }

    let mut pair = (Box::new(5_u32), 3_u32);
    {
        let (_, ref mut last) = pair;
        *last = 2;
    }

    println!("copied x: {copied_x}; point: ({}, {})", point.x, point.y);
    println!("mutable point: ({}, {})", mutable_point.x, mutable_point.y);
    println!("pair: {pair:?}");
}
