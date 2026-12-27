//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/birdbar.ico")
        .set_manifest_file("res/birdbar.manifest")
        .set("ProductName", "BirdBar")
        .set("FileDescription", "BirdBar")
        .set("CompanyName", "BlackBird")
        .set("OriginalFilename", "birdbar.exe")
        .set("InternalName", "birdbar")
        .set("LegalCopyright", "Based on Smooth by fursonek and contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
