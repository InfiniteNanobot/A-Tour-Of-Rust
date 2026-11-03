mod structures;
mod enums;
mod enums_use;
mod c_like_enums;
mod linked_list;
mod constants;

fn main() {
    println!("=== custum types. ===");
    println!("=== structures. ===");
    structures::structures();
    println!("=== enums. ===");
    enums::enums();
    println!("=== enums_use. ===");
    enums_use::enums_use();
    println!("=== c_like_enums. ===");
    c_like_enums::c_like_enums();
    println!("=== linked_list. ===");
    linked_list::linked_list();
    println!("=== constants. ===");
    constants::constants();
}
