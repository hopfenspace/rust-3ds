use std::fs;
use std::panic::set_hook;

use citro2d::C2d;
use citro2d::image::Image;
use ctru::prelude::*;
use ctru::services::romfs::RomFS;

fn main() {
    set_hook(Box::new(|info| {
        let payload = info.payload_as_str();
        println!("Panic: {payload:?}");
        std::thread::sleep(std::time::Duration::from_secs(10));
    }));

    let apt = Apt::new().unwrap();
    let mut hid = Hid::new().unwrap();
    let gfx = Gfx::new().unwrap();
    let _console = Console::new(gfx.bottom_screen.borrow_mut());
    let _rom_fs = RomFS::new().unwrap();

    let mut c2d = C2d::init().unwrap();
    let screen = c2d
        .create_screen_target(gfx.top_screen.borrow_mut())
        .unwrap();

    println!("Loading image...");
    let image = fs::read("romfs:/top.png").unwrap();
    let image = image::load_from_memory(&image).unwrap();
    let mut image = Image::from_image(image);
    println!("Loaded image.");
    println!("Press Start to exit.");

    while apt.main_loop() {
        gfx.wait_for_vblank();

        hid.scan_input();
        if hid.keys_down().contains(KeyPad::START) {
            break;
        }

        c2d.draw(&screen, |ctx| {
            ctx.image(&mut image, 0., 0.)?;
            Ok(())
        })
        .unwrap();
    }
}
