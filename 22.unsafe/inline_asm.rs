#[cfg(target_arch = "x86_64")]
fn add_with_assembly(left: u64, right: u64) -> u64 {
    use std::arch::asm;

    let mut result = left;
    // SAFETY: `add` writes its output only to the inout register and does not
    // access memory, touch the stack, or change control flow.
    unsafe {
        asm!(
            "add {result}, {right}",
            result = inout(reg) result,
            right = in(reg) right,
            options(pure, nomem, nostack),
        );
    }
    result
}

#[cfg(not(target_arch = "x86_64"))]
fn add_with_assembly(left: u64, right: u64) -> u64 {
    left + right
}

fn main() {
    assert_eq!(add_with_assembly(19, 23), 42);
}

#[cfg(test)]
mod tests {
    #[test]
    fn asm_operands_pass_inputs_and_collect_outputs() {
        assert_eq!(super::add_with_assembly(1, 2), 3);
        assert_eq!(super::add_with_assembly(u64::MAX - 1, 1), u64::MAX);
    }
}
