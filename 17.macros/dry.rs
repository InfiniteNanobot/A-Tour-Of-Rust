use std::ops::{Add, Mul, Sub};

macro_rules! assert_equal_len {
    ($left:expr, $right:expr, $function:ident, $operator:tt) => {
        assert_eq!(
            $left.len(),
            $right.len(),
            "{}: length mismatch for operator {}",
            stringify!($function),
            stringify!($operator),
        );
    };
}

macro_rules! vector_op {
    ($function:ident, $trait:ident, $operator:tt, $method:ident) => {
        fn $function<T>(left: &mut Vec<T>, right: &[T])
        where
            T: $trait<T, Output = T> + Copy,
        {
            assert_equal_len!(left, right, $function, $operator);
            for (left, right) in left.iter_mut().zip(right) {
                *left = $trait::$method(*left, *right);
            }
        }
    };
}

vector_op!(add_assign, Add, +=, add);
vector_op!(multiply_assign, Mul, *=, mul);
vector_op!(subtract_assign, Sub, -=, sub);

fn main() {
    let mut added = vec![1, 2, 3];
    add_assign(&mut added, &[2, 3, 4]);

    let mut multiplied = vec![2, 2, 2];
    multiply_assign(&mut multiplied, &[3, 3, 3]);

    let mut subtracted = vec![3, 3, 3];
    subtract_assign(&mut subtracted, &[2, 2, 2]);

    println!("added: {added:?}");
    println!("multiplied: {multiplied:?}");
    println!("subtracted: {subtracted:?}");
}

#[cfg(test)]
mod tests {
    macro_rules! test_vector_operation {
        ($name:ident, $function:ident, $left:expr, $right:expr, $expected:expr) => {
            #[test]
            fn $name() {
                let mut values = vec![$left; 3];
                let other = vec![$right; 3];
                super::$function(&mut values, &other);
                assert_eq!(values, vec![$expected; 3]);
            }
        };
    }

    test_vector_operation!(adds_elements, add_assign, 1_u32, 2_u32, 3_u32);
    test_vector_operation!(multiplies_elements, multiply_assign, 2_u32, 3_u32, 6_u32);
    test_vector_operation!(subtracts_elements, subtract_assign, 3_u32, 2_u32, 1_u32);
}
