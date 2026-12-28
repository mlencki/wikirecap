use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::Serialize;
use ts_rs::TS;

use crate::http::handlers::shared::{
    Common, around, article_address, crumbs, heading, on_wikipedia, preview, shown, story_address,
};
use crate::plain::{Item, Link, List, Plain};
use crate::stories::{IN_STORY, Title, has_articles};
use crate::text::{month_name, readable};

#[derive(Serialize, TS)]
pub struct ArticlePage {
    #[serde(flatten)]
    common: Common,
    lead: String,
    /// Titles of the story: these open here, every other title opens on Wikipedia.
    story: Vec<String>,
    title: Title,
    sources: Sources,
    incoming: Vec<Transition>,
    outgoing: Vec<Transition>,
}

/// Where readers came from, other than other articles.
#[derive(Serialize, TS)]
struct Sources {
    search: u64,
    external: u64,
    /// Other Wikimedia pages.
    internal: u64,
    /// No address, or one that is not known.
    unknown: u64,
}

#[derive(Serialize, TS)]
struct Transition {
    title: String,
    clicks: u64,
}

pub async fn show(lang: &'static str, month: String, lead: String, article: String) -> laravel::Result<Page> {
    let (common, stored) = shown(lang, &month).await?;
    if !has_articles(stored.kind()?) {
        return Err(laravel::abort(404));
    }
    let members = stored.story(&lead).await?.members;
    let member = members.iter().find(|member| member.title == article).or_abort(404)?;
    let page = ArticlePage {
        common,
        lead: readable(&lead),
        story: members.iter().take(IN_STORY).map(|member| readable(&member.title)).collect(),
        title: Title::from(member),
        sources: Sources {
            search: member.sources.search,
            external: member.sources.external,
            internal: member.sources.internal,
            unknown: member.sources.empty + member.sources.other,
        },
        incoming: transitions(&member.incoming),
        outgoing: transitions(&member.outgoing),
    };
    let name = &page.title.title;
    let story = story_address(lang, &month, &lead);
    let address = article_address(&story, &article);
    head::merge(
        Head::new()
            .title(format!("{name}: where its readers came from, {}", month_name(&month)))
            .canonical_url(&address)
            .schema(crumbs(lang, &month, &[(&page.lead, &story), (name, &address)]))
            .og_image(preview(format!("/pictures{story}"), &page.story))
            .description(description(&page)),
    );
    let plain = plain(&page, &story);
    Ok(inertia::render("Article", page).with_view_data("plain", plain))
}

/// Results show about 160 characters, so two names on each side.
fn description(page: &ArticlePage) -> String {
    let names = |list: &[Transition]| {
        list.iter().take(2).map(|transition| transition.title.as_str()).collect::<Vec<_>>().join(", ")
    };
    let mut description =
        format!("In {} readers came to {}", month_name(&page.common.month), page.title.title);
    if !page.incoming.is_empty() {
        description += &format!(" from {}", names(&page.incoming));
    }
    if !page.outgoing.is_empty() {
        description += &format!(", and went on to {}", names(&page.outgoing));
    }
    description + "."
}

fn plain(page: &ArticlePage, story: &str) -> Plain {
    let Common { month, lang, .. } = &page.common;
    let name = &page.title.title;
    // As on the page: an article of the story opens its own view, any other opens Wikipedia.
    let item = |Transition { title, clicks }: &Transition| {
        let href = if page.story.contains(title) {
            article_address(story, title)
        } else {
            on_wikipedia(lang, title)
        };
        Item::new(title, Some(href), *clicks, "clicks")
    };
    let mut came: Vec<Item> = page.incoming.iter().map(item).collect();
    for (label, clicks) in [
        ("Search engines", page.sources.search),
        ("Other websites", page.sources.external),
        ("Other Wikimedia sites", page.sources.internal),
        ("Unknown", page.sources.unknown),
    ] {
        if clicks > 0 {
            came.push(Item::english(label, clicks, "clicks"));
        }
    }
    let mut links = vec![Link::new("Back to the story", story)];
    links.extend(around(&page.common));
    let itself = Item::new(name, Some(on_wikipedia(lang, name)), page.title.views, "views");
    Plain {
        home: format!("/{lang}/{month}"),
        heading: heading(month, Some(name)),
        lang: lang.clone(),
        links,
        lists: vec![
            List { heading: None, items: vec![itself] },
            List { heading: Some("Where readers came from".into()), items: came },
            List {
                heading: Some("Where readers went".into()),
                items: page.outgoing.iter().map(item).collect(),
            },
        ],
    }
}

fn transitions(list: &[wikirecap_shared_types::Transition]) -> Vec<Transition> {
    list.iter()
        .map(|transition| Transition { title: readable(&transition.title), clicks: transition.clicks })
        .collect()
}
