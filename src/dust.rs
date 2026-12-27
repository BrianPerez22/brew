use super::*;

extern "C" {
    fn cairo_image_surface_create(format: i32, width: i32, height: i32) -> *mut CairoSurfaceT;
    fn cairo_image_surface_get_data(surface: *mut CairoSurfaceT) -> *mut u8;
    fn cairo_create(surface: *mut CairoSurfaceT) -> *mut CairoT;
    fn cairo_destroy(cr: *mut CairoT);
    fn cairo_surface_flush(surface: *mut CairoSurfaceT);
    fn cairo_surface_mark_dirty(surface: *mut CairoSurfaceT);
}

pub const LIFT: f64 = 37.;

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy, Default)]
pub struct Flight {
    pub pose: f64,
    pub spread: f64,
    pub beat: f64,
    pub lift: f64,
}

impl Flight {
    pub fn at(t: f64) -> Self {
        let beat = (t * 6. * PI).sin();
        let spread = smooth(t / 0.42) * smooth((0.92 - t) / 0.23);
        Self {
            pose: smooth((1. - t) / 0.16),
            spread,
            beat,
            lift: spread * (LIFT - 3. * beat),
        }
    }
}

unsafe fn stars(cr: *mut CairoT, t: f64, strength: f64) {
    for i in 0..22 {
        let f = i as f64;
        let phase = (t * 2.4 + f * 0.618).fract();
        let a = (PI * phase).sin() * strength;
        let x = (f * 2.4).cos() * (68. + (f * 17.) % 63.);
        let y = 34. - phase * 151.;
        if x.abs() < 44. && y < -38. {
            continue;
        }
        wc_radial_bloom(cr, x, y, 15., Rgba::hex(0xffc238, a));
        cairo_set_source_rgba(cr, 1., 0.99, 0.87, a);
        for j in 0..8 {
            let angle = j as f64 * PI / 4.;
            let r = if j % 2 == 0 { 8. } else { 2. };
            cairo_line_to(cr, x + r * a * angle.cos(), y + 1.4 * r * a * angle.sin());
        }
        cairo_fill(cr);
    }
}

pub unsafe fn draw(cr: *mut CairoT, st: &AppState, sc: f64, fade: f64, returning: bool) {
    if fade <= 0. {
        return draw_scene(cr, st, sc, 0., Flight::default());
    }
    if fade >= 1. {
        return;
    }
    let t = 1. - fade;
    let flight = if returning {
        Flight::at(t)
    } else {
        Flight::default()
    };
    let happy = flight.spread;
    let sad = if returning { 0. } else { smooth(fade / 0.25) };
    let amount = if returning {
        1. - t / 0.5
    } else {
        (fade - 0.42) / 0.58
    };
    cairo_save(cr);
    cairo_translate(cr, 0., -flight.lift * sc);
    let local = || {
        cairo_translate(cr, st.win_w() * 0.5, st.win_h() * 0.8);
        cairo_scale(cr, sc, sc);
    };
    if happy > 0. {
        cairo_save(cr);
        local();
        wc_radial_bloom(cr, 0., -47., 115., Rgba::hex(0xffd268, 0.68 * happy));
        cairo_restore(cr);
    }
    if amount > 0. {
        fragments(cr, st, sc, amount, sad, flight);
    } else {
        cairo_save(cr);
        draw_scene(cr, st, sc, sad, flight);
        cairo_restore(cr);
    }
    if happy > 0. {
        local();
        stars(cr, t, happy);
    }
    cairo_restore(cr);
}

unsafe fn fragments(cr: *mut CairoT, st: &AppState, sc: f64, t: f64, sad: f64, flight: Flight) {
    let w = st.win_w().ceil() as i32;
    let h = (st.win_h() + 210.).ceil() as i32;
    // GTK may retain the surface after this draw callback.
    let surface = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, w, h);
    let ctx = cairo_create(surface);
    draw_scene(ctx, st, sc, sad, flight);
    cairo_destroy(ctx);
    cairo_surface_flush(surface);
    let data = cairo_image_surface_get_data(surface);
    if data.is_null() {
        cairo_surface_destroy(surface);
        return draw_scene(cr, st, sc, sad, flight);
    }
    let pixels = std::slice::from_raw_parts_mut(data.cast::<u32>(), (w * h) as usize);
    let step = (8. * sc).round().max(5.) as i32;
    for (index, pixel) in pixels.iter_mut().enumerate() {
        let alpha = *pixel >> 24;
        if alpha == 0 {
            continue;
        }
        let x = index as i32 % w;
        let y = index as i32 / w;
        // Stable noise gives each small patch its own release time and trajectory.
        let hash =
            ((x / step) as u32).wrapping_mul(73856093) ^ ((y / step) as u32).wrapping_mul(19349663);
        let noise = |shift: u32| ((hash >> shift) & 255) as f64 / 255.;
        let height = ((st.win_h() * 0.8 - y as f64) / (110. * sc)).clamp(0., 1.);
        let age = t - (0.28 * height + 0.21 * noise(0));
        if age <= 0. {
            continue;
        }
        if alpha > 70 && x % step == step / 2 && y % step == step / 2 {
            let p = (age / 0.51).min(1.);
            let a = (age * 14.).min(1.) * (1. - p.powi(3));
            let size = (6. + 5. * noise(16)) * (1. - 0.4 * p) * sc.max(0.8);
            let ash = 0.24 + 0.56 * noise(8);
            if flight.pose > 0. {
                cairo_set_source_rgba(cr, 1., 0.71 + 0.27 * noise(8), 0.32 + 0.46 * noise(16), a);
            } else {
                cairo_set_source_rgba(cr, ash, ash * 0.96, ash * 0.95, a);
            }
            let dx = (noise(8) - 0.5) * 72. * p + 9. * p * (p * 7. + noise(16) * 6.).sin();
            let dy = (92. + 102. * noise(24)) * p.powi(2);
            cairo_rectangle(
                cr,
                x as f64 + dx - size / 2.,
                y as f64 + dy - size / 2.,
                size,
                size,
            );
            cairo_fill(cr);
        }
        let keep = ((1. - age * 6.).max(0.) * 256.) as u32;
        *pixel = (((*pixel & 0x00ff00ff) * keep >> 8) & 0x00ff00ff)
            | ((((*pixel >> 8) & 0x00ff00ff) * keep) & 0xff00ff00);
    }
    cairo_surface_mark_dirty(surface);
    cairo_save(cr);
    let pattern = cairo_pattern_create_for_surface(surface);
    cairo_set_source(cr, pattern);
    cairo_paint(cr);
    cairo_restore(cr);
    cairo_pattern_destroy(pattern);
    cairo_surface_destroy(surface);
}
