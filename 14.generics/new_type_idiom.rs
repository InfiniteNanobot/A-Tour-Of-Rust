struct Miles(f64);
struct Kilometers(f64);

impl Miles {
    fn to_kilometers(&self) -> Kilometers {
        Kilometers(self.0 * 1.609_344)
    }
}

impl Kilometers {
    fn to_miles(&self) -> Miles {
        Miles(self.0 / 1.609_344)
    }
}

fn is_marathon(distance: &Miles) -> bool {
    distance.0 >= 26.2
}

fn main() {
    let distance = Miles(30.0);
    let metric = distance.to_kilometers();

    assert!(is_marathon(&distance));
    assert!(is_marathon(&metric.to_miles()));

    // `is_marathon(&metric)` is a type error: kilometers are not miles.
    let Miles(raw_miles) = distance;
    println!("Distance in miles: {raw_miles}");
}
