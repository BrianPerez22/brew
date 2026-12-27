use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

type Origin = (i64, i64);
static HIDDEN: Mutex<Vec<Origin>> = Mutex::new(Vec::new());

fn query(path: &Path, command: &[u8]) -> Option<Value> {
    let mut socket = UnixStream::connect(path).ok()?;
    socket
        .set_read_timeout(Some(Duration::from_millis(500)))
        .ok()?;
    socket.write_all(command).ok()?;
    let mut bytes = Vec::new();
    socket.read_to_end(&mut bytes).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn outputs(monitors: &Value, clients: &Value) -> Vec<Origin> {
    monitors
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let active = m["activeWorkspace"]["id"].as_i64()?;
            let special = m["specialWorkspace"]["id"].as_i64().unwrap_or(0);
            let full = clients.as_array()?.iter().any(|c| {
                let id = c["workspace"]["id"].as_i64().unwrap_or(0);
                (id == active || (special != 0 && id == special))
                    && c["mapped"] == true
                    && c["hidden"] != true
                    && c["fullscreen"].as_i64().unwrap_or(0) & 2 != 0
            });
            full.then_some((m["x"].as_i64()?, m["y"].as_i64()?))
        })
        .collect()
}

// Subscribe before taking the initial snapshot so concurrent changes are queued.
pub fn watch() {
    let Some(path) = super::grab::socket() else {
        return;
    };
    std::thread::spawn(move || loop {
        if let Ok(events) = UnixStream::connect(path.with_file_name(".socket2.sock")) {
            let refresh = || {
                if let (Some(m), Some(c)) =
                    (query(&path, b"j/monitors"), query(&path, b"j/clients"))
                {
                    *HIDDEN.lock().unwrap() = outputs(&m, &c);
                }
            };
            refresh();
            for line in BufReader::new(events).lines().map_while(Result::ok) {
                if matches!(
                    line.split(">>").next(),
                    Some(
                        "fullscreen"
                            | "workspacev2"
                            | "movewindowv2"
                            | "closewindow"
                            | "openwindow"
                            | "activespecial"
                            | "moveworkspacev2"
                            | "monitoraddedv2"
                            | "monitorremoved"
                            | "configreloaded"
                    )
                ) {
                    refresh();
                }
            }
        }
        HIDDEN.lock().unwrap().clear();
        std::thread::sleep(Duration::from_secs(1));
    });
}

pub fn fade(screen: super::screens::Screen, progress: &mut f64, dt: f64) -> f64 {
    let hide = HIDDEN
        .lock()
        .unwrap()
        .contains(&(screen.x as i64, screen.y as i64));
    *progress = (*progress + if hide { dt / 1.12 } else { -dt / 1.36 }).clamp(0., 1.);
    let t = 1. - *progress;
    t * t * (3. - 2. * t)
}

#[test]
fn only_visible_fullscreen_outputs() {
    use serde_json::json;
    let m = json!([{"x":0,"y":0,"activeWorkspace":{"id":1}},{"x":1920,"y":0,"activeWorkspace":{"id":2}}]);
    let c = json!([{"workspace":{"id":1},"mapped":true,"fullscreen":1},{"workspace":{"id":2},"mapped":true,"fullscreen":2},{"workspace":{"id":3},"mapped":true,"fullscreen":2}]);
    assert_eq!(outputs(&m, &c), vec![(1920, 0)]);
}

#[test]
fn fade_reverses_and_reaches_both_endpoints() {
    let screen = super::screens::Screen::default();
    let mut progress = 0.;
    HIDDEN.lock().unwrap().push((0, 0));
    assert_eq!(fade(screen, &mut progress, 0.56), 0.5);
    assert_eq!(fade(screen, &mut progress, 0.56), 0.);
    HIDDEN.lock().unwrap().clear();
    assert_eq!(fade(screen, &mut progress, 0.68), 0.5);
    assert_eq!(fade(screen, &mut progress, 0.68), 1.);
}
