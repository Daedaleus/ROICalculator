//! Looks for a newer version, only when the user asks for it. The page of the
//! latest release redirects to an address that ends with its version, so
//! nothing is downloaded and nothing about the user is sent.

use std::time::Duration;

use thiserror::Error;
use ureq::Agent;
use ureq::http::header::LOCATION;

/// Of the newest version, also to download it.
pub const RELEASE_PAGE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");
const TIMEOUT: Duration = Duration::from_secs(15);

/// Ordered by age, oldest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u32; 3]);

impl Version {
    /// Of this program.
    pub fn current() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).expect("Cargo.toml has a version with three numbers")
    }

    #[cfg(test)]
    pub fn newest_possible() -> Self {
        Self([u32::MAX; 3])
    }

    /// Three numbers, also with a "v" in front like the tags of the releases.
    fn parse(text: &str) -> Option<Self> {
        let mut numbers = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut next = || numbers.next()?.parse().ok();
        let version = Self([next()?, next()?, next()?]);
        numbers.next().is_none().then_some(version)
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [major, minor, patch] = self.0;
        write!(f, "{major}.{minor}.{patch}")
    }
}

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("the release page cannot be reached: {0}")]
    Unreachable(#[from] ureq::Error),
    #[error("the release page names no version: {0:?}")]
    UnknownAnswer(Option<String>),
}

/// Newest released version. Waits for the answer, so never call it from the
/// interface.
pub fn latest() -> Result<Version, UpdateError> {
    latest_at(RELEASE_PAGE)
}

fn latest_at(page: &str) -> Result<Version, UpdateError> {
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        // The address is the answer.
        .max_redirects(0)
        .max_redirects_will_error(false)
        .user_agent("roicalc")
        .tls_config(tls())
        .build()
        .into();
    let answer = agent.head(page).call()?;
    let address = answer.headers().get(LOCATION);
    let address = address.and_then(|address| address.to_str().ok());
    address
        .and_then(version_in)
        .ok_or_else(|| UpdateError::UnknownAnswer(address.map(str::to_owned)))
}

/// Windows brings its own encryption and knows the certificates of the
/// organisation.
fn tls() -> ureq::tls::TlsConfig {
    let config = ureq::tls::TlsConfig::builder();
    #[cfg(windows)]
    let config = config
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier);
    config.build()
}

/// The address of a release ends with `/releases/tag/v1.2.3`.
fn version_in(address: &str) -> Option<Version> {
    let (_, tag) = address.rsplit_once("/releases/tag/")?;
    Version::parse(tag)
}

#[cfg(test)]
#[path = "tests/update.rs"]
mod tests;
