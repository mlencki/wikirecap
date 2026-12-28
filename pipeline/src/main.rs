use std::{
    num::NonZero,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Result, ensure};
use clap::{Args, Parser, Subcommand};
use wikirecap_pipeline::{
    ai::Ai,
    download::agent,
    extract::{Options, extract_months},
    groups,
    links::{Links, Wikipedia},
    manifest::Manifest,
    month::Month,
    proposal::{self, Detected},
    review::{self, Reviewed},
    stories::{self, Story},
    top::Top,
    wiki::Wiki,
};
use wikirecap_shared_types::Review;

/// Turns Wikimedia dumps into small monthly extracts and finds stories in them.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Download months and reduce them to extracts. Finished months are skipped.
    Extract {
        /// Months such as 2026-11, processed one after another.
        #[arg(required = true)]
        months: Vec<Month>,
        #[arg(long, default_value = "data/extracts")]
        out: PathBuf,
        /// Most read articles of the month to keep, per language.
        #[arg(long, default_value = "5000")]
        top: NonZero<usize>,
        /// Most read articles of each day to keep as well, per language.
        #[arg(long, default_value_t = 200)]
        daily_top: usize,
        /// Ignore titles with fewer views in the month. Saves memory.
        #[arg(long, default_value_t = 100)]
        min_views: u64,
        /// Wikimedia allows at most 3.
        #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(u8).range(1..=3))]
        connections: u8,
        #[command(flatten)]
        contact: Contact,
        #[command(flatten)]
        languages: Languages,
    },
    /// Show the strongest stories of an extracted month and how they are grouped.
    Stories {
        month: Month,
        /// How many stories to show.
        #[arg(long, default_value_t = 20)]
        count: usize,
        #[command(flatten)]
        detection: Detection,
    },
    /// Write the stories of an extracted month to one document per language, for the website.
    /// Prints no titles, because an unpublished month is private.
    Propose {
        month: Month,
        #[arg(long, default_value = "data/proposals")]
        out: PathBuf,
        #[command(flatten)]
        detection: Detection,
    },
    /// Print the JSON schema of the documents.
    Schema,
}

#[derive(Args)]
struct Languages {
    /// Codes of the Wikipedias, e.g. es,de. One that has no clickstream in a month, or is not in the
    /// extract, is skipped.
    #[arg(long = "languages", value_delimiter = ',', default_value = "en,pl")]
    list: Vec<Wiki>,
}

#[derive(Args)]
struct Contact {
    /// Where Wikimedia's administrators can reach the project: a website or a shared address. It is sent
    /// with every request, so do not give a personal one.
    #[arg(long, env = "WIKIRECAP_CONTACT")]
    contact: Option<String>,
}

impl Contact {
    fn get(&self) -> Option<&str> {
        if self.contact.is_none() {
            eprintln!(
                "WARNING Wikimedia asks for a contact; set --contact or WIKIRECAP_CONTACT to one that is not personal"
            );
        }
        self.contact.as_deref()
    }
}

#[derive(Args)]
struct Detection {
    #[arg(long, default_value = "data/extracts")]
    extracts: PathBuf,
    /// Most read articles of the month to use, per language.
    #[arg(long, default_value = "5000")]
    top: NonZero<usize>,
    /// Links between articles, saved so that they are fetched only once.
    #[arg(long, default_value = "data/links")]
    links: PathBuf,
    /// Let a language model correct the stories. Needs an API key and costs about a cent per language.
    #[arg(long)]
    review: bool,
    /// The model's answers, saved so that the same stories are reviewed only once.
    #[arg(long, default_value = "data/reviews")]
    reviews: PathBuf,
    /// Provider and name of the model, e.g. `openai::some-model`. The key comes from the provider's usual
    /// variable, e.g. `OPENAI_API_KEY`.
    #[arg(long, env = "WIKIRECAP_MODEL", default_value = "anthropic::claude-haiku-5-5")]
    model: String,
    #[command(flatten)]
    contact: Contact,
    #[command(flatten)]
    languages: Languages,
}

impl Detection {
    fn extract(&self, month: Month) -> PathBuf {
        self.extracts.join(month.to_string())
    }

    fn manifest(&self, month: Month) -> Result<Manifest> {
        let manifest = Manifest::load_month(&self.extract(month), month)?;
        let kept = manifest.settings.top;
        ensure!(self.top.get() <= kept, "--top is {}, but the extract has the top {kept}", self.top);
        Ok(manifest)
    }

    /// The chosen languages that the extract has.
    fn languages(&self, manifest: &Manifest) -> Result<Vec<Wiki>> {
        let (found, missing): (Vec<Wiki>, Vec<Wiki>) =
            self.languages.list.iter().partition(|wiki| manifest.wikis.contains_key(wiki.code()));
        for wiki in missing {
            eprintln!("WARNING {}: {wiki} is not in the extract, skipped", manifest.month);
        }
        ensure!(!found.is_empty(), "the extract of {} has none of the chosen languages", manifest.month);
        Ok(found)
    }

    fn read_top(&self, month: Month, wiki: Wiki) -> Result<Top> {
        Top::read(&self.extract(month), wiki.code(), self.top.get())
    }

    fn detect<'a>(&self, month: Month, wiki: Wiki, top: &'a Top) -> Result<Detected<'a>> {
        let stories = stories::find(top)?;
        let groups = self.find_groups(month, wiki, top, &stories)?;
        let review = self.ask_for_review(month, wiki, top, &stories, &groups);
        let corrections = review.clone().unwrap_or_default();
        let reviewed = review::apply(stories.clone(), &groups, &corrections);
        Ok(Detected { top, stories, groups, review, reviewed })
    }

    fn find_groups(&self, month: Month, wiki: Wiki, top: &Top, stories: &[Story]) -> Result<Vec<Vec<usize>>> {
        let links = Links::load_or_fetch(
            &language_file(&self.links, month, wiki),
            groups::titles(stories),
            |titles| {
                eprintln!("{}: asking Wikipedia for links", wiki.code());
                let wikipedia = Wikipedia {
                    agent: agent(self.contact.get()),
                    url: format!("https://{}.wikipedia.org/w/api.php", wiki.code()),
                    pause: Duration::from_secs(1),
                };
                wikipedia.links_between(titles)
            },
        )?;
        Ok(groups::find(top, stories, &links))
    }

    /// Without an answer from the model the run goes on, so that somebody can still look at the stories.
    fn ask_for_review(
        &self,
        month: Month,
        wiki: Wiki,
        top: &Top,
        stories: &[Story],
        groups: &[Vec<usize>],
    ) -> Option<Review> {
        if !self.review {
            return None;
        }
        let question = review::question(top, stories, groups);
        let answer = review::load_or_ask(
            &language_file(&self.reviews, month, wiki),
            &self.model,
            &question,
            |question| {
                eprintln!("{}: asking {} to review the stories", wiki.code(), self.model);
                review::ask(&Ai::new(&self.model)?, question)
            },
        );
        // Only the outermost message: the details can quote titles.
        answer
            .inspect_err(|error| eprintln!("WARNING {}: the stories were not reviewed: {error}", wiki.code()))
            .ok()
    }
}

fn language_file(dir: &Path, month: Month, wiki: Wiki) -> PathBuf {
    dir.join(month.to_string()).join(format!("{}.json", wiki.code()))
}

const SHOWN_MEMBERS: usize = 8;

fn show_stories(wiki: Wiki, stories: &[Story], count: usize) {
    let largest = stories.iter().map(|story| story.members.len()).max().unwrap_or(0);
    println!("\n{}: {} stories, the largest has {largest} articles", wiki.code(), stories.len());
    for (index, story) in stories.iter().take(count).enumerate() {
        let titles: Vec<_> =
            story.members.iter().take(SHOWN_MEMBERS).map(|article| &*article.title).collect();
        println!(
            "{:>3}. +{} views on the best day, {} articles: {}",
            index + 1,
            story.strength,
            story.members.len(),
            titles.join(", ")
        );
    }
}

fn show_groups(stories: &[Story], groups: &[Vec<usize>]) {
    for group in groups {
        let leads: Vec<_> =
            group.iter().map(|&index| format!("{}. {}", index + 1, stories[index].lead().title)).collect();
        println!("     Group: {}", leads.join(", "));
    }
}

fn show_corrections(wiki: Wiki, reviewed: &Reviewed) {
    println!("\n{}: corrections by AI", wiki.code());
    for line in &reviewed.applied {
        println!("     {line}");
    }
    for line in &reviewed.rejected {
        println!("     REJECTED {line}");
    }
}

/// Documents with problems are written as well, so that somebody can look at them.
fn propose(month: Month, out: &Path, detection: &Detection) -> Result<()> {
    let manifest = detection.manifest(month)?;
    let mut proposals = Vec::new();
    for wiki in detection.languages(&manifest)? {
        let top = detection.read_top(month, wiki)?;
        let detected = detection.detect(month, wiki, &top)?;
        let mut proposal = proposal::build(&detection.extract(month), &manifest, wiki, &detected)?;
        let rejected = detected.reviewed.rejected.len();
        if rejected > 0 {
            eprintln!(
                "{month} {wiki}: {rejected} corrections by AI were rejected; `task stories` shows them"
            );
        }
        if detection.review && proposal.review.is_none() {
            proposal.problems.push("the stories were not reviewed".to_owned());
        }
        proposals.push((wiki, proposal));
    }
    let mut sound = true;
    for (wiki, proposal) in &proposals {
        let file = language_file(out, month, *wiki);
        proposal::save(&file, proposal)?;
        println!("{month} {}: {} stories in {}", wiki.code(), proposal.stories.len(), file.display());
        for problem in &proposal.problems {
            eprintln!("PROBLEM {month} {}: {problem}", wiki.code());
            sound = false;
        }
    }
    ensure!(sound, "{month} has problems and must not be published automatically");
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Extract { months, out, top, daily_top, min_views, connections, contact, languages } => {
            let options = Options {
                base_url: "https://dumps.wikimedia.org/other".to_owned(),
                out,
                top,
                daily_top,
                min_views,
                connections: connections.into(),
                chunk_size: 16 << 20,
                contact: contact.get().map(str::to_owned),
                languages: languages.list,
            };
            let failed = extract_months(&months, &options)?;
            ensure!(
                failed.is_empty(),
                "{} of {} months are missing; run the command again",
                failed.len(),
                months.len()
            );
        }
        Command::Stories { month, count, detection } => {
            let manifest = detection.manifest(month)?;
            for wiki in detection.languages(&manifest)? {
                let top = detection.read_top(month, wiki)?;
                let detected = detection.detect(month, wiki, &top)?;
                let reviewed = &detected.reviewed;
                if detected.review.is_some() {
                    show_corrections(wiki, reviewed);
                }
                show_stories(wiki, &reviewed.stories, count);
                show_groups(&reviewed.stories, &reviewed.groups);
            }
        }
        Command::Propose { month, out, detection } => propose(month, &out, &detection)?,
        Command::Schema => println!("{}", serde_json::to_string_pretty(&proposal::schema())?),
    }
    Ok(())
}
