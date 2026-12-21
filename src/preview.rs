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
                st.state = State::Play;
                st.snow = kind == "snow";
                st.state_timer = 5.2 - st.t;
                st.yaw = 0.32;
                st.tail_yaw = st.yaw;
                st.facing = 1.;
                st.sit_blend = 1.;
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
            Some("moods") => {
                st.yaw = PI * 0.5;
                st.tail_yaw = st.yaw;
                st.sit_blend = 1.;
                st.run_blend = 0.;
                st.reaction = 1.;
                st.mood = i % 5;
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
        let mut data = vec![0u32; 560 * 380];
        unsafe {
            let s = cairo_image_surface_create_for_data(
                data.as_mut_ptr().cast(),
                CAIRO_FORMAT_ARGB32,
                560,
                380,
                560 * 4,
            );
            let c = cairo_create(s);
            cairo_translate(c, 280., 310.);
            cairo_scale(c, 2., 2.);
            paper::paint(c, &st);
            let name = CString::new(format!("brew-{i:03}.png")).unwrap();
            assert_eq!(cairo_surface_write_to_png(s, name.as_ptr()), 0);
            cairo_destroy(c);
            cairo_surface_destroy(s);
        }
    }
}
