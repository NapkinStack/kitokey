//! D139's probe: what a Rust program reaches of StoreKit 2 through one Swift file.
#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn store_probe();
}

fn main() {
    #[cfg(target_os = "macos")]
    // SAFETY: takes nothing and returns nothing; blocks this thread until the probe has ended.
    unsafe {
        store_probe()
    };
    #[cfg(not(target_os = "macos"))]
    println!("no store on this system");
}
