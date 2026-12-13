//! The window's text size (D175): the zoom the person left is a setting (`Settings::zoom`); under GNOME the window
//! starts at the desktop's text scale, as GNOME's own applications do, read through the desktop's portal so that a
//! packaged Kitokey reads it too. macOS and Windows keep the system's behaviour: no scale is read there.

/// A text scale the desktop said, taken when it is one a person sets — GNOME Settings' « Large Text » is 1.25, Tweaks
/// reach 0.5 to 3 —; none, or any other, the page as drawn.
pub fn scale(read: Option<f64>) -> f64 {
    read.filter(|scale| (0.5..=3.0).contains(scale)).unwrap_or(1.0)
}

/// GNOME's `text-scaling-factor`, through the portal's Settings (`org.gnome.desktop.interface`); 1 when the portal
/// does not answer or says none.
#[cfg(target_os = "linux")]
pub async fn text_scale() -> f64 {
    use ashpd::desktop::settings::Settings;
    let read = async {
        Settings::new()
            .await?
            .read::<f64>("org.gnome.desktop.interface", "text-scaling-factor")
            .await
    };
    match read.await {
        Ok(said) => scale(Some(said)),
        Err(why) => {
            tracing::debug!(detail = %why, "shell.text_scale_unread");
            1.0
        }
    }
}

/// Elsewhere the system's own behaviour: nothing read, the page as drawn.
#[cfg(not(target_os = "linux"))]
pub async fn text_scale() -> f64 {
    1.0
}
