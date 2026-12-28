use std::path::{Path, PathBuf};

use laravel::console::{Console, command};
use wikirecap_shared_types::Proposal;

use crate::imports::{refusal, store_proposal};

/// Store a document made by the pipeline.
#[command("month:import")]
pub async fn import_month(
    console: &mut Console,
    /// The JSON document.
    file: PathBuf,
    /// Make the month public. Refused when the document lists problems.
    #[arg(long)]
    publish: bool,
) -> laravel::Result<u8> {
    let proposal =
        read_proposal(&file).map_err(|error| error.context(format!("{} cannot be read", file.display())))?;
    if let Some(reason) = refusal(&proposal) {
        console.error(format!("{}: {reason}", file.display()));
        return Ok(1);
    }
    let problems = proposal.problems.len();
    if publish && problems > 0 {
        // Only their number: the texts may name articles of a month that is not public.
        console.error(format!(
            "{}: lists {problems} problem(s), so it is not published. Import it without --publish, look at it, then use month:publish",
            file.display()
        ));
        return Ok(1);
    }
    store_proposal(&proposal, publish).await?;
    console.info(format!("{} {} stored.", proposal.month, proposal.lang));
    Ok(0)
}

fn read_proposal(file: &Path) -> laravel::Result<Proposal> {
    let json = std::fs::read(file)?;
    Ok(serde_json::from_slice(&json)?)
}
