use super::*;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Screen {
    pub scale: f64,
    pub id: Gpointer,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
impl Screen {
    pub fn logical(self, pixels: f64) -> f64 {
        // Headless previews have no monitor.
        if self.scale > 0. { pixels / self.scale } else { pixels }
    }

    pub fn contains(self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}
#[derive(Clone, Copy, Default)]
pub struct View {
    pub screen: Screen,
    pub win: Gpointer,
    pub area: Gpointer,
    visible: bool,
    pub fade: f64,
    pub returning: bool,
    pub opacity: f64,
}

// GDK and Hyprland both use logical desktop coordinates, including fractional scaling.
pub unsafe fn refresh(pet: &'static RefCell<AppState>, app: Gpointer) {
    let list = gdk_display_get_monitors(gdk_display_get_default());
    let mut screens = Vec::new();
    for i in 0..g_list_model_get_n_items(list) {
        let id = g_list_model_get_item(list, i);
        if id.is_null() {
            continue;
        }
        let mut r = GdkRectangle::default();
        gdk_monitor_get_geometry(id, &mut r);
        if r.width > 0 && r.height > 0 {
            screens.push(Screen {
                scale: gdk_monitor_get_scale(id),
                id,
                x: r.x as f64,
                y: r.y as f64,
                w: r.width as f64,
                h: r.height as f64,
            });
        }
        g_object_unref(id);
    }
    if screens.is_empty() {
        return;
    }
    let mut views = std::mem::take(&mut pet.borrow_mut().views);
    views.retain(|v| {
        if screens.iter().any(|s| s.id == v.screen.id) {
            return true;
        }
        gtk_window_destroy(v.win);
        false
    });
    for s in screens {
        if let Some(v) = views.iter_mut().find(|v| v.screen.id == s.id) {
            v.screen = s
        } else {
            let (win, area) = create_view(app, pet, s.id);
            views.push(View {
                screen: s,
                win,
                area,
                visible: false,
                fade: 0.,
                returning: false,
                opacity: 1.,
            });
        }
    }
    let mut p = pet.borrow_mut();
    let dest = views
        .iter()
        .find(|v| v.screen.id == p.screen.id)
        .unwrap_or(&views[0])
        .screen;
    p.views = views;
    if dest != p.screen {
        p.screen = dest;
        p.width = dest.w;
        p.height = dest.h;
        p.grab.origin = (dest.x, dest.y);
        p.x = p.x.clamp(p.min_x(), p.max_x());
        p.y = p.y.clamp(p.min_y().min(p.ground_y()), p.ground_y());
        p.target_x = p.x;
        p.target_y = p.y;
        p.state = State::Sit;
        p.state_timer = 0.5;
        p.grab.falling = false;
        p.crossing = false;
    }
}

impl AppState {
    pub fn logical_scale(&self) -> f64 {
        self.screen.logical(self.cfg.scale)
    }

    pub fn follow_pointer(&mut self, x: f64, y: f64) {
        if let Some(dest) = self
            .views
            .iter()
            .map(|v| v.screen)
            .find(|s| s.contains(x, y))
        {
            self.switch_to(dest);
        }
        self.grab.pointer = (x - self.grab.origin.0, y - self.grab.origin.1);
    }
    fn switch_to(&mut self, dest: Screen) {
        if dest == self.screen {
            return;
        }
        let dx = self.screen.x - dest.x;
        let dy = self.screen.y - dest.y;
        self.x += dx;
        self.y += dy;
        self.target_x += dx;
        self.target_y += dy;
        self.screen = dest;
        self.grab.origin = (dest.x, dest.y);
        self.width = dest.w;
        self.height = dest.h;
        self.sparks.clear();
        self.znotes.clear();
    }
    // Choose a route through the shared part of an edge, never through a desktop gap.
    pub fn travel(&mut self) -> bool {
        let a = self.screen;
        let n = self.views.len();
        let start = self.rng.next_u32() as usize % n.max(1);
        for b in self
            .views
            .iter()
            .cycle()
            .skip(start)
            .take(n)
            .map(|v| v.screen)
            .filter(|s| s.id != a.id)
        {
            let lo = a.y.max(b.y) + self.min_y();
            let hi = (a.y + a.h).min(b.y + b.h) - 56. * self.logical_scale();
            let left = a.x.max(b.x) + self.min_x();
            let right = (a.x + a.w).min(b.x + b.w) - self.min_x();
            let (x, y) = if lo < hi && (a.x + a.w == b.x || b.x + b.w == a.x) {
                (
                    if a.x < b.x {
                        a.w + self.min_x() + 40.
                    } else {
                        -self.min_x() - 40.
                    },
                    (lo + hi) / 2. - a.y,
                )
            } else if left < right && (a.y + a.h == b.y || b.y + b.h == a.y) {
                (
                    (left + right) / 2. - a.x,
                    if a.y < b.y {
                        a.h + self.min_y() + 40.
                    } else {
                        -100.
                    },
                )
            } else {
                continue;
            };
            self.target_x = x;
            self.target_y = y;
            self.state = State::Run;
            self.state_timer = 30.;
            self.crossing = true;
            return true;
        }
        false
    }
    pub fn check_crossing(&mut self) {
        if self.state != State::Run {
            self.crossing = false
        }
        if self.crossing {
            let x = self.x + self.screen.x;
            let y = self.y + self.screen.y;
            if let Some(dest) = self
                .views
                .iter()
                .map(|v| v.screen)
                .find(|s| s.contains(x, y))
            {
                self.switch_to(dest);
            } else {
                // Stay on the edge until the path reaches the shared strip.
                self.x = self.x.clamp(0., self.width - 1.);
                self.y = self.y.clamp(0., self.height - 1.);
            }
        } else {
            self.x = self.x.clamp(self.min_x(), self.max_x());
        }
    }
}

// Keep the source surface alive during GTK's implicit pointer grab. Project the
// same pose into adjacent outputs so neither half disappears at a shared edge.
pub unsafe extern "C" fn frame(data: Gpointer) -> Gboolean {
    let pet = &*(data as *const RefCell<AppState>);
    let mut p = pet.borrow_mut();
    let now = g_get_monotonic_time();
    if p.cfg.index >= p.cfg.count {
        return 1;
    }
    let elapsed = now - p.last_frame_us;
    if !p.grab.down && !p.grab.falling && elapsed < 30000 {
        return 1;
    }
    p.last_frame_us = now;
    let leaving = p.views.iter().any(|v| v.screen == p.screen && v.fade > 0. && v.fade < 1.);
    if !leaving || p.grab.down || p.grab.falling {
        p.step((elapsed as f64 / 1_000_000.).clamp(0.001, 0.05));
    }
    let (x, y) = (p.screen.x + p.win_origin_x(), p.screen.y + p.win_origin_y());
    let (w, h) = (p.win_w(), p.win_h() + 210.);
    let down = p.grab.down;
    let pixels = p.cfg.scale;
    let overlay = p.cfg.layer_overlay;
    let active = p.screen;
    let mut updates = Vec::new();
    for v in &mut p.views {
        let s = v.screen;
        let sc = s.logical(pixels);
        let (mx, my) = (x - s.x, y - s.y);
        let cx = mx + w / 2.;
        let cy = my + (h - 210.) * 0.8;
        let intersects = cx + 136. * sc > 0.
            && cx - 136. * sc < s.w
            && cy + 30. * sc > 0.
            && cy - 154. * sc < s.h;
        let previous = v.fade;
        v.opacity = fullscreen::fade(s, &mut v.fade, elapsed as f64 / 1_000_000.);
        v.returning = v.fade < previous && v.fade > 0.;
        let visible = v.opacity > 0. && (active == s || intersects || (down && v.visible));
        if visible || v.visible {
            v.visible = visible;
            updates.push((*v, mx, my, intersects));
        }
    }
    drop(p);
    for (v, mx, my, intersects) in updates {
        if v.visible {
            gtk_layer_set_layer(
                v.win,
                if overlay {
                    GTK_LAYER_SHELL_LAYER_OVERLAY
                } else {
                    GTK_LAYER_SHELL_LAYER_BOTTOM
                },
            );
            if intersects {
                gtk_layer_set_margin(v.win, GTK_LAYER_SHELL_EDGE_LEFT, mx.round() as i32);
                gtk_layer_set_margin(v.win, GTK_LAYER_SHELL_EDGE_TOP, my.round() as i32);
            }
            gtk_widget_queue_draw(v.area);
        }
        gtk_widget_set_visible(v.win, v.visible as i32);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> AppState {
        let mut p = AppState::new(ptr::null_mut());
        let left = Screen {
            scale: 1.,
            id: ptr::dangling_mut::<u8>().cast(),
            x: 0.,
            y: 0.,
            w: 1920.,
            h: 1080.,
        };
        let right = Screen {
            scale: 1.5,
            id: ptr::null_mut(),
            x: 1920.,
            y: 0.,
            w: 1280.,
            h: 720.,
        };
        p.views = [left, right]
            .map(|screen| View {
                screen,
                ..Default::default()
            })
            .to_vec();
        p.screen = left;
        p.cfg.scale = 0.53;
        p.cfg.speed = 1.;
        p.initialized = true;
        p.next_play = 1000.;
        p
    }

    #[test]
    fn drag_across_scaled_displays_and_back() {
        let mut p = setup();
        p.grab.down = true;
        p.grab.held = true;
        p.grab.amount = 1.;
        p.yaw = 0.64;
        for (x, origin) in [(1900., 0.), (1950., 1920.), (2450., 1920.), (1740., 0.)] {
            p.follow_pointer(x, 300.);
            p.grab_step(0.016);
            assert_eq!(p.screen.x, origin);
            assert!((p.logical_scale() * p.screen.scale - 0.53).abs() < 1e-9);
            assert!((p.x + origin - x - 16. * p.logical_scale() * 0.64f64.cos()).abs() < 0.01);
        }
        p.drop_pet();
        for _ in 0..60 {
            p.grab_step(0.016);
        }
        assert!(!p.grab.down && p.grab.landed);
    }

    #[test]
    fn autonomous_crossing_preserves_position() {
        let mut p = setup();
        p.x = 1800.;
        p.y = 450.;
        assert!(p.travel());
        for _ in 0..80 {
            let old = p.x + p.screen.x;
            p.step(0.016);
            assert!((p.x + p.screen.x - old).abs() < 5.);
            if p.screen.x == 1920. {
                break;
            }
        }
        assert_eq!(p.width, 1280.);
        assert!(p.travel());
        assert!(p.target_x < 0.);
    }

    #[test]
    fn vertical_layout_and_disconnected_edges() {
        let mut p = setup();
        p.views[1].screen.x = 0.;
        p.views[1].screen.y = 1200.;
        assert!(!p.travel());
        p.views[1].screen.y = 1080.;
        assert!(p.travel());
        assert!(p.target_y > 1080.);
        p.follow_pointer(600., 1300.);
        assert_eq!(p.grab.pointer, (600., 220.));
    }
}
