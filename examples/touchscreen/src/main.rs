use std::panic::set_hook;

use citro2d::C2d;
use citro2d::color::Rgba;
use ctru::prelude::*;

fn main() {
    set_hook(Box::new(|info| {
        let payload = info.payload_as_str();
        println!("Panic: {payload:?}");
        std::thread::sleep(std::time::Duration::from_secs(10));
    }));

    let apt = Apt::new().unwrap();
    let mut hid = Hid::new().unwrap();
    let gfx = Gfx::new().unwrap();
    let _console = Console::new(gfx.top_screen.borrow_mut());

    let mut c2d = C2d::init().unwrap();
    let btm_scrn = c2d
        .create_screen_target(gfx.bottom_screen.borrow_mut())
        .unwrap();

    println!("Hello, World!");
    println!("\x1b[29;16HPress Start to exit");

    let mut points = Vec::with_capacity(3);

    let mut prev_touch = None;
    while apt.main_loop() {
        gfx.wait_for_vblank();

        hid.scan_input();
        if hid.keys_down().contains(KeyPad::START) {
            break;
        }
        let current_touch = {
            let (x, y) = hid.touch_position();
            if x == 0 && y == 0 {
                None
            } else {
                let x = (x - 5) as f32 / 309.;
                let y = (y - 5) as f32 / 229.;
                Some((x, y))
            }
        };
        if current_touch.is_none()
            && let Some((x, y)) = prev_touch
        {
            points.push((x, y));
        }

        c2d.draw(&btm_scrn, |ctx| {
            for (x, y) in &points {
                ctx.circle(320. * x, 240. * y, 5., Rgba::WHITE)?;
            }
            Ok(())
        })
        .unwrap();

        prev_touch = current_touch;
    }
}
