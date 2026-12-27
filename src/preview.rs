use super::*;
extern "C" {
    fn cairo_create(s: *mut CairoSurfaceT) -> *mut CairoT;
    fn cairo_destroy(cr: *mut CairoT);
    fn cairo_surface_write_to_png(s: *mut CairoSurfaceT, name: *const std::ffi::c_char) -> i32;
}
pub fn run() {
    let mut st = AppState::new(ptr::null_mut());
    st.cfg.scale = 1.;
    st.cfg.opacity = 1.;
    let frames = std::env::args()
        .nth(2)
        .and_then(|x| x.parse::<usize>().ok())
        .unwrap_or(8);
    let kind = std::env::args().nth(3).unwrap_or_default();
    let mut mate = AppState::new(ptr::null_mut());
    if kind == "cuddle" {
        for (p, d, x) in [(&mut st, 1., 596.), (&mut mate, -1., 684.)] {
            p.x = x;
            p.y = 420.;
            p.initialized = true;
            p.state = State::Sleep;
            p.cuddle = 0.01;
            p.state_timer = 100.;
            p.target_x = x;
            p.target_y = 420.;
            p.facing = d;
            p.cfg.scale = 1.;
            p.yaw = if d > 0. { 0.75 } else { PI - 0.75 };
            p.tail_yaw = p.yaw;
            p.cfg.theme_mode = if d > 0. { "otoñal" } else { "winter" }.into();
            p.run_blend = 0.;
            p.sleep_blend = 1.;
        }
    }
    for i in 0..frames {
        st.t = i as f64 / 30.;
        st.breath_phase = st.t * 3.;
        st.gait_phase = st.t * 4. * PI;
        st.yaw = i as f64 * 2. * PI / frames as f64;
        st.tail_yaw = st.yaw;
        st.blink_amt = if i % 88 == 47 { 1. } else { 0. };
        match std::env::args().nth(3).as_deref() {
            Some(kind @ ("snow" | "ball" | "autumn")) => {
                st.cfg.december = kind != "autumn";
                st.cfg.theme_mode = "auto".into();
                st.cfg.fondo_theme = "rojo".into();
                if i == 0 {
                    st.play();
                    st.solo = ball::Solo::new(st.x + 44., st.y, 1., kind == "snow");
                }
                st.state_timer = 9. - st.t;
                st.chase(1. / 30.);
                st.yaw = if st.facing > 0. { 0.32 } else { PI - 0.32 };
                st.tail_yaw = st.yaw;
                st.run_blend = 0.;
            }
            Some(kind @ ("otoñal" | "azul" | "winter" | "auto")) => {
                st.cfg.december = false;
                st.cfg.theme_mode = kind.into();
                st.yaw = 0.53;
                st.tail_yaw = st.yaw;
                if kind == "auto" {
                    st.sit_blend = 1.;
                    st.run_blend = 0.;
                    st.yaw = 1.22;
                    st.tail_yaw = st.yaw;
                    st.cfg.theme_mode = "otoñal".into();
                }
            }
            Some(kind @ ("listen" | "duo" | "solo")) => {
                st.music = match kind {
                    "listen" => Music::Listen,
                    "duo" => Music::Duo,
                    _ => Music::Solo,
                };
                st.state = State::Music;
                st.last_frame_us = (st.t * 1000000.) as i64;
                st.sit_blend = if kind == "listen" { 1. } else { 0. };
                st.run_blend = 0.;
                st.yaw = st.music_yaw();
                st.tail_yaw = st.yaw;
            }
            Some("held") => {
                st.grab.amount = 1.;
                st.grab.held = true;
                st.grab.sway = (st.t * 15.).sin() * 16.;
                st.yaw = if i % 2 == 0 { 0.64 } else { PI - 0.64 };
                st.tail_yaw = st.yaw;
                st.run_blend = 0.;
            }
            Some("moods") => {
                st.yaw = PI * 0.5;
                st.tail_yaw = st.yaw;
                st.sit_blend = 1.;
                st.run_blend = 0.;
                st.reaction = 1.;
                st.mood = i % 5;
            }
            Some("cuddle") => {
                for p in [&mut st, &mut mate] {
                    p.cuddle = i as f64 / 30. + 0.001;
                    p.breath_phase = p.cuddle * 1.7;
                    p.yaw = if p.facing > 0. { 0.75 } else { PI - 0.75 };
                    p.tail_yaw = p.yaw;
                }
            }
            Some("sleep") => {
                st.sleep_blend = 1.;
                st.run_blend = 0.;
            }
            Some("sit") => {
                st.sit_blend = 1.;
                st.run_blend = 0.;
            }
            Some("blue") => st.cfg.theme_mode = "azul".into(),
            _ => {}
        }
        let transition = kind == "dust" || kind == "rise";
        let (width, height) = if transition { (720, 760) } else { (560, 380) };
        let mut data = vec![0u32; (width * height) as usize];
        unsafe {
            let s = cairo_image_surface_create_for_data(
                data.as_mut_ptr().cast(),
                CAIRO_FORMAT_ARGB32,
                width,
                height,
                width * 4,
            );
            let c = cairo_create(s);
            cairo_translate(c, width as f64 / 2., if transition { 360. } else { 310. });
            cairo_scale(c, 2., 2.);
            if kind == "cuddle" {
                cairo_translate(c, -60., -20.);
            }
            if transition {
                st.gait_phase = 0.;
                st.yaw = 0.7;
                st.tail_yaw = st.yaw;
                cairo_translate(c, -st.win_w() * 0.5, -st.win_h() * 0.8);
                let t = i as f64 / frames.saturating_sub(1).max(1) as f64;
                let rise = kind == "rise";
                dust::draw(c, &st, 1., if rise { 1. - t } else { t }, rise);
            } else {
                paper::paint(c, &st, 0., Default::default());
            }
            if kind == "cuddle" {
                cairo_translate(c, 120., 0.);
                paper::paint(c, &mate, 0., Default::default());
            }
            let name = CString::new(format!("brew-{i:03}.png")).unwrap();
            assert_eq!(cairo_surface_write_to_png(s, name.as_ptr()), 0);
            cairo_destroy(c);
            cairo_surface_destroy(s);
        }
    }
}
