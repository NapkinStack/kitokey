//! The TLS of every HTTPS connection the shell makes (D140, the decider on 2026-12-19): rustls with its own
//! roots, but on the Mac the system's TLS (Security.framework, by ureq's native-tls) and the system's roots,
//! so that the program links no cryptography of its own there and the Mac App Store's export compliance is
//! answered « no non-exempt encryption ». ureq never picks native-tls by itself: every agent is given this.

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub fn config() -> TlsConfig {
    if cfg!(target_os = "macos") {
        TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build()
    } else {
        TlsConfig::default()
    }
}
