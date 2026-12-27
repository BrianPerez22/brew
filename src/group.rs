use super::*;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
static LISTEN: AtomicBool = AtomicBool::new(false);
static PLAYING: AtomicBool = AtomicBool::new(false);

fn playing() -> bool {
    let call = |args: &[&str]| {
        Command::new("busctl")
            .args(["--user", "--timeout=1s", "--no-pager", "--no-legend"])
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    };
    let names = call(&["list"]);
    names
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter(|s| s.starts_with("org.mpris.MediaPlayer2."))
        .any(|name| {
            call(&[
                "get-property",
                name,
                "/org/mpris/MediaPlayer2",
                "org.mpris.MediaPlayer2.Player",
                "PlaybackStatus",
            ])
            .trim()
                == "s \"Playing\""
        })
}
struct Group {
    app: Gpointer,
    pets: Vec<&'static RefCell<AppState>>,
    count: usize,
    cooldown: u32,
    pair: usize,
    due: [u32; 4],
    paired: Option<(usize, usize, u32)>,
    rally: Option<ball::Rally>,
    ball: Box<ball::Ball>,
    last: std::time::Instant,
    next_game: u32,
    fixed: Music,
}
fn meet(a: &mut AppState, b: &mut AppState) {
    let x = (a.x + b.x) * 0.5;
    let y = (a.y + b.y) * 0.5;
    let side = if a.x < b.x { 1. } else { -1. };
    let a_distance = (a.x - b.x).hypot(a.y - b.y) * 0.5 + 100.;
    for (p, d) in [(a, side), (b, -side)] {
        p.state = State::Meet;
        p.state_timer = 2. + a_distance / (185. * p.cfg.speed);
        p.target_x = (x - d * 54. * p.logical_scale()).clamp(p.min_x(), p.max_x());
        p.target_y = y;
        p.facing = d;
    }
}
unsafe extern "C" fn sync(data: Gpointer) -> Gboolean {
    let g = &mut *(data as *mut Group);
    let (count, music) = {
        let p = g.pets[0].borrow();
        (p.cfg.count, p.cfg.music)
    };
    LISTEN.store(music, Relaxed);
    for (i, pet) in g.pets.iter().enumerate() {
        if !g.app.is_null() {
            screens::refresh(pet, g.app);
        }
        {
            let mut p = pet.borrow_mut();
            p.cfg.count = count;
            if count != g.count && p.music != Music::Off {
                p.music = Music::Off;
                p.state = State::Sit;
                p.state_timer = 0.5;
            }
            if count != g.count && p.state == State::Meet {
                p.state = State::Sit;
                p.state_timer = 0.5;
            }
            if i >= count && p.grab.down {
                p.drop_pet();
            }
        }
        if i >= count && i < g.count {
            let wins: Vec<_> = pet.borrow().views.iter().map(|v| v.win).collect();
            for win in wins {
                gtk_widget_set_visible(win, 0)
            }
        }
    }
    if g.count != count {
        g.cooldown = 48;
        g.next_game = 24;
        g.paired = None;
        g.due = [0; 4];
        if g.rally.is_some() {
            g.finish_game();
        }
        g.count = count;
    }
    let listening = music && PLAYING.load(Relaxed);
    let fixed = if listening {
        g.pets[0].borrow().cfg.music_mode
    } else {
        Music::Off
    };
    if fixed != g.fixed {
        g.fixed = fixed;
        g.paired = None;
        g.due = [0; 4];
        music::arrange(&g.pets[..count], Music::Off);
    }
    if fixed != Music::Off {
        if g.rally.is_some() {
            g.finish_game();
        }
        if !g.pets[..count].iter().any(|p| {
            let st = p.borrow();
            st.grab.down || st.grab.falling || st.grab.landed
        }) {
            music::arrange(&g.pets[..count], fixed);
        }
        return 1;
    }
    if g.pets[..count].iter().any(|p| {
        let st = p.borrow();
        st.grab.down || st.grab.falling || st.grab.landed
    }) {
        return 1;
    }
    if !listening {
        g.paired = None;
        g.due = [0; 4];
        music::arrange(&g.pets[..count], Music::Off);
    }
    if count > 1 && g.rally.is_none() && g.paired.is_none() {
        g.next_game = g.next_game.saturating_sub(1);
        if g.next_game == 0 {
            let available: Vec<_> = (0..count)
                .filter(|&i| {
                    let p = g.pets[i].borrow();
                    matches!(
                        p.state,
                        State::Walk | State::Run | State::Sit | State::Music
                    ) && p.reaction == 0.
                })
                .collect();
            if available.len() >= 2 {
                let mut ids = available;
                let k = g.pets[0].borrow_mut().rng.next_u32() as usize % ids.len();
                let i = ids.swap_remove(k);
                let j = ids[g.pets[0].borrow_mut().rng.next_u32() as usize % ids.len()];
                let mut a = g.pets[i].borrow_mut();
                let mut b = g.pets[j].borrow_mut();
                if a.screen == b.screen {
                    g.rally = Some(ball::Rally::start([i, j], &mut a, &mut b));
                }
            }
        }
    }
    if listening {
        g.music();
        return 1;
    }
    if g.rally.is_some() {
        return 1;
    }
    if count < 2 {
        return 1;
    }
    g.cooldown = g.cooldown.saturating_sub(1);
    // Only one pair at a time. A click interrupts both sides of a greeting.
    let meeting: Vec<_> = g.pets[..count]
        .iter()
        .filter(|p| p.borrow().state == State::Meet)
        .collect();
    if meeting.len() == 1 {
        let mut p = meeting[0].borrow_mut();
        p.state = State::Sit;
        p.state_timer = 0.6;
    }
    if g.cooldown == 0 && meeting.is_empty() {
        let i = g.pair % count;
        let j = (i + 1) % count;
        let mut a = g.pets[i].borrow_mut();
        let mut b = g.pets[j].borrow_mut();
        let free = |p: &AppState| {
            matches!(p.state, State::Walk | State::Run | State::Sit) && p.reaction == 0.
        };
        if a.screen == b.screen && free(&a) && free(&b) {
            meet(&mut a, &mut b);
            g.cooldown = 104 + a.rng.next_u32() % 100;
            g.pair += 1;
        }
    }
    for i in 0..count {
        for j in i + 1..count {
            let mut a = g.pets[i].borrow_mut();
            let mut b = g.pets[j].borrow_mut();
            if a.state == State::Meet
                && b.state == State::Meet
                && (a.x - a.target_x).hypot(a.y - a.target_y) < 2.
                && (b.x - b.target_x).hypot(b.y - b.target_y) < 2.
            {
                for p in [&mut *a, &mut *b] {
                    p.state = State::Sit;
                    p.state_timer = 0.9;
                    p.mood = 0;
                    p.reaction = 1.6;
                    p.greeting = true;
                }
            }
        }
    }
    1
}
pub unsafe fn start(app: *mut GtkApplication) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Relaxed) {
        return;
    }
    std::thread::spawn(|| loop {
        PLAYING.store(LISTEN.load(Relaxed) && playing(), Relaxed);
        std::thread::sleep(std::time::Duration::from_millis(1500));
    });
    let pets = (0..4).map(|i| create_pet(app, i)).collect();
    let data = Box::into_raw(Box::new(Group {
        app,
        pets,
        count: 0,
        cooldown: 3,
        pair: 0,
        due: [0; 4],
        paired: None,
        rally: None,
        ball: ball::Ball::new(app),
        last: std::time::Instant::now(),
        next_game: 32,
        fixed: Music::Off,
    }))
    .cast();
    sync(data);
    g_timeout_add(250, sync, data);
    g_timeout_add(25, physics, data);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn friends_meet_and_greet() {
        let mut group = Group {
            app: ptr::null_mut(),
            pets: vec![],
            count: 2,
            cooldown: 0,
            pair: 0,
            due: [0; 4],
            paired: None,
            rally: None,
            ball: Box::default(),
            last: std::time::Instant::now(),
            next_game: 999,
            fixed: Music::Off,
        };
        for x in [220., 1420.] {
            let mut p = AppState::new(ptr::null_mut());
            p.x = x;
            p.initialized = true;
            p.cfg.count = 2;
            p.cfg.speed = 0.3;
            group.pets.push(Box::leak(Box::new(RefCell::new(p))));
        }
        let data = ptr::from_mut(&mut group).cast();
        unsafe {
            sync(data);
        }
        for step in 0..600 {
            for pet in &group.pets {
                let mut p = pet.borrow_mut();
                p.cfg_timer = 0.;
                p.step(0.025);
            }
            if step % 10 == 0 {
                unsafe {
                    sync(data);
                }
            }
            if group.pets.iter().all(|p| p.borrow().greeting) {
                return;
            }
        }
        panic!("No se encontraron");
    }
    #[test]
    fn player_status() {
        if let Ok(expected) = std::env::var("BREW_TEST_PLAYING") {
            assert_eq!(playing(), expected == "yes");
        }
    }
}

impl Group {
    fn music(&mut self) {
        if let Some((i, j, t)) = self.paired {
            if t > 0 {
                self.paired = Some((i, j, t - 1));
            } else {
                self.paired = None;
                music::arrange(&[self.pets[i], self.pets[j]], Music::Off);
                self.due[i] = 3;
                self.due[j] = 9;
            }
        }
        for i in 0..self.count {
            let pet = self.pets[i];
            if self.due[i] > 0 {
                self.due[i] -= 1;
                continue;
            }
            let free = |p: &AppState| {
                matches!(
                    p.state,
                    State::Walk | State::Run | State::Sit | State::Music
                ) && p.music != Music::Duo
                    && p.reaction == 0.
            };
            if !free(&pet.borrow()) {
                continue;
            }
            if self.count > 1
                && self.paired.is_none()
                && self.rally.is_none()
                && self.next_game > 48
                && pet.borrow_mut().rng.f64() < 0.14
            {
                let offset = pet.borrow_mut().rng.next_u32() as usize % self.count;
                if let Some(j) = (0..self.count)
                    .map(|n| (n + offset) % self.count)
                    .find(|&j| {
                        i != j
                            && pet.borrow().screen == self.pets[j].borrow().screen
                            && free(&self.pets[j].borrow())
                    })
                {
                    music::arrange(&[pet, self.pets[j]], Music::Duo);
                    self.paired = Some((i, j, 32 + pet.borrow_mut().rng.next_u32() % 24));
                    continue;
                }
            }
            let mut p = pet.borrow_mut();
            let others_listen =
                (0..self.count).any(|j| i != j && self.pets[j].borrow().music == Music::Listen);
            let r = p.rng.f64();
            let mode = if r < 0.23 {
                Music::Off
            } else if r < if others_listen { 0.34 } else { 0.68 } {
                Music::Listen
            } else {
                Music::Solo
            };
            self.due[i] = if mode == Music::Off {
                14 + p.rng.next_u32() % 24
            } else {
                24 + p.rng.next_u32() % 41
            };
            drop(p);
            music::arrange(&[pet], mode);
        }
    }
    unsafe fn finish_game(&mut self) {
        self.ball.hide();
        if let Some(game) = self.rally.take() {
            for i in game.ids {
                let mut p = self.pets[i].borrow_mut();
                if p.state == State::Pass {
                    p.state = State::Sit;
                    p.state_timer = p.rng.range(0.35, 2.4);
                    p.next_play = p.t + p.rng.range(15., 47.);
                }
                self.due[i] = p.rng.next_u32() % 11;
            }
        }
        self.next_game = 116 + self.pets[0].borrow_mut().rng.next_u32() % 128;
        self.cooldown = 40;
    }
}
unsafe extern "C" fn physics(data: Gpointer) -> Gboolean {
    let g = &mut *(data as *mut Group);
    let dt = g.last.elapsed().as_secs_f64().min(0.08);
    g.last = std::time::Instant::now();
    for i in 0..g.count {
        // Remember contact even if the player runs after the ball before touchdown.
        if g.pets[i].borrow().grab.falling {
            let near = social::nearby(&g.pets[..g.count], i, g.rally.is_none());
            g.pets[i].borrow_mut().grab.neighbour = near;
        }
        if !g.pets[i].borrow().grab.landed {
            continue;
        }
        g.pets[i].borrow_mut().grab.landed = false;
        if g.fixed == Music::Off {
            if let Some(game) =
                social::landed(&g.pets[..g.count], i, &mut g.ball, g.rally.is_none())
            {
                g.rally = Some(game);
            }
            g.cooldown = g.cooldown.max(13);
        }
    }
    if let Some(game) = &mut g.rally {
        let [i, j] = game.ids;
        let active = game.tick(
            &mut g.ball,
            &mut g.pets[i].borrow_mut(),
            &mut g.pets[j].borrow_mut(),
            dt,
        );
        if !active {
            g.finish_game();
        }
    }
    1
}
