//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    // Shortcuts keep these numbers across updates. Explorer shows the lowest one on the file.
    r.set_icon_with_id("res/logo/clear.ico", "101")
        .set_icon_with_id("res/logo/dark.ico", "102")
        .set_icon_with_id("res/logo/blue.ico", "103")
        .set_icon_with_id("res/logo/aurora.ico", "104")
        .set_icon_with_id("res/logo/bird.ico", "105")
        .set_icon_with_id("res/logo/light.ico", "106")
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
