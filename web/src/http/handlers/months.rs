use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::Serialize;
use ts_rs::TS;

use crate::http::handlers::shared::{Common, address_of, around, heading, list, preview, shown};
use crate::languages::HOME;
use crate::models::Month;
use crate::plain::{Item, List, Plain};
use crate::stories::{Opens, StoredStory, Title, content, opens_in_month};
use crate::text::{language_name, month_name};

#[derive(Serialize, TS)]
pub struct MonthPage {
    #[serde(flatten)]
    common: Common,
    stories: Vec<StoryInMonth>,
}

#[derive(Serialize, TS)]
struct StoryInMonth {
    /// Related stories have the same number.
    group: Option<usize>,
    titles: Vec<Title>,
    /// What each of its titles opens.
    opens: Opens,
}

/// The home address of the site: the newest published month.
pub async fn index() -> laravel::Result<Redirect> {
    let newest = Month::public_months(HOME).await?.pop().or_abort(404)?;
    Ok(Redirect::to(format!("/{HOME}/{newest}")))
}

pub async fn show(lang: &'static str, month: String) -> laravel::Result<Page> {
    let (common, stored) = shown(lang, &month).await?;
    let kind = stored.kind()?;
    let stories: Vec<StoryInMonth> = stored
        .overview()
        .await?
        .into_iter()
        .map(|StoredStory { group, titles }| StoryInMonth {
            group,
            opens: opens_in_month(kind, titles.len()),
            titles,
        })
        .collect();
    let leads: Vec<_> = stories.iter().map(|story| story.titles[0].title.clone()).collect();
    head::merge(
        Head::new()
            // Short enough for results (about 60 characters), with the words people search for.
            .title(format!("Most read on {} Wikipedia, {}", language_name(lang), month_name(&month)))
            .og_image(preview(format!("/pictures/{lang}/{month}"), &leads))
            .description(format!(
                "The {} of {} on the {} Wikipedia: {}.",
                content(kind),
                month_name(&month),
                language_name(lang),
                list(&leads, 4)
            )),
    );
    let page = MonthPage { common, stories };
    let plain = plain(&page);
    Ok(inertia::render("Month", page).with_view_data("plain", plain))
}

fn plain(page: &MonthPage) -> Plain {
    let Common { month, lang, .. } = &page.common;
    let items = page
        .stories
        .iter()
        .map(|story| {
            let lead = &story.titles[0];
            let href = address_of(story.opens, lang, month, &lead.title, &lead.title);
            let mut item = Item::new(&lead.title, Some(href), lead.views, "views");
            item.more = story.titles[1..]
                .iter()
                .map(|title| Item::new(&title.title, None, title.views, "views"))
                .collect();
            item
        })
        .collect();
    Plain {
        home: format!("/{lang}/{month}"),
        heading: heading(month, None),
        lang: lang.clone(),
        links: around(&page.common),
        lists: vec![List { heading: None, items }],
    }
}
