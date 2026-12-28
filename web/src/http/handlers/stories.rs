use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use serde::Serialize;
use ts_rs::TS;

use crate::http::handlers::shared::{
    Common, address_of, around, crumbs, heading, list, preview, shown, story_address,
};
use crate::plain::{Item, Link, List, Plain};
use crate::stories::{IN_STORY, Opens, Title, bond, opens_in_story};
use crate::text::{language_name, month_name, readable};

#[derive(Serialize, TS)]
pub struct StoryPage {
    #[serde(flatten)]
    common: Common,
    titles: Vec<Title>,
    clicks: Vec<Clicks>,
    /// What each of its titles opens.
    opens: Opens,
}

#[derive(Serialize, TS)]
struct Clicks {
    from: String,
    to: String,
    clicks: u64,
}

pub async fn show(lang: &'static str, month: String, lead: String) -> laravel::Result<Page> {
    let (common, stored) = shown(lang, &month).await?;
    let story = stored.story(&lead).await?;
    let kind = stored.kind()?;
    let bond = bond(kind);
    let members = &story.members;
    let clicks = story
        .clicks
        .iter()
        .filter(|pair| pair.from < IN_STORY && pair.to < IN_STORY)
        .map(|pair| Clicks {
            from: readable(&members[pair.from].title),
            to: readable(&members[pair.to].title),
            clicks: pair.clicks,
        })
        .collect();
    let story_titles: Vec<_> = members.iter().map(|member| readable(&member.title)).collect();
    let others = &story_titles[1..];
    let address = story_address(lang, &month, &lead);
    let name = readable(&lead);
    head::merge(
        Head::new()
            .title(format!("{name} {}, {}", bond.title, month_name(&month)))
            // The same story answers to `(` and to `%28`.
            .canonical_url(&address)
            .schema(crumbs(lang, &month, &[(&name, &address)]))
            .og_image(preview(format!("/pictures{address}"), &story_titles))
            .description(format!(
                "{} {name} on the {} Wikipedia in {}: {}.",
                bond.description,
                language_name(lang),
                month_name(&month),
                list(others, 4)
            )),
    );
    let page = StoryPage {
        common,
        titles: members.iter().take(IN_STORY).map(Title::from).collect(),
        clicks,
        opens: opens_in_story(kind),
    };
    let plain = plain(&page, &name);
    Ok(inertia::render("Story", page).with_view_data("plain", plain))
}

fn plain(page: &StoryPage, lead: &str) -> Plain {
    let Common { month, lang, .. } = &page.common;
    let articles = page
        .titles
        .iter()
        .map(|title| {
            let href = address_of(page.opens, lang, month, lead, &title.title);
            Item::new(&title.title, Some(href), title.views, "views")
        })
        .collect();
    let flows = page
        .clicks
        .iter()
        .map(|pair| Item::english(format!("From {} to {}", pair.from, pair.to), pair.clicks, "clicks"))
        .collect();
    let mut links = vec![Link::new("All stories", format!("/{lang}/{month}"))];
    links.extend(around(&page.common));
    Plain {
        home: format!("/{lang}/{month}"),
        heading: heading(month, Some(lead)),
        lang: lang.clone(),
        links,
        lists: vec![
            List { heading: None, items: articles },
            List { heading: Some("Clicks between the articles".into()), items: flows },
        ],
    }
}
