fn main() {
    // SMAppService (launch at login) is looked up at runtime, so make sure the
    // framework that provides it is loaded.
    println!("cargo:rustc-link-lib=framework=ServiceManagement");
    println!("cargo:rustc-link-lib=framework=CoreGraphics");
}
