pub fn public_function() {
    println!("called rary::public_function()");
}

fn private_function() {
    println!("called rary::private_function()");
}

pub fn indirect_access() {
    print!("called rary::indirect_access(), which calls\n> ");
    private_function();
}
