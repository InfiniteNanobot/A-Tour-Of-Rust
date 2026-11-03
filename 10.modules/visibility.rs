mod account {
    fn private_balance() -> u32 {
        100
    }

    pub fn print_balance() {
        // Items in a module can access its private items.
        println!("Balance: {}", private_balance());
    }

    pub(crate) fn audit() {
        println!("Audited balance: {}", private_balance());
    }

    pub mod reports {
        pub fn monthly() {
            println!("Monthly report");
        }

        // Visible to the parent module, but not to the crate root.
        pub(super) fn internal_report() {
            println!("Internal report");
        }
    }

    pub fn print_internal_report() {
        reports::internal_report();
    }
}

fn main() {
    account::print_balance();
    account::audit();
    account::reports::monthly();
    account::print_internal_report();

    // Private items and private modules cannot be accessed from here:
    // account::private_balance();
    // account::reports::internal_report();
}
