//! Turns Wikimedia's monthly dumps into small extracts, and the extracts into stories.
//! The rules are in `docs/data.md`.

pub mod ai;
pub mod clickstream;
pub mod communities;
pub mod decompress;
pub mod download;
pub mod extract;
pub mod groups;
pub mod join;
pub mod links;
pub mod manifest;
pub mod month;
pub mod pageviews;
pub mod proposal;
pub mod ranking;
pub mod review;
mod saved;
pub mod stories;
pub mod tables;
pub mod timing;
pub mod titles;
pub mod top;
pub mod wiki;
