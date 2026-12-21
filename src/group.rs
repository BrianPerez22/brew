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
    pets: Vec<&'static RefCell<AppState>>,
    count: usize,
    cooldown: u32,
    pair: usize,
}
fn meet(a: &mut AppState, b: &mut AppState) {
    let x = (a.x + b.x) * 0.5;
    let y = (a.y + b.y) * 0.5;
    let side = if a.x < b.x { 1. } else { -1. };
    let a_distance = (a.x - b.x).hypot(a.y - b.y) * 0.5 + 100.;
    for (p, d) in [(a, side), (b, -side)] {
        p.state = State::Meet;
        p.state_timer = 2. + a_distance / (185. * p.cfg.speed);
        p.target_x = (x - d * 54. * p.cfg.scale).clamp(p.min_x(), p.max_x());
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
        let win = {
            let mut p = pet.borrow_mut();
            p.dance = music && PLAYING.load(Relaxed);
            if count != g.count && p.state == State::Meet {
                p.state = State::Sit;
                p.state_timer = 0.5;
            }
            p.window
        };
        if (i < count) != (i < g.count) {
            gtk_widget_set_visible(win, (i < count) as i32);
        }
    }
    if g.count != count {
        g.cooldown = 3;
        g.count = count;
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
        if free(&a) && free(&b) {
            meet(&mut a, &mut b);
            g.cooldown = 60;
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
        pets,
        count: 0,
        cooldown: 3,
        pair: 0,
    }))
    .cast();
    sync(data);
    g_timeout_add(250, sync, data);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn friends_meet_and_greet() {
        let mut group = Group {
            pets: vec![],
            count: 2,
            cooldown: 0,
            pair: 0,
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
