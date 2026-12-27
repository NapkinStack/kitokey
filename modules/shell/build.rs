#[path = "src/errors/address.rs"]
mod address;

/// Beside the module, in the repository.
const POLICY: &str = "../../docs/privacy.md";

fn main() {
    println!("cargo:rerun-if-env-changed=KITOKEY_REPORTS_URL");
    // Given, it is where every report goes: the person must be able to read it in the policy (D265).
    if let Some(url) = std::env::var("KITOKEY_REPORTS_URL").ok().filter(|url| !url.is_empty()) {
        println!("cargo:rerun-if-changed={POLICY}");
        let policy = std::fs::read_to_string(POLICY).unwrap_or_default();
        if let Err(why) = address::named(&url, &policy) {
            panic!("KITOKEY_REPORTS_URL: {why}");
        }
    }
    tauri_build::build()
}
