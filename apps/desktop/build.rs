fn main() {
    println!("cargo:rerun-if-changed=../../assets/brand/favicon.ico");
    winresource::WindowsResource::new()
        .set_icon("../../assets/brand/favicon.ico")
        .set("ProductName", "AdvancedVoiceControl")
        .compile()
        .expect("Windows icon");
}
