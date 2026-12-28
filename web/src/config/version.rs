use laravel::config::Section;

use super::filled;

/// Which release of the program this is. The image of a release brings the setting with it (`docker/web.Dockerfile`).
#[derive(Debug, Clone, Section)]
pub struct Version {
    /// The tag of the release, such as `v1.2.3`.
    #[env("SITE_VERSION")]
    tag: Option<String>,
}

impl Version {
    /// Such as `1.2.3`. None for a build that is not a release.
    #[must_use]
    pub fn number(&self) -> Option<&str> {
        filled(self.tag.as_deref())?.strip_prefix('v')
    }
}
