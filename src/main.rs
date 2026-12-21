mod ball;
mod ffi;
mod grab;
mod group;
mod music;
mod social;
use music::Music;
mod paper;

use ffi::*;
use std::cell::RefCell;
use std::f64::consts::PI;
use std::ffi::{c_int, CString};
use std::fs;
use std::path::PathBuf;
use std::ptr;
use std::time::{SystemTime, UNIX_EPOCH};

// ---------- Small helpers ----------

#[derive(Clone, Copy)]
struct Rgba {
    r: f64,
    g: f64,
    b: f64,
    a: f64,
}

impl Rgba {
    const fn hex(hex: u32, a: f64) -> Self {
        Self {
            r: ((hex >> 16) & 0xff) as f64 / 255.0,
            g: ((hex >> 8) & 0xff) as f64 / 255.0,
            b: (hex & 0xff) as f64 / 255.0,
            a,
        }
    }

    fn with_a(self, a: f64) -> Self {
        Self { a, ..self }
    }
}

struct Palette {
    sparks: [Rgba; 4],
}

fn palette_rojo() -> Palette {
    Palette {
        sparks: [
            Rgba::hex(0xfff0e6, 0.85),
            Rgba::hex(0xffae8d, 0.82),
            Rgba::hex(0xff6b6b, 0.78),
            Rgba::hex(0xe63950, 0.74),
        ],
    }
}

fn palette_azul() -> Palette {
    Palette {
        sparks: [
            Rgba::hex(0xebfaff, 0.85),
            Rgba::hex(0x22e6ff, 0.82),
            Rgba::hex(0x38bdf8, 0.78),
            Rgba::hex(0xa855f7, 0.74),
        ],
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

struct Rng(u64);

impl Rng {
    fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 16) as u32
    }

    fn f64(&mut self) -> f64 {
        (self.next_u32() as f64) / (u32::MAX as f64)
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f64()
    }
}

// ---------- Tiny zero-dependency JSON field readers ----------

fn json_str(src: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let pos = src.find(&pat)?;
    let rest = &src[pos + pat.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let after = after.strip_prefix('"')?;
    let end = after.find('"')?;
    Some(after[..end].to_string())
}

fn json_f64(src: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{key}\"");
    let pos = src.find(&pat)?;
    let rest = &src[pos + pat.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let end = after
        .find(|c: char| !matches!(c, '0'..='9' | '.' | '-' | '+' | 'e' | 'E'))
        .unwrap_or(after.len());
    after[..end].parse::<f64>().ok()
}

fn json_bool(src: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{key}\"");
    let pos = src.find(&pat)?;
    let rest = &src[pos + pat.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if after.starts_with("true") {
        Some(true)
    } else if after.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

// ---------- Config ----------

struct Config {
    count: usize,
    music: bool,
    music_mode: Music,
    drag: bool,
    index: usize,
    december: bool,
    theme_mode: String,
    fondo_theme: String,
    scale: f64,
    speed: f64,
    layer_overlay: bool,
    opacity: f64,
    show_sparkles: bool,
    roam_full_screen: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            count: 1,
            music: false,
            music_mode: Music::Off,
            drag: true,
            index: 0,
            theme_mode: "auto".into(),
            december: false,
            fondo_theme: "rojo".into(),
            scale: 0.68,
            speed: 1.0,
            layer_overlay: false,
            opacity: 0.96,
            show_sparkles: true,
            roam_full_screen: true,
        }
    }
}

impl Config {
    fn active_theme(&self) -> &str {
        match self.theme_mode.as_str() {
            "winter" => "winter",
            "rojo" | "otoñal" | "otonal" => "otoñal",
            "azul" => "azul",
            _ if self.december => "winter",
            _ if self.fondo_theme == "azul" => "azul",
            _ => "otoñal",
        }
    }

    fn reload_from_disk(&mut self) {
        unsafe {
            let now = g_date_time_new_now_local();
            if !now.is_null() {
                self.december = g_date_time_get_month(now) == 12;
                g_date_time_unref(now);
            }
        }
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let cfg_path = PathBuf::from(&home).join(".config/zorrito/config.json");
        if let Ok(s) = fs::read_to_string(cfg_path) {
            self.count = json_f64(&s, "count").unwrap_or(1.).clamp(1., 4.) as usize;

            self.music_mode = match json_str(&s, "music_mode").as_deref() {
                Some("listen") => Music::Listen,
                Some("duo") => Music::Duo,
                Some("solo") => Music::Solo,
                _ => Music::Off,
            };
            self.drag = json_bool(&s, "drag").unwrap_or(true);
            self.music = json_bool(&s, "music").unwrap_or(false);
            if let Some(v) =
                json_str(&s, &format!("theme_{}", self.index + 1)).or_else(|| json_str(&s, "theme"))
            {
                self.theme_mode = v;
            }
            if let Some(v) = json_f64(&s, "scale") {
                self.scale = v.clamp(0.35, 2.2);
            }
            if let Some(v) = json_f64(&s, "speed") {
                self.speed = v.clamp(0.3, 2.5);
            }
            if let Some(v) = json_str(&s, "layer") {
                self.layer_overlay = v == "overlay";
            }
            if let Some(v) = json_f64(&s, "opacity") {
                self.opacity = v.clamp(0.2, 1.0);
            }
            if let Some(v) = json_bool(&s, "show_sparkles") {
                self.show_sparkles = v;
            }
            if let Some(v) = json_bool(&s, "roam_full_screen") {
                self.roam_full_screen = v;
            }
        }
        let fondo_path = PathBuf::from(&home).join(".config/fondo-vivo/config.json");
        if let Ok(s) = fs::read_to_string(fondo_path) {
            if let Some(v) = json_str(&s, "theme") {
                self.fondo_theme = v;
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Spark {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    r: f64,
    life: f64,
    max_life: f64,
    color: Rgba,
}

#[derive(Clone, Copy)]
struct ZNote {
    x: f64,
    y: f64,
    life: f64,
    phase: f64,
    big: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Pass,
    Music,
    Meet,
    Play,
    Walk,
    Run,
    Leap,
    Sit,
    Sleep,
}

const ANGRY: usize = 4;
struct AppState {
    solo: ball::Solo,
    cuddle: f64,
    grab: grab::Grab,
    cfg: Config,
    paper: RefCell<paper::Paper>,
    rng: Rng,

    width: f64,
    height: f64,
    last_frame_us: i64,
    cfg_timer: f64,
    window: *mut GtkWindow,
    reaction: f64,
    mood: usize,
    current_layer_overlay: bool,

    // Fox world kinematics
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    target_x: f64,
    target_y: f64,
    facing: f64,
    visual_facing: f64,
    state: State,
    music: Music,
    tap: f64,
    watch: f64,
    tempo: f64,
    greeting: bool,
    snow: bool,
    next_play: f64,
    state_timer: f64,

    leap_sx: f64,
    leap_sy: f64,
    leap_t: f64,
    leap_dur: f64,
    leap_arc: f64,

    // Continuous smooth pose blending
    t: f64,
    gait_phase: f64,
    breath_phase: f64,
    sit_blend: f64,
    sleep_blend: f64,
    run_blend: f64,
    blink_timer: f64,
    blink_amt: f64,
    ear_timer: f64,
    ear_twitch: f64,

    yaw: f64,
    tail_yaw: f64,
    initialized: bool,
    // Soft watercolor drop particles + sleep Zzz
    sparks: Vec<Spark>,
    spark_accum: f64,
    znotes: Vec<ZNote>,
    z_accum: f64,
}

impl AppState {
    fn new(window: *mut GtkWindow) -> Self {
        let mut cfg = Config::default();
        cfg.reload_from_disk();
        let layer_overlay = cfg.layer_overlay;
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e37_79b9_7f4a_7c15)
            | 1;
        Self {
            cfg,
            grab: grab::Grab::default(),
            solo: ball::Solo::default(),
            cuddle: 0.,
            paper: RefCell::new(paper::Paper::new(1.25)),
            rng: Rng(seed),
            width: 1920.0,
            height: 1080.0,
            last_frame_us: 0,
            cfg_timer: 0.0,
            window,
            reaction: 0.,
            mood: 3,
            current_layer_overlay: layer_overlay,

            x: 360.0,
            y: 980.0,
            vx: 0.0,
            vy: 0.0,
            target_x: 1180.0,
            target_y: 980.0,
            facing: 1.0,
            visual_facing: 1.0,
            state: State::Run,
            music: Music::Off,
            tap: 0.,
            watch: 0.,
            tempo: 1.,
            greeting: false,
            snow: false,
            next_play: 5.,
            state_timer: 3.8,

            leap_sx: 360.0,
            leap_sy: 980.0,
            leap_t: 0.0,
            leap_dur: 1.2,
            leap_arc: 90.0,

            t: 0.0,
            gait_phase: 0.0,
            breath_phase: 0.0,
            sit_blend: 0.0,
            sleep_blend: 0.0,
            run_blend: 1.0,
            blink_timer: 2.5,
            blink_amt: 0.0,
            ear_timer: 3.4,
            ear_twitch: 0.0,

            yaw: 0.,
            tail_yaw: 0.,
            initialized: false,
            sparks: Vec::with_capacity(40),
            spark_accum: 0.0,
            znotes: Vec::with_capacity(8),
            z_accum: 0.0,
        }
    }

    fn ground_y(&self) -> f64 {
        (self.height - 56.0 * self.cfg.scale).max(160.0)
    }

    fn min_x(&self) -> f64 {
        130.0 * self.cfg.scale
    }

    fn max_x(&self) -> f64 {
        (self.width - 130.0 * self.cfg.scale).max(self.min_x() + 80.0)
    }

    fn min_y(&self) -> f64 {
        (140.0 * self.cfg.scale).max(120.0)
    }

    fn win_w(&self) -> f64 {
        360.0 * self.cfg.scale.max(1.)
    }

    fn jump_height(&self) -> f64 {
        if self.state != State::Leap {
            return 0.;
        }
        let p = self.leap_t.clamp(0., 1.);
        let floor = lerp(self.leap_sy, self.target_y, p);
        (4. * p * (1. - p) * self.leap_arc).min((floor - self.min_y()).max(0.))
    }

    fn win_h(&self) -> f64 {
        220.0 * self.cfg.scale.max(1.)
    }

    fn win_origin_x(&self) -> f64 {
        self.x - self.win_w() * 0.5
    }

    fn win_origin_y(&self) -> f64 {
        self.y - self.win_h() * 0.80
    }

    fn current_palette(&self) -> Palette {
        if matches!(self.cfg.active_theme(), "azul" | "winter") {
            palette_azul()
        } else {
            palette_rojo()
        }
    }

    fn random_x(&mut self) -> f64 {
        let lo = self.min_x();
        let hi = self.max_x();
        self.rng.range(lo, hi)
    }

    fn start_leap(&mut self, tx: f64, ty: f64) {
        self.state = State::Leap;
        self.leap_sx = self.x;
        self.leap_sy = self.y;
        let dx = tx - self.x;
        let dy = ty - self.y;
        let scale = self.cfg.scale;
        let limit = (self.rng.range(140., 215.) * scale).min(180.);
        let fraction = (limit / dx.hypot(dy).max(1.)).min(1.);
        self.target_x = self.x + dx * fraction;
        self.target_y = self.y + dy * fraction;
        let dist = (dx * fraction).hypot(dy * fraction);
        let speed = (175. * self.cfg.speed).clamp(110., 205.);
        self.leap_dur = (dist / speed).max(0.52);
        self.leap_arc = (dist * 0.24 + 7. * scale).min(46.);
        // Turn and crouch before takeoff. Only the interval 0..1 is airborne.
        self.leap_t = -0.36 / self.leap_dur;
        self.facing = if tx >= self.x { 1.0 } else { -1.0 };
        self.state_timer = self.leap_dur + 0.54;
    }

    fn play(&mut self) {
        self.state = State::Play;
        self.state_timer = self.rng.range(8., 12.);
        self.snow = self.cfg.december && !self.snow;
        self.next_play = self.t + self.rng.range(24., 42.);
        self.facing = if self.x < self.width * 0.5 { 1. } else { -1. };
        self.solo = ball::Solo::new(
            self.x + 44. * self.cfg.scale * self.facing,
            self.y,
            self.cfg.scale,
            self.snow,
        );
    }
    fn pick_next_state(&mut self) {
        if self.t >= self.next_play {
            self.play();
            return;
        }
        let gy = self.ground_y();
        let r = self.rng.f64();
        let dist_ground = (self.y - gy).abs();

        if dist_ground > 25.0 && r < 0.16 {
            let tx = self.random_x();
            self.start_leap(tx, gy);
            return;
        }

        if r < 0.34 {
            self.state = State::Walk;
            self.target_x = self.random_x();
            self.target_y = if self.cfg.roam_full_screen && self.rng.f64() < 0.75 {
                self.rng.range(self.min_y(), gy)
            } else {
                gy
            };
            self.state_timer = self.rng.range(3.0, 6.8);
        } else if r < 0.62 {
            self.state = State::Run;
            let mut tx = self.random_x();
            if (tx - self.x).abs() < 260.0 {
                tx = if self.x < self.width * 0.5 {
                    self.rng.range(self.width * 0.60, self.max_x())
                } else {
                    self.rng.range(self.min_x(), self.width * 0.36)
                };
            }
            self.target_x = tx;
            self.target_y = if self.cfg.roam_full_screen && self.rng.f64() < 0.75 {
                self.rng.range(self.min_y(), gy)
            } else {
                gy
            };
            self.state_timer = self.rng.range(2.6, 5.2);
        } else if self.cfg.roam_full_screen && r < 0.78 {
            let tx = self.random_x();
            let ty = if self.rng.f64() < 0.45 {
                gy
            } else {
                self.rng
                    .range(self.min_y(), (gy - 70.0).max(self.min_y() + 10.0))
            };
            self.start_leap(tx, ty);
        } else if r < 0.90 {
            self.state = State::Sit;
            self.state_timer = self.rng.range(3.8, 7.6);
        } else {
            self.state = State::Sleep;
            self.state_timer = self.rng.range(6.5, 13.0);
        }
    }

    fn spawn_spark(&mut self, x: f64, y: f64, vx: f64, vy: f64, r: f64) {
        if !self.cfg.show_sparkles || self.sparks.len() >= 38 {
            return;
        }
        let pal = self.current_palette();
        let idx = (self.rng.next_u32() as usize) % pal.sparks.len();
        let max_life = self.rng.range(0.55, 1.15);
        self.sparks.push(Spark {
            x,
            y,
            vx,
            vy,
            r,
            life: 1.0,
            max_life,
            color: pal.sparks[idx],
        });
    }

    fn feel(&self) -> f64 {
        (self.reaction * 4.)
            .min((1.6 - self.reaction) * 5.)
            .clamp(0., 1.)
    }
    fn step(&mut self, dt: f64) {
        self.t += dt;
        self.tap = (self.tap - dt * 4.).max(0.);
        self.cfg_timer += dt;
        if self.cfg_timer >= 1.0 {
            self.cfg_timer = 0.0;
            let old_scale = self.cfg.scale;
            self.cfg.reload_from_disk();
            if old_scale != self.cfg.scale && self.state != State::Leap {
                self.y = self.y.clamp(self.min_y(), self.ground_y());
                self.target_y = self.target_y.clamp(self.min_y(), self.ground_y());
            }
            if self.cfg.layer_overlay != self.current_layer_overlay {
                self.current_layer_overlay = self.cfg.layer_overlay;
                unsafe {
                    gtk_layer_set_layer(
                        self.window,
                        if self.current_layer_overlay {
                            GTK_LAYER_SHELL_LAYER_OVERLAY
                        } else {
                            GTK_LAYER_SHELL_LAYER_BOTTOM
                        },
                    );
                }
            }
        }

        let gy = self.ground_y();
        let sc = self.cfg.scale;
        if self.state != State::Sleep {
            self.cuddle = 0.;
        }
        if self.grab_step(dt) {
            return;
        }
        let old_x = self.x;
        let old_y = self.y;

        if !self.initialized {
            self.y = gy;
            self.target_y = gy;
            self.initialized = true;
        }

        self.reaction = (self.reaction - dt).max(0.);
        if self.reaction > 0. {
            self.breath_phase += dt * 5.;
            let diff = if self.greeting {
                if self.facing > 0. {
                    0.25
                } else {
                    PI - 0.25
                }
            } else {
                PI * 0.5
            } - self.yaw;
            self.yaw += diff.sin().atan2(diff.cos()) * (dt * 9.).min(1.);
            self.tail_yaw = self.yaw;
            self.blink_amt = 0.;
            self.run_blend *= 1. - dt * 7.;
            self.sleep_blend *= 1. - dt * 7.;
            self.sit_blend += (1. - self.sit_blend) * dt * 7.;
            return;
        }
        self.greeting = false;
        // Smooth continuous pose blending
        let sit_tgt = if self.music == Music::Listen || self.state == State::Sit {
            1.0
        } else {
            0.0
        };
        let slp_tgt = if self.state == State::Sleep { 1.0 } else { 0.0 };
        let run_tgt = if matches!(self.state, State::Run | State::Leap | State::Meet) {
            1.0
        } else {
            0.0
        };
        let blend_k = (dt * 6.5).min(1.0);
        self.sit_blend += (sit_tgt - self.sit_blend) * blend_k;
        self.sleep_blend += (slp_tgt - self.sleep_blend) * (dt * 4.8).min(1.0);
        self.run_blend += (run_tgt - self.run_blend) * blend_k;

        self.breath_phase += dt * lerp(2.8, 1.7, self.sleep_blend);

        // Smooth blink & ear twitch
        self.blink_timer -= dt;
        if self.blink_timer <= 0.0 {
            self.blink_timer = self.rng.range(2.6, 6.2);
        }
        self.blink_amt = if self.blink_timer < 0.17 {
            ((self.blink_timer / 0.17) * PI).sin()
        } else {
            0.0
        };

        self.ear_timer -= dt;
        if self.ear_timer <= 0.0 {
            self.ear_timer = self.rng.range(3.0, 7.5);
        }
        self.ear_twitch = if self.ear_timer < 0.28 {
            ((self.ear_timer / 0.28) * PI * 2.0).sin() * 0.36
        } else {
            0.0
        };

        // State movement
        self.state_timer -= dt;
        match self.state {
            State::Music => self.move_to_music(dt),
            State::Meet | State::Pass => {
                self.target_x = self.target_x.clamp(self.min_x(), self.max_x());
                let dx = self.target_x - self.x;
                let dy = self.target_y - self.y;
                let d = dx.hypot(dy);
                if d > 0.1 {
                    let step = (185. * self.cfg.speed * dt).min(d);
                    self.x += dx * step / d;
                    self.y += dy * step / d;
                    self.gait_phase += step * PI / (50. * sc);
                }
                if self.state_timer <= 0. {
                    self.pick_next_state();
                }
            }
            State::Walk => {
                let dx = self.target_x - self.x;
                let dy = self.target_y - self.y;
                let dist = dx.hypot(dy);
                if dist < 16.0 || self.state_timer <= 0.0 {
                    self.pick_next_state();
                } else {
                    self.facing = dx.signum();
                    // Shorter screen strides when moving toward or away from the viewer.
                    let depth_factor = (dx / dist).hypot(0.48 * dy / dist);
                    let step = (88. * self.cfg.speed * dt * depth_factor).min(dist);
                    self.x += step * dx / dist;
                    self.y += step * dy / dist;
                    self.gait_phase += step * PI / (2. * 16. * sc * depth_factor);
                }
            }
            State::Run => {
                let dx = self.target_x - self.x;
                let dy = self.target_y - self.y;
                let dist = dx.hypot(dy);
                if dist < 24.0 || self.state_timer <= 0.0 {
                    self.pick_next_state();
                } else {
                    self.facing = dx.signum();
                    // Shorter screen strides when moving toward or away from the viewer.
                    let depth_factor = (dx / dist).hypot(0.48 * dy / dist);
                    let step = (245. * self.cfg.speed * dt * depth_factor).min(dist);
                    self.x += step * dx / dist;
                    self.y += step * dy / dist;
                    self.gait_phase += step * PI / (2. * 25. * sc * depth_factor);

                    self.spark_accum += dt;
                    if self.spark_accum >= 0.042 {
                        self.spark_accum = 0.0;
                        let tail_tip = paper::tip(self);
                        let sx = tail_tip.0 + self.rng.range(-8.0, 8.0) * sc;
                        let sy = tail_tip.1 + self.rng.range(-8.0, 8.0) * sc;
                        let svx = -self.facing * self.rng.range(18.0, 48.0);
                        let svy = self.rng.range(-26.0, 4.0);
                        let sr = self.rng.range(2.8, 6.2) * sc;
                        self.spawn_spark(sx, sy, svx, svy, sr);
                    }
                }
            }
            State::Leap => {
                self.leap_t += dt / self.leap_dur;
                let p = self.leap_t.clamp(0.0, 1.0);
                self.x = lerp(self.leap_sx, self.target_x, p);
                let by = lerp(self.leap_sy, self.target_y, p);
                self.y = by - self.jump_height();
                // Hold the stride during flight. The legs extend with the arc.

                self.spark_accum += dt;
                if self.spark_accum >= 0.032 {
                    self.spark_accum = 0.0;
                    let tail_tip = paper::tip(self);
                    let sx = tail_tip.0 + self.rng.range(-7.0, 7.0) * sc;
                    let sy = tail_tip.1 + self.rng.range(-7.0, 7.0) * sc;
                    let svx = -self.facing * self.rng.range(12.0, 32.0);
                    let svy = self.rng.range(-12.0, 16.0);
                    let sr = self.rng.range(3.0, 7.0) * sc;
                    self.spawn_spark(sx, sy, svx, svy, sr);
                }

                if self.leap_t >= 1.0 + 0.18 / self.leap_dur {
                    self.y = self.target_y;
                    self.state = State::Sit;
                    self.state_timer = 0.65;
                }
            }
            State::Play => {
                self.chase(dt);
                if self.state_timer <= 0. {
                    self.pick_next_state();
                }
            }
            State::Sit => {
                if self.state_timer <= 0.0 {
                    self.pick_next_state();
                }
            }
            State::Sleep => {
                if self.cuddle > 0. {
                    self.cuddle += dt;
                    let follow = (dt * 5.).min(1.);
                    self.x += (self.target_x - self.x) * follow;
                    self.y += (self.target_y - self.y) * follow;
                }
                self.z_accum += dt;
                if self.z_accum >= 1.25 && self.znotes.len() < 6 {
                    self.z_accum = 0.0;
                    let zx = self.x + self.visual_facing * 24.0 * sc;
                    let zy = self.y - 40.0 * sc;
                    let ph = self.rng.range(0.0, PI * 2.0);
                    let big = self.rng.f64() < 0.45;
                    self.znotes.push(ZNote {
                        x: zx,
                        y: zy,
                        life: 1.0,
                        phase: ph,
                        big,
                    });
                }
                if self.state_timer <= 0.0 {
                    self.pick_next_state();
                }
            }
        }

        self.x = self.x.clamp(self.min_x(), self.max_x());
        self.vx = (self.x - old_x) / dt.max(0.001);
        self.vy = (self.y - old_y) / dt.max(0.001);
        // Yaw follows the travel direction. Take the shortest arc, even across ±pi.
        let goal = match self.state {
            State::Music => self.music_yaw(),
            State::Play => {
                if self.facing > 0. {
                    0.32
                } else {
                    PI - 0.32
                }
            }
            State::Pass if self.vx.hypot(self.vy) < 1. => {
                if self.facing > 0. {
                    0.26
                } else {
                    PI - 0.26
                }
            }
            State::Meet if self.vx.hypot(self.vy) < 1. => {
                if self.facing > 0. {
                    0.
                } else {
                    PI
                }
            }
            State::Sit => PI * 0.5 + 0.65 * (self.t * 0.84).sin(),
            State::Sleep if self.cuddle > 0. => {
                if self.facing > 0. {
                    0.75
                } else {
                    PI - 0.75
                }
            }
            State::Sleep => 0.74,
            State::Leap => (self.target_y - self.leap_sy).atan2(self.target_x - self.leap_sx),
            _ => self.vy.atan2(self.vx),
        };
        let angle = |a: f64| a.sin().atan2(a.cos());
        let delta = angle(goal - self.yaw);
        let turn = if self.state == State::Leap && self.leap_t < 0. {
            9.
        } else {
            5.
        };
        self.yaw += delta.clamp(-turn * dt, turn * dt);
        self.tail_yaw += angle(self.yaw - self.tail_yaw) * (dt * 6.).min(1.);
        self.visual_facing = self.yaw.cos();

        // Update watercolor droplets
        let mut i = 0;
        while i < self.sparks.len() {
            let sp = &mut self.sparks[i];
            sp.x += sp.vx * dt;
            sp.y += sp.vy * dt;
            sp.vy += 8.0 * dt;
            sp.life -= dt / sp.max_life;
            if sp.life <= 0.0 {
                self.sparks.swap_remove(i);
            } else {
                i += 1;
            }
        }

        // Update Zzz
        let mut j = 0;
        while j < self.znotes.len() {
            let z = &mut self.znotes[j];
            z.phase += dt * 2.8;
            z.x += z.phase.sin() * 14.0 * dt;
            z.y -= 26.0 * dt;
            z.life -= dt * 0.42;
            if z.life <= 0.0 {
                self.znotes.swap_remove(j);
            } else {
                j += 1;
            }
        }
    }
}

// ---------- Watercolor Drawing Primitives ----------

unsafe fn wc_radial_bloom(cr: *mut CairoT, cx: f64, cy: f64, r: f64, color: Rgba) {
    let g = cairo_pattern_create_radial(cx, cy, 0.0, cx, cy, r);
    cairo_pattern_add_color_stop_rgba(g, 0.0, color.r, color.g, color.b, color.a);
    cairo_pattern_add_color_stop_rgba(g, 0.58, color.r, color.g, color.b, color.a * 0.42);
    cairo_pattern_add_color_stop_rgba(g, 1.0, color.r, color.g, color.b, 0.0);
    cairo_set_source(cr, g);
    cairo_new_path(cr);
    cairo_arc(cr, cx, cy, r, 0.0, PI * 2.0);
    cairo_fill(cr);
    cairo_pattern_destroy(g);
}

unsafe fn draw_scene(cr: *mut CairoT, st: &AppState) {
    let sc = st.cfg.scale;

    // 2. Watercolor fox painted inside an offscreen group so granulation stays strictly inside the fur
    // (window itself is a tiny floating surface, so no full-screen texture bandwidth waste!)
    let ox = st.win_origin_x();
    let oy = st.win_origin_y();
    cairo_translate(cr, -ox, -oy);

    // 1. Soft watercolor pigment-drop trail particles (drawn in world coordinates)
    for sp in &st.sparks {
        let a = sp.life.clamp(0.0, 1.0) * 0.78;
        let r = sp.r * (0.55 + 0.55 * sp.life);
        wc_radial_bloom(cr, sp.x, sp.y, r * 1.9, sp.color.with_a(a * 0.42));
        wc_radial_bloom(cr, sp.x, sp.y, r, sp.color.with_a(a));
    }

    cairo_save(cr);
    cairo_push_group(cr);

    cairo_translate(cr, st.x, st.y);
    cairo_scale(cr, sc, sc);
    paper::paint(cr, st);

    cairo_pop_group_to_source(cr);
    cairo_paint_with_alpha(cr, st.cfg.opacity);
    cairo_restore(cr);

    // 3. Soft floating Zzz while sleeping
    if !st.znotes.is_empty() {
        let font = CString::new("Sans").unwrap();
        let zl = CString::new("z").unwrap();
        let zb = CString::new("Z").unwrap();
        cairo_save(cr);
        cairo_select_font_face(
            cr,
            font.as_ptr(),
            CAIRO_FONT_SLANT_NORMAL,
            CAIRO_FONT_WEIGHT_BOLD,
        );
        for z in &st.znotes {
            let a = (z.life * PI).sin().max(0.0) * 0.85;
            cairo_set_font_size(cr, (11.0 + (1.0 - z.life) * 8.0) * sc.max(0.65));
            cairo_set_source_rgba(cr, 1., 0.95, 0.85, a);
            cairo_move_to(cr, z.x, z.y);
            cairo_show_text(cr, if z.big { zb.as_ptr() } else { zl.as_ptr() });
        }
        cairo_restore(cr);
    }
}

// ---------- GTK4 Callbacks ----------

unsafe extern "C" fn update_region(widget: *mut GtkWidget, st: &mut AppState) {
    let native = gtk_widget_get_native(widget);
    if native.is_null() {
        return;
    }
    let surface = gtk_native_get_surface(native);
    if surface.is_null() {
        return;
    }
    let empty = cairo_region_create();
    st.paper.borrow().region(st, empty);
    gdk_surface_set_input_region(surface, empty);
    cairo_region_destroy(empty);
}

unsafe extern "C" fn on_draw(
    area: *mut GtkDrawingArea,
    cr: *mut CairoT,
    _width: c_int,
    _height: c_int,
    data: Gpointer,
) {
    let st_rc = &*(data as *const RefCell<AppState>);
    let mut st = st_rc.borrow_mut();
    draw_scene(cr, &st);
    update_region(area, &mut st);
}

unsafe extern "C" fn on_tick(
    widget: *mut GtkWidget,
    frame_clock: *mut GdkFrameClock,
    data: Gpointer,
) -> Gboolean {
    let st_rc = &*(data as *const RefCell<AppState>);
    let mut st = st_rc.borrow_mut();
    let now_us = gdk_frame_clock_get_frame_time(frame_clock);
    if st.last_frame_us != 0 && now_us - st.last_frame_us < 32000 {
        return 1;
    }
    let dt = if st.last_frame_us == 0 {
        1.0 / 60.0
    } else {
        ((now_us - st.last_frame_us) as f64 / 1_000_000.0).clamp(0.001, 0.05)
    };
    st.last_frame_us = now_us;
    st.step(dt);

    // Move the tiny floating layer-shell window smoothly across the desktop!
    let mx = st.win_origin_x().round() as c_int;
    let my = st.win_origin_y().round() as c_int;
    gtk_layer_set_margin(st.window, GTK_LAYER_SHELL_EDGE_LEFT, mx);
    gtk_layer_set_margin(st.window, GTK_LAYER_SHELL_EDGE_TOP, my);

    gtk_widget_queue_draw(widget);
    1 // G_SOURCE_CONTINUE
}

unsafe extern "C" fn on_map(widget: *mut GtkWidget, data: Gpointer) {
    let st_rc = &*(data as *const RefCell<AppState>);
    let mut st = st_rc.borrow_mut();
    update_region(widget, &mut st);
}

unsafe extern "C" fn pressed(_: Gpointer, _: i32, _: f64, _: f64, data: Gpointer) {
    let mut st = (*(data as *const RefCell<AppState>)).borrow_mut();
    st.greeting = false;
    if matches!(st.state, State::Pass | State::Play | State::Meet) {
        st.state = State::Sit;
        st.state_timer = 0.8;
    }
    if st.state != State::Music && (st.state == State::Sleep || st.sleep_blend > 0.55) {
        st.mood = ANGRY;
        st.state = State::Sit;
        st.state_timer = 1.2;
        st.z_accum = 0.;
    } else if st.mood == ANGRY {
        st.mood = 0;
    } else {
        st.mood = (st.mood + 1) % 4;
    }
    st.reaction = 1.6;
    st.znotes.clear();
    st.sparks.clear();
}
unsafe extern "C" fn on_activate(app: *mut GtkApplication, _data: Gpointer) {
    group::start(app);
}
unsafe fn create_pet(app: *mut GtkApplication, index: usize) -> &'static RefCell<AppState> {
    let css = gtk_css_provider_new();
    let css_str = CString::new("window, .background { background: transparent; }").unwrap();
    gtk_css_provider_load_from_string(css, css_str.as_ptr());

    let win = gtk_application_window_new(app);
    gtk_window_set_title(win, CString::new("Brew").unwrap().as_ptr());
    gtk_window_set_decorated(win, 0);

    let display = gtk_widget_get_display(win);
    gtk_style_context_add_provider_for_display(
        display,
        css,
        GTK_STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    g_object_unref(css);

    let state = Box::into_raw(Box::new(RefCell::new(AppState::new(win)))) as Gpointer;
    let (initial_overlay, win_w, win_h, init_mx, init_my) = {
        let mut st = (*((state) as *const RefCell<AppState>)).borrow_mut();
        // Query real monitor size via GDK
        let monitors = gdk_display_get_monitors(display);
        if !monitors.is_null() {
            let mon = g_list_model_get_item(monitors, 0);
            if !mon.is_null() {
                let mut geom = GdkRectangle::default();
                gdk_monitor_get_geometry(mon, &mut geom);
                if geom.width > 0 && geom.height > 0 {
                    st.grab.origin = (geom.x as f64, geom.y as f64);
                    st.width = geom.width as f64;
                    st.height = geom.height as f64;
                }
                g_object_unref(mon);
            }
        }
        st.x = (st.width * (0.2 + index as f64 * 0.2)).clamp(st.min_x(), st.max_x());
        st.cfg.index = index;
        st.cfg.reload_from_disk();
        st.t = st.rng.range(0., 45.);
        st.tempo = st.rng.range(0.82, 1.22);
        st.breath_phase = st.rng.range(0., 6.28);
        st.gait_phase = st.rng.range(0., 6.28);
        st.next_play = st.t + st.rng.range(12., 40.);
        st.target_x = st.random_x();
        st.state_timer = st.rng.range(2., 6.);
        if st.rng.f64() < 0.55 {
            st.state = State::Walk;
        }
        st.y = st.ground_y();
        st.target_y = st.y;
        (
            st.cfg.layer_overlay,
            st.win_w().round() as c_int,
            (st.win_h() + 210.).round() as c_int, // Leave room below Brew for the floor at maximum jump height.
            st.win_origin_x().round() as c_int,
            st.win_origin_y().round() as c_int,
        )
    };

    gtk_window_set_default_size(win, win_w, win_h);
    gtk_layer_init_for_window(win);
    let ns = CString::new("brew-fox").unwrap();
    gtk_layer_set_namespace(win, ns.as_ptr());
    gtk_layer_set_layer(
        win,
        if initial_overlay {
            GTK_LAYER_SHELL_LAYER_OVERLAY
        } else {
            GTK_LAYER_SHELL_LAYER_BOTTOM
        },
    );
    gtk_layer_set_exclusive_zone(win, -1);
    gtk_layer_set_keyboard_mode(win, GTK_LAYER_SHELL_KEYBOARD_MODE_NONE);
    gtk_layer_set_anchor(win, GTK_LAYER_SHELL_EDGE_LEFT, 1);
    gtk_layer_set_anchor(win, GTK_LAYER_SHELL_EDGE_TOP, 1);
    gtk_layer_set_margin(win, GTK_LAYER_SHELL_EDGE_LEFT, init_mx);
    gtk_layer_set_margin(win, GTK_LAYER_SHELL_EDGE_TOP, init_my);

    let area = gtk_drawing_area_new();
    grab::connect(area, state);
    gtk_drawing_area_set_draw_func(area, Some(on_draw), state, None);
    gtk_widget_add_tick_callback(area, Some(on_tick), state, None);
    let map_sig = CString::new("map").unwrap();
    g_signal_connect_data(
        win,
        map_sig.as_ptr(),
        std::mem::transmute(on_map as unsafe extern "C" fn(*mut GtkWidget, Gpointer)),
        state,
        None,
        0,
    );

    gtk_window_set_child(win, area);
    &*(state as *const RefCell<AppState>)
}

mod preview;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--preview") {
        preview::run();
        return;
    }
    unsafe {
        let app_id = CString::new("local.brian.Brew").unwrap();
        let app = gtk_application_new(app_id.as_ptr(), 0);
        let sig = CString::new("activate").unwrap();
        g_signal_connect_data(
            app,
            sig.as_ptr(),
            std::mem::transmute(on_activate as unsafe extern "C" fn(*mut GtkApplication, Gpointer)),
            ptr::null_mut(),
            None,
            0,
        );
        let status = g_application_run(app, 0, ptr::null_mut());
        g_object_unref(app);
        std::process::exit(status);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn click_cycles_then_resumes() {
        let pet = RefCell::new(AppState::new(ptr::null_mut()));
        let data = ptr::from_ref(&pet) as Gpointer;
        for mood in 0..4 {
            unsafe {
                pressed(ptr::null_mut(), 1, 0., 0., data);
            }
            let mut st = pet.borrow_mut();
            assert_eq!(st.mood, mood);
            for _ in 0..15 {
                st.step(0.03);
            }
            assert!(st.feel() > 0.99 && st.sit_blend > 0.9);
        }
        let mut st = pet.borrow_mut();
        for _ in 0..55 {
            st.cfg_timer = 0.;
            st.step(0.03);
        }
        assert_eq!(st.reaction, 0.);
    }

    #[test]
    fn short_leap_lands_at_rest() {
        let mut st = AppState::new(ptr::null_mut());
        st.initialized = true;
        st.x = 200.;
        st.y = 500.;
        st.start_leap(1800., 800.);
        let d = (st.target_x - st.x).hypot(st.target_y - st.y);
        assert!(d <= 180.001 && d / st.leap_dur <= 205.01);
        for _ in 0..120 {
            st.cfg_timer = 0.;
            st.step(0.02);
            if st.state != State::Leap {
                break;
            }
        }
        assert!(st.state == State::Sit && st.y == st.target_y && st.x == st.target_x);
    }
    #[test]
    fn waking_brew() {
        let pet = RefCell::new(AppState::new(ptr::null_mut()));
        pet.borrow_mut().state = State::Sleep;
        unsafe {
            pressed(ptr::null_mut(), 1, 0., 0., ptr::from_ref(&pet) as Gpointer);
        }
        let st = pet.borrow();
        assert!(st.mood == ANGRY && st.state == State::Sit && st.reaction > 0.);
    }

    #[test]
    fn seasonal_play() {
        let mut st = AppState::new(ptr::null_mut());
        st.cfg.theme_mode = "auto".into();
        st.cfg.fondo_theme = "rojo".into();
        st.cfg.december = true;
        assert_eq!(st.cfg.active_theme(), "winter");
        st.play();
        assert!(st.snow);
        st.play();
        assert!(!st.snow);
        st.cfg.theme_mode = "otoñal".into();
        assert_eq!(st.cfg.active_theme(), "otoñal");
        st.cfg.december = false;
        st.cfg.theme_mode = "auto".into();
        assert_eq!(st.cfg.active_theme(), "otoñal");
        st.play();
        assert!(!st.snow);
        st.cfg.theme_mode = "winter".into();
        assert_eq!(st.cfg.active_theme(), "winter");
        st.play();
        assert!(!st.snow);
    }
}
