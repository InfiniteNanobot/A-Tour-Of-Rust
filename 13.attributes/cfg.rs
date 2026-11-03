#[cfg(target_os = "linux")]
fn report_os() {
    println!("Compiled for Linux");
}

#[cfg(not(target_os = "linux"))]
fn report_os() {
    println!("Compiled for a non-Linux target");
}

fn main() {
    // `#[cfg]` removes code at compile time; `cfg!` evaluates to a bool.
    report_os();
    if cfg!(target_os = "linux") {
        println!("cfg! reports Linux");
    } else {
        println!("cfg! reports a non-Linux target");
    }
}
