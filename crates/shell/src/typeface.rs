//! BlackBird Sans and BlackBird Display, in the weights the interface uses. They are part of the program, so it looks the same
//! on every computer. Letters they do not have come from Windows.
use smooth_compose::Gfx;

const FILES: [&[u8]; 4] = [
    include_bytes!("../res/fonts/BlackBirdSans-Medium.ttf"),
    include_bytes!("../res/fonts/BlackBirdSans-SemiBold.ttf"),
    include_bytes!("../res/fonts/BlackBirdSans-Bold.ttf"),
    include_bytes!("../res/fonts/BlackBirdDisplay-Black.ttf"),
];

/// Choose the typeface with this name; empty for the one of Windows.
pub fn choose(gfx: &Gfx, name: &str) {
    let _ = gfx.shared.bring(&FILES);
    gfx.shared.set_family(name);
}
