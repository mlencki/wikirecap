//! Tells whoever runs the site by e-mail how a monthly run ended.

use laravel::http::client;
use laravel::mail::{self, Message};

use crate::config::watch::Mail;

/// The framework's mailer that sends through Resend. It reads `RESEND_API_KEY`.
const MAILER: &str = "resend";

/// `conclusion` is GitHub's word, `public` and `held` are languages, and `page` is where GitHub shows the run.
pub fn run_ended(month: &str, conclusion: &str, public: &[String], held: &[String], page: &str) -> Message {
    let has_arrived = !public.is_empty() || !held.is_empty();
    let (subject, mut text) = if conclusion != "success" {
        (
            format!("{month}: the monthly run failed"),
            format!(
                "The monthly run of {month} failed ({conclusion}). It is not started again by itself.\n\n"
            ),
        )
    } else if has_arrived {
        (format!("{month}: the monthly run succeeded"), format!("The monthly run of {month} succeeded.\n\n"))
    } else {
        (
            // What is wrong comes first, because a list of e-mails cuts long subjects.
            format!("{month}: nothing arrived at the site, though the monthly run succeeded"),
            format!(
                "The monthly run of {month} succeeded, but nothing arrived at the site. \
                 It is not started again by itself.\n"
            ),
        )
    };
    if !public.is_empty() {
        text += &format!("Public: {}\n", public.join(", "));
    }
    if !held.is_empty() {
        text += &format!("Stored, but not public: {}\n", held.join(", "));
    }
    if !has_arrived && conclusion != "success" {
        text += "The site has no document of this month.\n";
    }
    text += &format!("\n{page}\n");
    Message::new().subject(subject).text(text)
}

pub async fn send(settings: &Mail, message: Message) -> laravel::Result<()> {
    let message = message.from((&settings.from, laravel::config().app.name.clone()));
    mail::mailer(MAILER).to(&settings.to).send(message).await.map_err(|error| without_words(&error))?;
    Ok(())
}

/// The framework's errors repeat the answer of the mail service, or an address that is not valid. Only the status of
/// the answer is kept, because errors are logged and reported.
fn without_words(error: &laravel::Error) -> laravel::Error {
    let answer = error.chain().find_map(|cause| cause.downcast_ref::<client::Error>()?.response());
    laravel::Error::msg(match answer {
        Some(answer) => format!("the mail service answered {}", answer.status().as_u16()),
        None => "the mail service was not reached, or an address is not valid".to_owned(),
    })
}
