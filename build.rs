//! Embeds the icon and version details into the .exe on Windows.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icon.ico");
        resource.set("ProductName", "ROI Calculator");
        resource.set("FileDescription", "ROI Calculator");
        if let Err(error) = resource.compile() {
            // Without the Windows SDK only the icon is missing.
            println!("cargo:warning=could not embed the icon: {error}");
        }
    }
}
