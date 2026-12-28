use laravel::db::Json;
use laravel::model::model;
use wikirecap_shared_types::{Member, MemberClicks};

/// One story of a month after the review, if it has a page of its own.
#[model]
pub struct Story {
    pub id: i64,
    pub month_id: i64,
    /// The title of the first member, as in the data.
    pub lead: String,
    pub members: Json<Vec<Member>>,
    /// Clicks between the members, the strongest first. None in a month without a clickstream.
    pub clicks: Json<Vec<MemberClicks>>,
}
