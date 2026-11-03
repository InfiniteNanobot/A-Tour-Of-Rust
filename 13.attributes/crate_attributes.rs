// Crate-level inner attributes set crate output type and its compiled name.
#![crate_type = "lib"]
#![crate_name = "attribute_demo"]

pub fn public_function() {
    println!("called the public library function");
}

fn private_function() {
    println!("called a private library function");
}

pub fn indirect_access() {
    private_function();
}
