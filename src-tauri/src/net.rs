//! One shared web client for the weather and the calendar.
//! ureq picks rustls unless told otherwise, and Anton is built with Windows'
//! own TLS (native-tls), so the client has to say so or every https call fails.

use std::sync::OnceLock;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .tls_config(
                TlsConfig::builder()
                    .provider(TlsProvider::NativeTls)
                    // The certificates Windows trusts, so it also works behind company proxies.
                    .root_certs(RootCerts::PlatformVerifier)
                    .build(),
            )
            .timeout_global(Some(Duration::from_secs(20)))
            .user_agent("Anton-desktop-pet")
            .build()
            .into()
    })
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore]
    fn https_works() {
        let body = super::agent()
            .get("https://api.github.com/zen")
            .call()
            .unwrap()
            .body_mut()
            .read_to_string()
            .unwrap();
        assert!(!body.is_empty());
    }
}
