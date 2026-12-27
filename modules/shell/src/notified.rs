//! A notification whose buttons are answered, under a Linux desktop. The answer is the notification server's alone.

use std::time::Duration;

use ashpd::zbus::{Connection, Proxy, Result, connection, proxy::SignalStream};
use futures_util::{StreamExt, future::Either, stream};

/// The server's name on the session bus, and its interface (freedesktop's Desktop Notifications Specification).
const SERVER: &str = "org.freedesktop.Notifications";
/// How long the server has to answer: D-Bus's own usual wait. A server that is stuck holds nothing here for ever.
const ANSWERS_WITHIN: Duration = Duration::from_secs(25);

/// Shows a notification and waits for its answer: the key of the button pressed (`default`, the notification itself);
/// none when it was closed, or its server left. For a plain thread, never a task of the async runtime.
pub fn answered(title: &str, body: &str, buttons: &[(&str, &str)]) -> Result<Option<String>> {
    ashpd::zbus::block_on(async {
        let bus = joined(connection::Builder::session()?).await?;
        answered_on(&bus, title, body, buttons).await
    })
}

/// The bus, joined for a notification: a call on it is given up after `ANSWERS_WITHIN`.
pub async fn joined(bus: connection::Builder<'_>) -> Result<Connection> {
    bus.method_timeout(ANSWERS_WITHIN).build().await
}

/// As `answered`, on this bus.
pub async fn answered_on(bus: &Connection, title: &str, body: &str, buttons: &[(&str, &str)]) -> Result<Option<String>> {
    enum Heard {
        Said(ashpd::zbus::Message),
        Owned(Option<String>),
    }
    let server = Proxy::new(bus, SERVER, "/org/freedesktop/Notifications", SERVER).await?;
    // Heard before it is shown: no answer is missed. The stream passes the signals of the name's owner alone, those
    // addressed to Kitokey too, which no rule of the bus holds back.
    let owners = server.receive_owner_changed().await?;
    // Last: once it is open, nothing is awaited that does not read it too. Its queue full, zbus reads nothing more
    // from the bus, the reply awaited included.
    let said: SignalStream = server.receive_all_signals().await?;
    let owners = owners.map(|owner| Heard::Owned(owner.map(|name| name.to_string())));
    let mut heard = std::pin::pin!(stream::select(said.map(Heard::Said), owners));
    let buttons: Vec<&str> = buttons.iter().flat_map(|(key, label)| [*key, *label]).collect();
    let hints = std::collections::HashMap::<&str, ashpd::zvariant::Value>::new();
    let notification = ("Kitokey", 0u32, "", title, body, buttons, hints, -1i32);
    let mut showing = std::pin::pin!(server.call_method("Notify", &notification));
    let mut early = Vec::new();
    let shown = loop {
        match futures_util::future::select(showing.as_mut(), heard.next()).await {
            Either::Left((shown, _)) => break shown?,
            Either::Right((Some(told), _)) => early.push(told),
            Either::Right((None, _)) => break showing.await?,
        }
    };
    let id: u32 = shown.body().deserialize()?;
    let shown_by = shown.header().sender().map(|name| name.to_string());
    let mut heard = stream::iter(early).chain(heard);
    while let Some(told) = heard.next().await {
        let signal = match told {
            Heard::Said(signal) => signal,
            // Another server knows nothing of this notification, and may give its number to another's.
            Heard::Owned(owner) if owner != shown_by => break,
            Heard::Owned(_) => continue,
        };
        let header = signal.header();
        if header.sender().map(|name| name.as_str()) != shown_by.as_deref() {
            continue;
        }
        match header.member().map(|name| name.as_str()) {
            Some("ActionInvoked") => {
                let (of, key): (u32, String) = signal.body().deserialize()?;
                if of == id {
                    return Ok(Some(key));
                }
            }
            Some("NotificationClosed") => {
                let (of, _): (u32, u32) = signal.body().deserialize()?;
                if of == id {
                    return Ok(None);
                }
            }
            _ => {}
        }
    }
    Ok(None)
}
