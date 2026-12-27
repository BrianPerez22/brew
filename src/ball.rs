use super::*;
#[derive(Default)]
pub struct Ball {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    spin: f64,
    scale: f64,
    snow: bool,
    window: *mut GtkWidget,
    area: *mut GtkWidget,
}
impl Ball {
    pub unsafe fn new(app: *mut GtkApplication) -> Box<Self> {
        let window = gtk_application_window_new(app);
        gtk_window_set_decorated(window, 0);
        gtk_window_set_default_size(window, 96, 220);
        gtk_layer_init_for_window(window);
        gtk_layer_set_namespace(window, c"brew-ball".as_ptr());
        gtk_layer_set_exclusive_zone(window, -1);
        gtk_layer_set_keyboard_mode(window, GTK_LAYER_SHELL_KEYBOARD_MODE_NONE);
        gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_LEFT, 1);
        gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_TOP, 1);
        let area = gtk_drawing_area_new();
        let mut b = Box::new(Self {
            window,
            area,
            ..Default::default()
        });
        gtk_drawing_area_set_draw_func(area, Some(draw), ptr::from_mut(&mut *b).cast(), None);
        gtk_window_set_child(window, area);
        b
    }
    fn advance(&mut self, dt: f64, w: f64, h: f64) {
        // Integrate linear drag exactly, then resolve ground and screen collisions.
        let drag = (-0.64 * dt).exp();
        let travel = (1. - drag) / 0.64;
        self.x += self.vx * travel;
        self.y += self.vy * travel;
        self.spin += self.vx * travel / (12. * self.scale.max(0.3));
        self.vx *= drag;
        self.vy *= drag;
        self.z += self.vz * dt - 340. * dt * dt;
        self.vz -= 680. * dt;
        if self.z <= 0. {
            self.z = 0.;
            self.vz = if self.vz.abs() < 42. {
                0.
            } else {
                -self.vz * if self.snow { 0.33 } else { 0.57 }
            };
        }
        for (pos, v, max) in [
            (&mut self.x, &mut self.vx, w),
            (&mut self.y, &mut self.vy, h),
        ] {
            if *pos < 20. || *pos > max - 20. {
                *pos = pos.clamp(20., max - 20.);
                *v *= -0.76;
            }
        }
        if self.z > self.y - 18. {
            self.z = self.y - 18.;
            self.vz = -self.vz.abs() * 0.6;
        }
    }
    unsafe fn show(&self, pet: &AppState) {
        if self.window.is_null() {
            return;
        }
        let monitor = pet.screen.id;
        let overlay = pet.cfg.layer_overlay;
        let opacity = pet.views.iter().find(|v| v.screen == pet.screen).map_or(1., |v| if v.returning { 1. - dust::Flight::at(1. - v.fade).pose } else { v.opacity });
        if opacity == 0. {
            self.hide();
            return;
        }
        gtk_widget_set_opacity(self.area, opacity);
        if gtk_layer_get_monitor(self.window) != monitor {
            gtk_layer_set_monitor(self.window, monitor);
        }
        gtk_layer_set_layer(
            self.window,
            if overlay {
                GTK_LAYER_SHELL_LAYER_OVERLAY
            } else {
                GTK_LAYER_SHELL_LAYER_BOTTOM
            },
        );
        gtk_layer_set_margin(
            self.window,
            GTK_LAYER_SHELL_EDGE_LEFT,
            self.x.round() as i32 - 48,
        );
        gtk_layer_set_margin(
            self.window,
            GTK_LAYER_SHELL_EDGE_TOP,
            self.y.round() as i32 - 190,
        );
        gtk_widget_set_visible(self.window, 1);
        gtk_widget_queue_draw(self.area);
    }
    pub unsafe fn hide(&self) {
        if !self.window.is_null() {
            gtk_widget_set_visible(self.window, 0);
        }
    }
}
unsafe extern "C" fn draw(
    area: *mut GtkDrawingArea,
    cr: *mut CairoT,
    _: i32,
    _: i32,
    data: Gpointer,
) {
    let b = &*(data as *const Ball);
    let surface = gtk_native_get_surface(gtk_widget_get_native(area));
    if !surface.is_null() {
        let empty = cairo_region_create();
        gdk_surface_set_input_region(surface, empty);
        cairo_region_destroy(empty);
    }
    cairo_translate(cr, 48., 190.);
    cairo_scale(cr, b.scale, b.scale);
    paper::sphere(cr, b.snow, b.z / b.scale, 1., b.spin);
}
pub struct Rally {
    joining: bool,
    pub ids: [usize; 2],
    passes: u32,
    time: f64,
    from: usize,
    travel: f64,
    remaining: u32,
    near: f64,
    far: f64,
}
impl Rally {
    pub fn start(ids: [usize; 2], a: &mut AppState, b: &mut AppState) -> Self {
        let h = a.height;
        let w = a.width;
        let half = (w * 0.14).min(290.);
        let cx = ((a.x + b.x) * 0.5).clamp(w * 0.32, w * 0.68);
        let near = a.rng.range(0.70, 0.90) * h;
        let far = a.rng.range(0.36, 0.56) * h;
        let side = if a.x < b.x { 1. } else { -1. };
        let reverse = a.rng.f64() < 0.5;
        for (i, p) in [&mut *a, &mut *b].into_iter().enumerate() {
            p.state = State::Pass;
            p.music = Music::Off;
            p.facing = if i == 0 { side } else { -side };
            p.target_x = (cx - half * p.facing).clamp(p.min_x(), p.max_x());
            p.target_y =
                (if (i == 0) ^ reverse { near } else { far }).clamp(p.min_y(), p.ground_y());
            p.state_timer = 30.;
            p.tap = 0.;
            p.znotes.clear();
        }
        Self {
            ids,
            passes: 0,
            joining: false,
            time: 0.,
            from: 0,
            travel: 0.,
            remaining: 4 + a.rng.next_u32() % 4,
            near,
            far,
        }
    }
    pub unsafe fn tick(
        &mut self,
        ball: &mut Ball,
        a: &mut AppState,
        b: &mut AppState,
        dt: f64,
    ) -> bool {
        if a.state != State::Pass || b.state != State::Pass {
            return false;
        }
        let mut players = [a, b];
        let arrived = |p: &AppState| (p.target_x - p.x).hypot(p.target_y - p.y) < 1.;
        if self.joining {
            let p = &players[0];
            ball.advance(dt, p.width, p.height);
            ball.vx *= (-3. * dt).exp();
            ball.vy *= (-3. * dt).exp();
            ball.show(p);
            if !players.iter().all(|p| arrived(p)) || ball.z > 2. {
                return true;
            }
            self.joining = false;
            self.passes = 1;
        }
        if self.passes == 0 {
            if !players.iter().all(|p| arrived(p)) {
                return true;
            }
            ball.snow = players[0].cfg.december && players[0].rng.f64() < 0.5;
            ball.z = 0.;
            ball.vz = 0.;
            ball.x = players[0].x + players[0].facing * 47. * players[0].logical_scale();
            ball.y = players[0].y;
        }
        self.time += dt;
        if self.time >= self.travel {
            if self.remaining == 0 {
                return false;
            }
            let p = &mut players[self.from];
            p.tap = 1.;
            let roll = self.passes % 3 == 0;
            ball.vz = if roll { 0. } else { p.rng.range(155., 335.) };
            let dest = &mut players[1 - self.from];
            let tx = dest.x + dest.facing * 47. * dest.logical_scale();
            let ty = dest.y;
            self.travel =
                ((ball.x - tx).hypot(ball.y - ty) / dest.rng.range(280., 410.)).clamp(1.18, 2.5);
            let impulse = 0.64 / (1. - (-0.64 * self.travel).exp());
            ball.vx = (tx - ball.x) * impulse;
            ball.vy = (ty - ball.y) * impulse;
            self.time = 0.;
            self.remaining -= 1;
            self.passes += 1;
            self.from = 1 - self.from;
        }
        let p = &players[0];
        ball.advance(dt, p.width, p.height);
        let depth = ((ball.y - self.far) / (self.near - self.far)).clamp(0., 1.);
        ball.scale = p.screen.logical((p.cfg.scale * (0.84 + 0.64 * depth)).clamp(0.4, 1.55));
        ball.show(p);
        for p in players {
            p.tap = p.tap.max(
                if (ball.x - p.x).abs() < 60. * p.logical_scale() && (ball.y - p.y).abs() < 26. {
                    0.8
                } else {
                    0.
                },
            );
            p.watch = ball.z;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walls_and_gravity() {
        let mut ball = Ball {
            x: 21.,
            y: 460.,
            vx: -205.,
            vz: 250.,
            scale: 0.53,
            ..Default::default()
        };
        ball.advance(0.025, 920., 640.);
        assert!(ball.x >= 20. && ball.vx > 0. && ball.vx < 205. && ball.z > 0.);
        for _ in 0..150 {
            ball.advance(0.025, 920., 640.);
        }
        assert_eq!(ball.z, 0.);
    }
    #[test]
    fn rally_rolls_and_bounces() {
        let mut a = AppState::new(ptr::null_mut());
        let mut b = AppState::new(ptr::null_mut());
        a.x = 200.;
        b.x = 1590.;
        for p in [&mut a, &mut b] {
            p.initialized = true;
            p.cfg.speed = 1.;
            p.cfg.scale = 0.53;
        }
        let mut r = Rally::start([0, 1], &mut a, &mut b);
        let mut ball = Ball::default();
        let mut min = 1.;
        let mut max = 0.;
        let mut bounced = false;
        for _ in 0..1400 {
            for p in [&mut a, &mut b] {
                p.cfg_timer = 0.;
                p.step(0.025);
            }
            if !unsafe { r.tick(&mut ball, &mut a, &mut b, 0.025) } {
                break;
            }
            if r.passes > 0 {
                if ball.scale < min {
                    min = ball.scale;
                }
                if ball.scale > max {
                    max = ball.scale;
                }
                if ball.z > 5. {
                    bounced = true;
                }
                if r.passes == 1 {
                    assert_eq!(ball.z, 0.);
                }
            }
        }
        assert!(r.passes >= 4 && bounced && max - min > 0.15);
        a.state = State::Sit;
        assert!(!unsafe { r.tick(&mut ball, &mut a, &mut b, 0.025) });
    }
}

// In solo play the ball stays in world coordinates. The fox has to catch up
// before a paw can impart another impulse.
#[derive(Default)]
pub struct Solo {
    ball: Ball,
    delay: f64,
    kicks: u32,
    base_y: f64,
}
impl Solo {
    pub fn new(x: f64, y: f64, sc: f64, snow: bool) -> Self {
        Self {
            ball: Ball {
                x,
                y,
                scale: sc,
                snow,
                ..Default::default()
            },
            delay: 0.62,
            kicks: 0,
            base_y: y,
        }
    }
    pub unsafe fn paint(&self, p: &AppState, cr: *mut CairoT) {
        let b = &self.ball;
        if b.scale <= 0. {
            return;
        }
        let sc = p.logical_scale();
        let k = b.scale / sc;
        cairo_save(cr);
        cairo_translate(cr, (b.x - p.x) / sc, (b.y - p.y) / sc);
        cairo_scale(cr, k, k);
        paper::sphere(
            cr,
            b.snow,
            b.z / b.scale,
            (p.state_timer * 4.).clamp(0., 1.),
            b.spin,
        );
        cairo_restore(cr);
    }
    pub fn distance(&self, x: f64, y: f64) -> f64 {
        (self.ball.x - x).hypot(self.ball.y - y)
    }
}
impl AppState {
    pub fn chase(&mut self, dt: f64) {
        let sc = self.logical_scale();
        let s = &mut self.solo;
        let b = &mut s.ball;
        s.delay -= dt;
        let dx = b.x - self.x;
        let dy = b.y - self.y;
        if dx.abs() > 4. {
            self.facing = dx.signum();
        }
        let close = dx.abs() < 53. * sc && dy.abs() < 20. * sc && b.z < 6.;
        if close && s.delay <= 0. && self.state_timer > 1.25 {
            let sign = if b.x < 220. {
                1.
            } else if b.x > self.width - 220. {
                -1.
            } else {
                self.facing
            };
            let strength = self.rng.range(126., 203.) * sc.sqrt();
            b.vx = sign * strength;
            b.vy = if b.y > self.height - 115. {
                -1.
            } else if b.y < 200. {
                1.
            } else {
                self.rng.range(-1., 1.)
            } * self.rng.range(40., 76.);
            b.vz = if s.kicks % 2 == 0 {
                0.
            } else {
                self.rng.range(186., 295.) * sc.sqrt()
            };
            s.kicks += 1;
            s.delay = 0.85;
            self.tap = 1.;
        }
        b.advance(dt, self.width, self.height);
        for (pos, v, min, max) in [
            (&mut b.x, &mut b.vx, 135. * sc, self.width - 135. * sc),
            (&mut b.y, &mut b.vy, 120. * sc, self.height - 24.),
        ] {
            if *pos < min || *pos > max {
                *pos = pos.clamp(min, max);
                *v *= -0.68;
            }
        }
        b.scale = sc * (1. + (b.y - s.base_y) / 300.).clamp(0.73, 1.32);
        self.watch = b.z / sc;
        let gap = (b.x - self.x).abs();
        let goal_x = b.x - self.facing * 44. * sc;
        let goal_y = b.y - 3. * sc;
        let d = (goal_x - self.x).hypot(goal_y - self.y);
        // Pause briefly to watch the shot, then trot after it.
        if d > 2. && (s.delay < 0.61 || gap > 94.) {
            let step = (dt * (90. + 1.55 * d) * self.cfg.speed.clamp(0.7, 1.55)).min(d);
            self.x += (goal_x - self.x) * step / d;
            self.y += (goal_y - self.y) * step / d;
            self.y = self.y.clamp(115. * sc, self.height - 18.);
            self.gait_phase += step * PI / (36. * sc);
        }
    }
}
impl Rally {
    pub fn join(ids: [usize; 2], a: &mut AppState, b: &mut AppState, shared: &mut Ball) -> Self {
        let window = shared.window;
        let area = shared.area;
        *shared = std::mem::take(&mut a.solo.ball);
        shared.window = window;
        shared.area = area;
        let sign = if shared.x < a.x { -1. } else { 1. };
        let first_x =
            (shared.x + shared.vx * 0.3 - sign * 47. * a.logical_scale()).clamp(a.min_x(), a.max_x());
        let side = if first_x + sign * 300. > a.max_x() || first_x + sign * 300. < a.min_x() {
            -sign
        } else {
            sign
        };
        let y = (shared.y + shared.vy * 0.3).clamp(a.min_y(), a.ground_y());
        let dest_y =
            (y + if y > a.height * 0.56 { -150. } else { 150. }).clamp(a.min_y(), a.ground_y());
        let mut r = Self::start(ids, a, b);
        a.target_x = first_x;
        a.target_y = y;
        a.facing = side;
        b.target_x = (first_x + side * 295.).clamp(b.min_x(), b.max_x());
        b.target_y = dest_y;
        b.facing = -side;
        r.near = y.max(dest_y);
        r.far = y.min(dest_y);
        r.joining = true;
        r
    }
}
