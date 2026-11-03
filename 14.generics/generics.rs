struct Concrete;
struct Single(Concrete);
struct SingleGen<T>(T);

fn main() {
    let _concrete = Single(Concrete);

    // A type parameter can be specified explicitly or inferred.
    let _explicit: SingleGen<char> = SingleGen('a');
    let _inferred_concrete = SingleGen(Concrete);
    let _inferred_integer = SingleGen(6);
    let _inferred_char = SingleGen('a');
}
