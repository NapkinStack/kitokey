//! On Windows with Vulkan, the linker delays Vulkan's loader, `vulkan-1.dll`, to its first call:
//! a Windows with no graphics driver has none, and still starts the program (D183, ADR-0003;
//! `src/loader.rs` holds the delay-load hooks). Elsewhere, nothing.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let windows =
        std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if windows && std::env::var_os("CARGO_FEATURE_VULKAN").is_some() {
        println!("cargo:rustc-link-arg=/DELAYLOAD:vulkan-1.dll");
        println!("cargo:rustc-link-arg=delayimp.lib");
    }
}
