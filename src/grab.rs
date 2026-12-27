use super::*;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

#[derive(Default)]
pub struct Grab {
    pub neighbour: Option<usize>,
    pub falling: bool,
    pub landed: bool,
    pub release: (f64, f64),
    pub squash: f64,
    pub recoil: f64,
    floor: f64,
    speed: f64,
    bounced: bool,
    pub down: bool,
    pub held: bool,
    pub amount: f64,
    pub sway: f64,
    pub origin: (f64, f64),
    pub start: (f64, f64),
    pub(super) pointer: (f64, f64),
    offset: (f64, f64),
    last_x: f64,
    socket: Option<PathBuf>,
    elapsed: f64,
}

// GTK reports motion relative to a moving layer surface. Ask Hyprland for
// absolute coordinates only during a grab, with GTK coordinates as fallback.
pub(super) fn socket() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("hypr");
    if let Some(id) = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE") {
        return Some(dir.join(id).join(".socket.sock"));
    }
    let mut list = fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path().join(".socket.sock"))
        .filter(|x| x.exists());
    let first = list.next()?;
    list.next().is_none().then_some(first)
}
fn cursor(path: &PathBuf) -> Option<(f64, f64)> {
    let mut s = UnixStream::connect(path).ok()?;
    s.set_read_timeout(Some(Duration::from_millis(7))).ok()?;
    s.write_all(b"/cursorpos").ok()?;
    let mut reply = [0; 64];
    let n = s.read(&mut reply).ok()?;
    let (x, y) = std::str::from_utf8(&reply[..n]).ok()?.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}
impl AppState {
    fn grab_motion(&mut self, dx: f64, dy: f64) {
        if !self.grab.down || !self.cfg.drag {
            return;
        }
        if !self.grab.held && dx.hypot(dy) < 5. && self.grab.elapsed < 0.28 {
            return;
        }
        if !self.grab.held {
            self.grab.held = true;
            self.music = Music::Off;
            self.state = State::Sit;
            self.reaction = 0.;
            self.greeting = false;
            self.znotes.clear();
            self.sparks.clear();
            self.blink_amt = 0.;
            self.crossing = false;
            self.cuddle = 0.;
            self.vx = 0.;
            self.vy = 0.;
        }
        if self.grab.socket.is_none() {
            self.grab.pointer = (
                self.win_origin_x() + self.grab.start.0 + dx,
                self.win_origin_y() + self.grab.start.1 + dy,
            );
        }
    }
    pub fn grab_step(&mut self, dt: f64) -> bool {
        if self.grab.down {
            self.grab.elapsed += dt;
            if !self.grab.held && self.grab.elapsed >= 0.28 {
                self.grab_motion(0., 0.);
            }
            if self.grab.held {
                if let Some((x, y)) = self.grab.socket.as_ref().and_then(cursor) {
                    self.follow_pointer(x, y);
                }
                let (x, y) = self.grab.pointer;
                let sc = self.logical_scale();
                let global_x = x + self.grab.origin.0;
                let movement = (global_x - self.grab.last_x) / sc;
                self.grab.last_x = global_x;
                self.grab.sway =
                    (self.grab.sway * (-dt * 8.).exp() - movement * 0.36).clamp(-23., 23.);
                self.grab.amount = (self.grab.amount + dt * 7.).min(1.);
                let k = self.grab.amount;
                let blend = k * k * (3. - 2. * k);
                let yaw = if self.yaw.cos() >= 0. {
                    0.64
                } else {
                    PI - 0.64
                };
                let delta = yaw - self.yaw;
                self.yaw += delta.sin().atan2(delta.cos()) * (1. - (-dt * 17.).exp());
                self.tail_yaw = self.yaw;
                self.x = x + lerp(self.grab.offset.0, 16. * sc * self.yaw.cos(), blend);
                self.y = y + lerp(
                    self.grab.offset.1,
                    (117.6 + 3.2 * self.yaw.sin()) * sc,
                    blend,
                );
                let margin = (24. * sc).min(self.width / 2.);
                self.x = self.x.clamp(margin, self.width - margin);
                self.y = self
                    .y
                    .clamp((108. * sc).min(self.ground_y()), self.ground_y());
                self.run_blend *= 1. - blend;
                self.sit_blend *= 1. - blend;
                self.sleep_blend *= 1. - blend;
            }
            return true;
        }
        self.grab.amount = (self.grab.amount - 4. * dt).max(0.);
        self.grab.sway *= (-dt * 9.).exp();
        self.grab.squash = (self.grab.squash - 5. * dt).max(0.);
        if self.grab.recoil > 0. {
            self.grab.recoil -= dt;
            self.x += (self.target_x - self.x) * (dt * 9.).min(1.);
            self.y += (self.target_y - self.y) * (dt * 9.).min(1.);
        }
        if self.grab.falling {
            self.x += (self.target_x - self.x) * (1. - (-dt * 12.).exp());
            self.grab.speed += 1420. * self.logical_scale() * dt;
            self.y += self.grab.speed * dt;
            if self.y >= self.grab.floor {
                self.y = self.grab.floor;
                if self.grab.bounced {
                    self.grab.falling = false;
                    self.grab.landed = true;
                    self.grab.squash = 0.45;
                } else {
                    self.grab.speed *= -0.35;
                    self.grab.bounced = true;
                    self.grab.squash = 1.;
                }
            }
            return true;
        }
        false
    }
    pub fn drop_pet(&mut self) {
        self.grab.down = false;
        if self.grab.held {
            self.grab.held = false;
            self.grab.falling = true;
            self.grab.release = self.grab.pointer;
            self.grab.floor = (self.y + 68. * self.logical_scale()).min(self.ground_y());
            self.grab.speed = 0.;
            self.grab.bounced = false;
            self.state = State::Sit;
            self.state_timer = 2.5;
            self.target_x = self.x.clamp(self.min_x(), self.max_x());
            self.target_y = self.grab.floor;
            self.vx = 0.;
            self.vy = 0.;
        }
    }
}
unsafe extern "C" fn begin(_: Gpointer, x: f64, y: f64, data: Gpointer) {
    let mut st = (*(data as *const RefCell<AppState>)).borrow_mut();
    let pointer = (st.win_origin_x() + x, st.win_origin_y() + y);
    st.grab = Grab {
        pointer,
        offset: (st.x - pointer.0, st.y - pointer.1),
        last_x: pointer.0 + st.grab.origin.0,
        down: true,
        start: (x, y),
        origin: st.grab.origin,
        socket: socket(),
        ..Default::default()
    };
}
unsafe extern "C" fn motion(_: Gpointer, x: f64, y: f64, data: Gpointer) {
    let mut st = (*(data as *const RefCell<AppState>)).borrow_mut();
    st.grab_motion(x, y);
}
unsafe extern "C" fn end(_: Gpointer, x: f64, y: f64, data: Gpointer) {
    let click = {
        let mut st = (*(data as *const RefCell<AppState>)).borrow_mut();
        if !st.grab.down {
            return;
        }
        st.grab_motion(x, y);
        let click = !st.grab.held;
        if !click {
            st.grab_step(0.);
        }
        st.drop_pet();
        click
    };
    if click {
        pressed(ptr::null_mut(), 1, x, y, data);
    }
}
unsafe extern "C" fn cancel(_: Gpointer, _: Gpointer, data: Gpointer) {
    let mut st = (*(data as *const RefCell<AppState>)).borrow_mut();
    st.drop_pet();
}
pub unsafe fn connect(area: *mut GtkWidget, data: Gpointer) {
    let gesture = gtk_gesture_drag_new();
    type Drag = unsafe extern "C" fn(Gpointer, f64, f64, Gpointer);
    for (sig, handler) in [
        (c"drag-begin", begin as Drag),
        (c"drag-update", motion as Drag),
        (c"drag-end", end as Drag),
    ] {
        g_signal_connect_data(
            gesture,
            sig.as_ptr(),
            std::mem::transmute::<Drag, GCallback>(handler),
            data,
            None,
            0,
        );
    }
    g_signal_connect_data(
        gesture,
        c"cancel".as_ptr(),
        std::mem::transmute(cancel as unsafe extern "C" fn(Gpointer, Gpointer, Gpointer)),
        data,
        None,
        0,
    );
    gtk_widget_add_controller(area, gesture);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_and_release() {
        let pet = RefCell::new(AppState::new(ptr::null_mut()));
        let data = ptr::from_ref(&pet) as Gpointer;
        pet.borrow_mut().cfg.drag = true;
        unsafe {
            begin(ptr::null_mut(), 180., 125., data);
        }
        pet.borrow_mut().grab.socket = None;
        unsafe {
            motion(ptr::null_mut(), 180., -150., data);
        }
        let (x, y) = {
            let mut p = pet.borrow_mut();
            p.grab_step(0.15);
            assert!(p.grab.held && p.grab.amount == 1.);
            (p.x, p.y)
        };
        let (dx, dy) = {
            let p = pet.borrow();
            (
                p.grab.pointer.0 - p.win_origin_x() - 180.,
                p.grab.pointer.1 - p.win_origin_y() - 125.,
            )
        };
        unsafe {
            end(ptr::null_mut(), dx, dy, data);
        }
        let p = pet.borrow();
        assert!(!p.grab.held && !p.grab.down && p.reaction == 0.);
        assert!((p.x - x).abs() < 0.01 && (p.y - y).abs() < 0.01);
        assert!(p.state == State::Sit);
    }
    #[test]
    fn short_click() {
        let pet = RefCell::new(AppState::new(ptr::null_mut()));
        let data = ptr::from_ref(&pet) as Gpointer;
        unsafe {
            begin(ptr::null_mut(), 170., 116., data);
            end(ptr::null_mut(), 1., 0., data);
        }
        let p = pet.borrow();
        assert!(p.reaction > 0. && !p.grab.held && !p.grab.down);
    }
}

impl Grab {
    pub fn altitude(&self, y: f64) -> f64 {
        if self.falling {
            (self.floor - y).max(0.)
        } else {
            0.
        }
    }
}
