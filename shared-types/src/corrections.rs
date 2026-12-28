//! How the corrections of a review change the stories. The website and `task stories` must show the same, so the
//! rules are here once; they are described in `docs/data.md`, step 4.

use std::collections::HashSet;

use crate::Review;

/// Only the strongest stories are grouped, reviewed and sent to the website.
pub const STORIES: usize = 30;

/// The result of [`apply`].
#[derive(Debug)]
pub struct Corrected<T> {
    /// The given stories in their order, then the parts that were split off.
    pub stories: Vec<Story<T>>,
    /// What was changed, to be printed.
    pub applied: Vec<String>,
    /// Corrections that do not fit the stories, and why.
    pub rejected: Vec<String>,
}

#[derive(Debug)]
pub struct Story<T> {
    pub members: Vec<T>,
    /// Related stories have the same number. A story without relatives has a number of its own.
    pub group: usize,
}

/// Applies the corrections that fit. The first member of a story gives it its name. As in the document, groups
/// give stories by their number, counted from 1.
#[must_use]
pub fn apply<T: Copy>(
    stories: Vec<Vec<T>>,
    groups: &[Vec<usize>],
    review: &Review,
    title: impl Fn(&T) -> &str,
) -> Corrected<T> {
    let reviewed = 1..=stories.len().min(STORIES);
    let names: Vec<String> = stories
        .iter()
        .map(|members| members.first().map_or_default(&title).to_owned())
        .collect();
    let mut parts = stories;
    let mut group_of: Vec<usize> = (0..parts.len()).collect();
    let (mut applied, mut rejected) = (Vec::new(), Vec::new());

    for group in groups {
        if group.iter().all(|number| reviewed.contains(number)) {
            for number in group {
                merge(&mut group_of, group[0] - 1, number - 1);
            }
        }
    }

    // Groups come first: they are about the stories as the model saw them.
    for join in &review.groups {
        let all_known = join.stories.iter().all(|number| reviewed.contains(number));
        let different: HashSet<_> = join.stories.iter().collect();
        if !all_known || different.len() < 2 {
            rejected.push(format!(
                "group {:?}: needs two known stories ({})",
                join.stories, join.reason
            ));
            continue;
        }
        for number in &join.stories {
            merge(&mut group_of, join.stories[0] - 1, number - 1);
        }
        let joined: Vec<_> = join
            .stories
            .iter()
            .map(|number| names[number - 1].as_str())
            .collect();
        applied.push(format!("group {}: {}", joined.join(" + "), join.reason));
    }

    for split in &review.splits {
        let titles = split.articles.join(", ");
        if !reviewed.contains(&split.story) {
            rejected.push(format!("split {titles}: there is no story {}", split.story));
            continue;
        }
        let story = split.story - 1;
        let (leaving, staying): (Vec<T>, Vec<T>) = parts[story]
            .iter()
            .partition(|member| split.articles.iter().any(|left| left == title(member)));
        let all_known = split
            .articles
            .iter()
            .all(|left| leaving.iter().any(|member| left == title(member)));
        if !all_known || leaving.is_empty() || staying.is_empty() {
            rejected.push(format!(
                "split {titles}: does not fit story {} ({})",
                names[story], split.reason
            ));
            continue;
        }
        // The group belongs to the part that keeps the article the story was named after, unless that
        // article is alone there: then only the other part is still a story.
        let name_leaves = leaving.iter().any(|member| title(member) == names[story]);
        let new_group = group_of.len();
        if leaving.len() > 1 && (name_leaves || staying.len() == 1) {
            group_of.push(group_of[story]);
            group_of[story] = new_group;
        } else {
            group_of.push(new_group);
        }
        parts[story] = staying;
        parts.push(leaving);
        applied.push(format!(
            "split {titles} from {}: {}",
            names[story], split.reason
        ));
    }

    let stories = parts
        .into_iter()
        .zip(group_of)
        .map(|(members, group)| Story { members, group })
        // One article is not a story.
        .filter(|story| story.members.len() > 1)
        .collect();
    Corrected {
        stories,
        applied,
        rejected,
    }
}

/// Puts everything in the group of story `b` into the group of story `a`.
pub fn merge(group_of: &mut [usize], a: usize, b: usize) {
    let (kept, replaced) = (group_of[a], group_of[b]);
    for group in group_of {
        if *group == replaced {
            *group = kept;
        }
    }
}
