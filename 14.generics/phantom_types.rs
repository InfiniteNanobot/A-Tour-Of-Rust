use std::marker::PhantomData;

// `Unit` distinguishes values statically but stores no value at runtime.
#[derive(PartialEq)]
struct PhantomTuple<A, Unit>(A, PhantomData<Unit>);

#[derive(PartialEq)]
struct PhantomStruct<A, Unit> {
    value: A,
    unit: PhantomData<Unit>,
}

fn main() {
    let tuple_meters: PhantomTuple<char, u32> = PhantomTuple('m', PhantomData);
    let tuple_seconds: PhantomTuple<char, f64> = PhantomTuple('m', PhantomData);

    let struct_meters: PhantomStruct<char, u32> = PhantomStruct {
        value: 'm',
        unit: PhantomData,
    };
    let struct_seconds: PhantomStruct<char, f64> = PhantomStruct {
        value: 'm',
        unit: PhantomData,
    };

    // Different phantom parameters make these distinct, non-comparable types.
    let _ = (tuple_meters, tuple_seconds, struct_meters, struct_seconds);
}
