//! Gives the program its icon, its manifest and the name Windows shows when it asks for an administrator.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // What it needs of Windows comes from System32, whatever lies next to the program: it is started as administrator from a folder of the user.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("../shell/res/logo/clear.ico")
        .set_manifest_file("../shell/res/birdbar.manifest")
        .set("ProductName", "BirdBar")
        .set("FileDescription", "BirdBar temperature helper")
        .set("CompanyName", "BlackBird")
        .set("OriginalFilename", "birdbar-sensors.exe")
        .set("InternalName", "birdbar-sensors")
        .set("LegalCopyright", "BlackBird, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
