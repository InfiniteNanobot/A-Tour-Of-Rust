struct Marker;
struct Concrete(Marker);
struct Generic<T>(T);

fn regular(_: Concrete) {}
fn specialized(_: Generic<Marker>) {}
fn generic<T>(_: Generic<T>) {}

fn main() {
    regular(Concrete(Marker));
    specialized(Generic(Marker));
    generic::<char>(Generic('a')); // Explicit type parameter.
    generic(Generic(6_i32)); // Inferred type parameter.
}
