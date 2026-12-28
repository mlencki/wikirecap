use laravel::config::Section;

use super::filled;

/// Shown instead of starting. Names the settings, never their values.
pub const NOT_SET: &str =
    "WATCH_GITHUB_TOKEN and WATCH_REPOSITORY (as owner/name) must be set to start the monthly run";

/// Said when no e-mail can be sent. Names the settings, never their values.
pub const NO_MAIL: &str =
    "no e-mail is sent: WATCH_MAIL_TO, WATCH_MAIL_FROM and RESEND_API_KEY must be set for that";

/// What the search for new months needs. Without `Debug`, so that nothing in it can be printed by mistake.
#[derive(Clone, Section)]
pub struct Watch {
    #[env("WATCH_GITHUB_TOKEN")]
    token: Option<String>,

    #[env("WATCH_REPOSITORY")]
    repository: Option<String>,

    #[env("WATCH_SIGN_OF_LIFE")]
    sign_of_life: Option<String>,

    #[env("WATCH_MAIL_TO")]
    mail_to: Option<String>,

    #[env("WATCH_MAIL_FROM")]
    mail_from: Option<String>,

    /// Used by the framework, which reads it itself. Here only to know whether it is set.
    #[env("RESEND_API_KEY")]
    mail_key: Option<String>,

    #[env("WIKIRECAP_CONTACT")]
    contact: Option<String>,
}

/// The repository whose workflow is started, and the token that allows it. Without `Debug` for the same reason.
#[derive(Clone)]
pub struct Access {
    pub token: String,
    pub owner: String,
    pub name: String,
}

/// The addresses of the e-mail about a run that has ended. Without `Debug` for the same reason.
#[derive(Clone)]
pub struct Mail {
    pub to: String,
    pub from: String,
}

impl Watch {
    /// None when the token or the repository is missing, or the repository is not written as `owner/name`.
    #[must_use]
    pub fn access(&self) -> Option<Access> {
        let token = filled(self.token.as_deref())?;
        let (owner, name) = filled(self.repository.as_deref())?.split_once('/')?;
        if owner.is_empty() || name.is_empty() || name.contains('/') {
            return None;
        }
        Some(Access { token: token.to_owned(), owner: owner.to_owned(), name: name.to_owned() })
    }

    /// The address to call after every good check.
    #[must_use]
    pub fn sign_of_life(&self) -> Option<&str> {
        filled(self.sign_of_life.as_deref())
    }

    /// None when an address or the key of the mail service is missing.
    #[must_use]
    pub fn mail(&self) -> Option<Mail> {
        filled(self.mail_key.as_deref())?;
        Some(Mail {
            to: filled(self.mail_to.as_deref())?.to_owned(),
            from: filled(self.mail_from.as_deref())?.to_owned(),
        })
    }

    /// For Wikimedia, whose policy asks for a way to reach whoever runs the client. The default is the pipeline's.
    #[must_use]
    pub fn contact(&self) -> &str {
        filled(self.contact.as_deref()).unwrap_or("personal open-data project")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_set() -> Watch {
        let set = |text: &str| Some(text.to_owned());
        Watch {
            token: set("token"),
            repository: set("cat-owner/cat-site"),
            sign_of_life: None,
            mail_to: set("contact@example.org"),
            mail_from: set("watcher@example.org"),
            mail_key: set("key"),
            contact: None,
        }
    }

    #[test]
    fn a_repository_is_an_owner_and_a_name() {
        let access = all_set().access().unwrap();
        assert_eq!((access.owner.as_str(), access.name.as_str()), ("cat-owner", "cat-site"));
        for repository in ["cat-site", "/cat-site", "cat-owner/", "cat-owner/cat-site/actions", " "] {
            let settings = Watch { repository: Some(repository.to_owned()), ..all_set() };
            assert!(settings.access().is_none(), "{repository}");
        }
        assert!(Watch { token: None, ..all_set() }.access().is_none());
    }

    #[test]
    fn mail_needs_both_addresses_and_the_key() {
        assert!(all_set().mail().is_some());
        assert!(Watch { mail_to: None, ..all_set() }.mail().is_none());
        assert!(Watch { mail_from: None, ..all_set() }.mail().is_none());
        assert!(Watch { mail_key: None, ..all_set() }.mail().is_none());
    }
}
