//! Who may answer a notification of Kitokey's: the server that shows it, alone. On a bus of the test's, with a
//! notification server of the test's.
#![cfg(target_os = "linux")]

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use ashpd::zbus::{self, Connection, block_on, connection::Builder, interface};
use futures_util::StreamExt;
use kitokey_shell::notified::{answered_on, joined};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const NUMBER: u32 = 7;
const BUTTONS: [(&str, &str); 2] = [("record", "Record"), ("later", "Not this time")];

/// A session bus of the test's own, gone with it.
struct Bus(Child, String);

impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn bus() -> Option<Bus> {
    let started = Command::new("dbus-daemon")
        .args(["--session", "--nofork", "--print-address"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let mut address = String::new();
    if let Ok(mut daemon) = started {
        BufReader::new(daemon.stdout.take().unwrap()).read_line(&mut address).unwrap();
        let bus = Bus(daemon, address.trim().to_string());
        if !bus.1.is_empty() {
            return Some(bus);
        }
    }
    assert!(
        std::env::var_os("CI").is_none(),
        "no dbus-daemon on this CI runner: who answers a notification is not tried"
    );
    eprintln!("NOT RUN: no dbus-daemon starts here");
    None
}

impl Bus {
    async fn joined(&self) -> Connection {
        let waits = Duration::from_secs(5);
        Builder::address(self.1.as_str())
            .unwrap()
            .method_timeout(waits)
            .build()
            .await
            .unwrap()
    }
}

/// The server: it gives every notification the same number; deaf, it never answers.
#[derive(Default)]
struct Server {
    deaf: bool,
    /// Before its answer, more signals than a queue of zbus's holds, a press the last: who sends them, and to whom.
    burst: Option<(Connection, String)>,
}

#[interface(name = "org.freedesktop.Notifications", crate = "ashpd::zbus")]
impl Server {
    #[allow(clippy::too_many_arguments)]
    async fn notify(
        &self,
        _application: String,
        _replaces: u32,
        _icon: String,
        _title: String,
        _body: String,
        buttons: Vec<String>,
        _hints: std::collections::HashMap<String, zbus::zvariant::OwnedValue>,
        _lasts: i32,
    ) -> u32 {
        assert_eq!(buttons, ["record", "Record", "later", "Not this time"]);
        if self.deaf {
            std::future::pending::<()>().await;
        }
        if let Some((from, to)) = &self.burst {
            for _ in 0..500 {
                from.emit_signal(Some(to.as_str()), PATH, NAME, "ActionInvoked", &(NUMBER + 1, "record"))
                    .await
                    .unwrap();
            }
            presses(from, Some(to), NUMBER, "record").await;
        }
        NUMBER
    }
}

async fn serves(bus: &Bus, deaf: bool) -> Connection {
    let server = bus.joined().await;
    serves_on(&server, Server { deaf, burst: None }).await;
    server
}

async fn serves_on(connection: &Connection, server: Server) {
    connection.object_server().at(PATH, server).await.unwrap();
    connection.request_name(NAME).await.unwrap();
}

/// This program says that a button was pressed, to all or to Kitokey alone; back once the bus has passed it on.
async fn presses(from: &Connection, to: Option<&str>, number: u32, key: &str) {
    from.emit_signal(to, PATH, NAME, "ActionInvoked", &(number, key)).await.unwrap();
    zbus::fdo::DBusProxy::new(from).await.unwrap().get_id().await.unwrap();
}

type Answer = mpsc::Receiver<zbus::Result<Option<String>>>;

/// Kitokey's notification, waiting for its answer on a thread of its own, as the shell's.
fn offers(kitokey: &Connection) -> Answer {
    let (told, answer) = mpsc::channel();
    let kitokey = kitokey.clone();
    std::thread::spawn(move || told.send(block_on(answered_on(&kitokey, "A call", "Record?", &BUTTONS))));
    answer
}

/// The same, back once the server's number has come: a press after it is a press on the notification shown.
async fn shown(bus: &Bus) -> (Answer, String) {
    let kitokey = bus.joined().await;
    let mut come = zbus::MessageStream::from(&kitokey);
    let answer = offers(&kitokey);
    while let Some(message) = come.next().await {
        let message = message.unwrap();
        if message.message_type() == zbus::message::Type::MethodReturn && message.body().deserialize::<u32>() == Ok(NUMBER) {
            break;
        }
    }
    (answer, kitokey.unique_name().unwrap().to_string())
}

const SOON: Duration = Duration::from_secs(10);

#[test]
fn the_button_pressed_is_heard_from_the_server_that_shows_the_notification() {
    for addressed in [false, true] {
        let Some(bus) = bus() else { return };
        block_on(async {
            let server = serves(&bus, false).await;
            let (answer, kitokey) = shown(&bus).await;
            presses(&server, addressed.then_some(kitokey.as_str()), NUMBER + 1, "later").await;
            // As GNOME tells a press: a token before it and the closing after it, at once.
            let to = addressed.then_some(kitokey.as_str());
            server
                .emit_signal(to, PATH, NAME, "ActivationToken", &(NUMBER, "token"))
                .await
                .unwrap();
            presses(&server, to, NUMBER, "record").await;
            server
                .emit_signal(to, PATH, NAME, "NotificationClosed", &(NUMBER, 2u32))
                .await
                .unwrap();
            assert_eq!(
                answer.recv_timeout(SOON).unwrap().unwrap().as_deref(),
                Some("record"),
                "addressed: {addressed}"
            );
        });
    }
}

#[test]
fn a_press_told_by_another_program_is_never_heard() {
    for addressed in [false, true] {
        let Some(bus) = bus() else { return };
        block_on(async {
            let server = serves(&bus, false).await;
            let (answer, kitokey) = shown(&bus).await;
            let another = bus.joined().await;
            presses(&another, addressed.then_some(kitokey.as_str()), NUMBER, "record").await;
            // The person's own answer, after it, is the one heard.
            presses(&server, None, NUMBER, "later").await;
            assert_eq!(
                answer.recv_timeout(SOON).unwrap().unwrap().as_deref(),
                Some("later"),
                "addressed: {addressed}"
            );
        });
    }
}

#[test]
fn a_burst_of_signals_while_the_notification_is_shown_loses_neither_it_nor_its_answer() {
    for (from_the_server, expected) in [(false, "later"), (true, "record")] {
        let Some(bus) = bus() else { return };
        block_on(async {
            let (server, another, kitokey) = (bus.joined().await, bus.joined().await, bus.joined().await);
            let from = if from_the_server { &server } else { &another };
            let burst = Some((from.clone(), kitokey.unique_name().unwrap().to_string()));
            serves_on(
                &server,
                Server {
                    burst,
                    ..Server::default()
                },
            )
            .await;
            let answer = offers(&kitokey);
            let start = Instant::now();
            let answered = loop {
                assert!(start.elapsed() < SOON, "no answer, from the server: {from_the_server}");
                if !from_the_server {
                    presses(&server, None, NUMBER, "later").await;
                }
                if let Ok(answered) = answer.recv_timeout(Duration::from_millis(50)) {
                    break answered;
                }
            };
            assert_eq!(answered.unwrap().as_deref(), Some(expected), "from the server: {from_the_server}");
        });
    }
}

#[test]
fn a_notification_closed_is_answered_by_nothing_and_another_one_closed_leaves_it_waiting() {
    for (closed, expected) in [(NUMBER, None), (NUMBER + 1, Some("record"))] {
        let Some(bus) = bus() else { return };
        block_on(async {
            let server = serves(&bus, false).await;
            let (answer, _) = shown(&bus).await;
            server
                .emit_signal(None::<&str>, PATH, NAME, "NotificationClosed", &(closed, 2u32))
                .await
                .unwrap();
            presses(&server, None, NUMBER, "record").await;
            assert_eq!(answer.recv_timeout(SOON).unwrap().unwrap().as_deref(), expected);
        });
    }
}

#[test]
fn a_server_that_starts_again_ends_the_wait_and_the_next_notification_is_answered() {
    let Some(bus) = bus() else { return };
    block_on(async {
        let first = serves(&bus, false).await;
        let (answer, kitokey) = shown(&bus).await;
        // Given back first: the bus sees a closed connection only a moment later.
        first.release_name(NAME).await.unwrap();
        first.close().await.unwrap();
        // The new one gives the same number to another program's notification, pressed at once.
        let second = serves(&bus, false).await;
        presses(&second, Some(&kitokey), NUMBER, "record").await;
        assert_eq!(answer.recv_timeout(SOON).unwrap().unwrap(), None);
        let (answer, _) = shown(&bus).await;
        presses(&second, None, NUMBER, "record").await;
        assert_eq!(answer.recv_timeout(SOON).unwrap().unwrap().as_deref(), Some("record"));
    });
}

#[test]
fn no_server_or_one_that_never_answers_is_an_error_and_never_an_endless_wait() {
    let Some(bus) = bus() else { return };
    // No server: refused at once by the bus.
    let kitokey = block_on(bus.joined());
    assert!(offers(&kitokey).recv_timeout(SOON).unwrap().is_err());
    // One that never answers: given up after the connection's own bound, here five seconds.
    block_on(async {
        let _server = serves(&bus, true).await;
        assert!(offers(&kitokey).recv_timeout(SOON).unwrap().is_err());
    });
}

#[test]
fn kitokey_gives_the_server_twenty_five_seconds_to_answer() {
    let Some(bus) = bus() else { return };
    let kitokey = block_on(joined(Builder::address(bus.1.as_str()).unwrap())).unwrap();
    // Read, not waited for: that the bound ends the wait is the test above.
    assert_eq!(kitokey.method_timeout(), Some(Duration::from_secs(25)));
}
