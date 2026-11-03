pub fn literals_and_operators() {
    // Integer addition
    println!("1 + 2 = {}", addition());

    // Integer subtraction
    println!("1 - 2 = {}", subtraction());
    // TODO ^ Try changing `1i32` to `1u32` to see why the type is important

    // Short-circuiting boolean logic
    println!("true AND false is {}", true && false);
    println!("true OR false is {}", true || false);
    println!("NOT true is {}", !true);

    // Bitwise operations
    println!("0011 AND 0101 is {:04b}", 0b0011u32 & 0b0101);
    println!("0011 OR 0101 is {:04b}", 0b0011u32 | 0b0101);
    println!("0011 XOR 0101 is {:04b}", 0b0011u32 ^ 0b0101);
    println!("1 << 5 is {}", 1u32 << 5);
    println!("0x80 >> 2 is 0x{:x}", 0x80u32 >> 2);

    // Use underscores to improve readability!
    println!("One million is written as {}", 1_000_000u32);
}

fn addition() -> u32 {
    return 1u32 + 2;
}

fn subtraction() -> i32 {
    return 1i32 - 2;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_addition() {
        assert_eq!(addition(), 3u32);
    }
    #[test]
    fn test_subtraction() {
        assert_eq!(subtraction(), -1);
    }
}