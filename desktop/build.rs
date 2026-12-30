//! Gives the program its icon and its name on Windows.

fn main() {
    println!("cargo:rerun-if-changed=../assets/brand/icon.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("../assets/brand/icon.ico")
        .set("ProductName", "Quantika")
        .set("FileDescription", "Quantika")
        .compile()
        .expect("the icon goes in the program");
}
