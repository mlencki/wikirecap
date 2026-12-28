//! The whole program against a small fake of the Wikimedia server.

mod support;

use std::{
    collections::HashMap,
    fs::{self, File},
    io::Read,
    num::NonZero,
    path::Path,
    sync::atomic::Ordering,
};

use flate2::read::GzDecoder;
use support::{Files, Server, bzip2, gzip, serve, wikis};
use tempfile::TempDir;
use wikirecap_pipeline::{
    extract::{Options, Outcome, extract_month, extract_months},
    month::Month,
};

const PL: &str = "\
other-search\tCat\texternal\t90
Cat\tCafé\tlink\t12
Café\tCat\tother\t11
Niche\tCat\tlink\t15
Niche\tElsewhere\tlink\t99
Niche\tBot\tlink\t17
other-empty\tBot\texternal\t10
Wikipedia:Strona_główna\tCat\tlink\t50
other-search\tNiche\texternal\t10
other-search\tSpike\texternal\t40
Spike\tNiche\tlink\t13
";

const EN: &str = "\
other-search\tCat\texternal\t10
Cat\tDog\tlink\t20
";

const ES: &str = "\
other-search\tCafé\texternal\t30
Wikipedia:Portada\tCafé\tlink\t5
";

const VIEWS: &str = "\
de.wikipedia Katze 1 desktop 5 A5
en.wikipedia Cat 1 desktop 5 A5
en.wikipedia Dog 2 desktop 4 B4
es.wikipedia Café 9 mobile-web 30 A30
pl.wikipedia Bot 3 desktop 200000 A200000
pl.wikipedia Cat 4 desktop 20 A10B10
pl.wikipedia Cat 4 mobile-web 80 A80
pl.wikipedia Café 5 mobile-web 50 ^50
pl.wikipedia Niche 6 desktop 3 A3
pl.wikipedia Only_views 7 desktop 900 A900
pl.wikipedia Spike 8 mobile-web 40 E40
";

fn dumps() -> Files {
    dumps_with_views(VIEWS)
}

fn dumps_with_views(views: &str) -> Files {
    dumps_with(PL, views)
}

fn dumps_with(pl: &str, views: &str) -> Files {
    HashMap::from([
        ("/clickstream/2026-11/clickstream-enwiki-2026-11.tsv.gz".into(), gzip(EN)),
        ("/clickstream/2026-11/clickstream-eswiki-2026-11.tsv.gz".into(), gzip(ES)),
        ("/clickstream/2026-11/clickstream-plwiki-2026-11.tsv.gz".into(), gzip(pl)),
        ("/pageview_complete/monthly/2026/2026-11/pageviews-202611-user.bz2".into(), bzip2(views)),
    ])
}

fn options(server: &Server, out: &TempDir) -> Options {
    Options {
        base_url: server.url.clone(),
        out: out.path().to_path_buf(),
        top: NonZero::new(2).unwrap(),
        daily_top: 1,
        min_views: 1,
        connections: 3,
        chunk_size: 50, // far below the file sizes, so that chunks really have to be put together
        contact: None,
        languages: wikis(&["en", "pl"]),
    }
}

fn manifest(dir: &Path) -> serde_json::Value {
    serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap()
}

fn unzip(path: &Path) -> String {
    let mut text = String::new();
    GzDecoder::new(File::open(path).unwrap()).read_to_string(&mut text).unwrap();
    text
}

#[test]
fn turns_a_month_of_dumps_into_an_extract() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let outcome = extract_month("2026-11".parse().unwrap(), &options(&server, &out)).unwrap();
    assert_eq!(outcome, Outcome::Created);

    let month = out.path().join("2026-11");
    let zeros = |count: usize| ";0".repeat(count);
    // Spike is below the top 2 but was first on day 5. Bot is suspect, Niche is too small
    // and Only_views is not in the clickstream.
    assert_eq!(
        unzip(&month.join("pl-articles.tsv.gz")),
        format!(
            "title\tdaily\ttotal\tdesktop_share\tfrom_search\tfrom_empty\tfrom_internal\tfrom_external\tfrom_other\n\
             Cat\t90;10{}\t100\t0.2\t90\t0\t0\t0\t0\nCafé\t0{};50\t50\t0.0\t0\t0\t0\t0\t0\n\
             Spike\t0;0;0;0;40{}\t40\t0.0\t40\t0\t0\t0\t0\n",
            zeros(28),
            zeros(28),
            zeros(25)
        )
    );
    // Every transition with a kept article on either side, including those from niche articles.
    assert_eq!(
        unzip(&month.join("pl-transitions.tsv.gz")),
        "prev\tcurr\ttype\tn\nCafé\tCat\tother\t11\nCat\tCafé\tlink\t12\nNiche\tBot\tlink\t17\nNiche\tCat\tlink\t15\nSpike\tNiche\tlink\t13\n"
    );

    // Suspect articles are left out of the rankings but not lost.
    let suspects = unzip(&month.join("pl-suspects.tsv.gz"));
    let rows: Vec<&str> = suspects.lines().collect();
    assert_eq!(rows.len(), 2);
    assert!(rows[1].starts_with("Bot\t200000;0;"), "{suspects}");

    // Popular titles found in only one of the dumps, so that they can be matched later.
    assert_eq!(
        unzip(&month.join("pl-unmatched.tsv.gz")),
        format!(
            "title\tpage_id\tdaily\ttotal\tdesktop\tclicks\nOnly_views\t7\t900{}\t900\t900\t0\nElsewhere\t\t\t0\t0\t99\n",
            zeros(29)
        )
    );

    let manifest = manifest(&month);
    assert_eq!(
        (&manifest["month"], &manifest["days"], &manifest["settings"]["top"]),
        (&"2026-11".into(), &30.into(), &2.into())
    );
    let pl = &manifest["wikis"]["pl"];
    assert_eq!(pl["clickstream_rows"], 11);
    assert_eq!(pl["articles"], 6);
    assert_eq!(pl["transitions"], 6);
    assert_eq!(pl["kept_transitions"], 5);
    assert_eq!(pl["lowest_top_views"], 50);
    assert_eq!(manifest["sources"].as_array().unwrap().len(), 3);
}

#[test]
fn a_finished_month_is_not_downloaded_again() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let (month, mut options) = ("2026-11".parse().unwrap(), options(&server, &out));
    extract_month(month, &options).unwrap();
    let before = server.requests.load(Ordering::SeqCst);
    assert_eq!(extract_month(month, &options).unwrap(), Outcome::AlreadyDone);
    options.languages = wikis(&["pl"]);
    assert_eq!(
        extract_month(month, &options).unwrap(),
        Outcome::AlreadyDone,
        "it has more than is asked for"
    );
    assert_eq!(server.requests.load(Ordering::SeqCst), before);
}

#[test]
fn the_same_input_gives_identical_files() {
    let server = serve(dumps(), 0);
    let read = || {
        let out = TempDir::new().unwrap();
        extract_month("2026-11".parse().unwrap(), &options(&server, &out)).unwrap();
        ["pl-articles.tsv.gz", "pl-transitions.tsv.gz", "manifest.json"]
            .map(|name| fs::read(out.path().join("2026-11").join(name)).unwrap())
    };
    assert_eq!(read(), read());
}

#[test]
fn survives_temporary_server_errors() {
    let (server, out) = (serve(dumps(), 3), TempDir::new().unwrap());
    assert_eq!(extract_month("2026-11".parse().unwrap(), &options(&server, &out)).unwrap(), Outcome::Created);
}

#[test]
fn says_which_file_is_missing() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let error = extract_month("2026-12".parse().unwrap(), &options(&server, &out)).unwrap_err();
    let text = format!("{error:#}");
    assert!(text.contains("clickstream-enwiki-2026-12.tsv.gz") && text.contains("404"), "{text}");
}

type Damage = fn(&mut Vec<u8>);

#[test]
fn damaged_dumps_leave_no_extract_behind() {
    let cases: [(&str, &str, Damage); 3] = [
        ("pageviews-202611-user.bz2", "lbzip2 failed", |file| {
            file.truncate(file.len() - 20);
        }),
        ("pageviews-202611-user.bz2", "lbzip2 failed", |file| {
            let middle = file.len() / 2;
            file[middle] ^= 0xff;
        }),
        ("clickstream-plwiki-2026-11.tsv.gz", "cannot read the clickstream", |file| {
            file.truncate(file.len() - 10);
        }),
    ];
    for (name, cause, damage) in cases {
        let mut files = dumps();
        damage(files.iter_mut().find(|(path, _)| path.ends_with(name)).unwrap().1);
        let (server, out) = (serve(files, 0), TempDir::new().unwrap());
        let error = extract_month("2026-11".parse().unwrap(), &options(&server, &out)).unwrap_err();
        let error = format!("{error:#}");
        assert!(error.contains(name) && error.contains(cause), "{error}");
        assert!(!out.path().join("2026-11").exists());
    }
}

/// A packed dump can be several packed files, one after another.
#[test]
fn every_part_of_a_packed_dump_is_read() {
    let mut files = dumps();
    for (path, file) in &mut files {
        if path.contains("clickstream-pl") {
            file.extend(gzip("other-search\tDog\texternal\t10\n"));
        } else if path.contains("pageviews") {
            file.extend(bzip2("pl.wikipedia Zebra 9 desktop 1 A1\n"));
        }
    }
    let (server, out) = (serve(files, 0), TempDir::new().unwrap());
    extract_month("2026-11".parse().unwrap(), &options(&server, &out)).unwrap();
    let manifest = manifest(&out.path().join("2026-11"));
    assert_eq!(
        (&manifest["wikis"]["pl"]["clickstream_rows"], &manifest["pageviews_rows"]),
        (&12.into(), &10.into())
    );
}

#[test]
fn a_month_without_data_is_not_accepted() {
    let (clickstream, pageviews) = ("clickstream-plwiki-2026-11.tsv.gz", "pageviews-202611-user.bz2");
    // Rows of both languages, but for pl none of an article.
    let no_articles = "en.wikipedia Cat 1 desktop 5 A5\npl.wikipedia Only_views 7 desktop 900 A900\n";
    for (name, content, cause) in [
        (clickstream, vec![], "cannot read the clickstream"),
        (clickstream, gzip(""), "no valid rows of pl"),
        (pageviews, vec![], "lbzip2 failed"),
        (pageviews, bzip2(""), "no valid rows of en"),
        (pageviews, bzip2(no_articles), "no views found for any pl article"),
    ] {
        let mut files = dumps();
        *files.iter_mut().find(|(path, _)| path.ends_with(name)).unwrap().1 = content;
        let (server, out) = (serve(files, 0), TempDir::new().unwrap());
        let error = extract_month("2026-11".parse().unwrap(), &options(&server, &out)).unwrap_err();
        assert!(format!("{error:#}").contains(cause), "{error:#}");
        assert!(!out.path().join("2026-11").exists());
    }
}

#[test]
fn one_bad_month_does_not_stop_the_others() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let months = ["2026-12", "2026-11"].map(|text| text.parse().unwrap());
    let failed = extract_months(&months, &options(&server, &out)).unwrap();
    assert_eq!(failed, months[..1]);
    assert!(out.path().join("2026-11/manifest.json").exists());
}

#[test]
fn gives_up_when_every_month_fails() {
    let (server, out) = (serve(Files::new(), 0), TempDir::new().unwrap());
    let months = ["2026-01", "2026-02", "2026-03", "2026-04", "2026-05"].map(|text| text.parse().unwrap());
    assert_eq!(extract_months(&months, &options(&server, &out)).unwrap(), months);
    // Each month asks for the clickstream of both languages and, as neither exists, for the pageviews.
    assert_eq!(server.requests.load(Ordering::SeqCst), 3 * 3, "only three months should be tried");
}

#[test]
fn only_failures_without_another_month_between_them_are_in_a_row() {
    let dumps_of = |month: &str| {
        let rename = |path: String| path.replace("2026-11", month).replace("202611", &month.replace('-', ""));
        dumps().into_iter().map(move |(path, file)| (rename(path), file)).collect::<Files>()
    };
    let mut files = dumps_of("2026-03");
    files.retain(|path, _| path.contains("pageviews")); // without a clickstream the month is skipped
    files.extend(dumps_of("2026-06"));
    files.extend(dumps_of("2026-09"));
    let (server, out) = (serve(files, 0), TempDir::new().unwrap());
    let options = options(&server, &out);
    let months: Vec<Month> = (1..=9).map(|month| format!("2026-0{month}").parse().unwrap()).collect();
    assert_eq!(extract_month(months[5], &options).unwrap(), Outcome::Created);

    let failed = extract_months(&months, &options).unwrap();
    assert_eq!(failed, [months[0], months[1], months[3], months[4], months[6], months[7]]);
    assert!(out.path().join("2026-09").exists());
}

fn error_for(views: &str) -> String {
    let (server, out) = (serve(dumps_with_views(views), 0), TempDir::new().unwrap());
    let error = extract_month("2026-11".parse().unwrap(), &options(&server, &out)).unwrap_err();
    assert!(!out.path().join("2026-11").exists());
    format!("{error:#}")
}

#[test]
fn refuses_a_dump_that_lists_a_title_in_two_places() {
    let error = error_for(&format!("{VIEWS}pl.wikipedia Cat 4 mobile-app 7 C7\n"));
    assert!(error.contains("Cat is listed twice"), "{error}");
}

#[test]
fn refuses_a_dump_with_many_malformed_rows() {
    let error = error_for(&VIEWS.replace("mobile-web", "renamed"));
    assert!(error.contains("3 of 7 rows of pl are malformed"), "{error}");
}

/// Counted together with a large language, the malformed rows would be few.
#[test]
fn refuses_many_malformed_rows_of_a_small_language_beside_a_large_one() {
    let many = "en.wikipedia Zebra 9 desktop 5 A5\n".repeat(5000);
    let error = error_for(&(many + &VIEWS.replace("mobile-web", "renamed")));
    assert!(error.contains("3 of 7 rows of pl are malformed"), "{error}");
}

#[test]
fn records_days_without_any_views() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    extract_month("2026-11".parse().unwrap(), &options(&server, &out)).unwrap();
    let manifest = manifest(&out.path().join("2026-11"));
    let empty: Vec<u64> = serde_json::from_value(manifest["wikis"]["pl"]["empty_days"].clone()).unwrap();
    let expected: Vec<u64> = (1..=30).filter(|day| ![1, 2, 5, 30].contains(day)).collect();
    assert_eq!(empty, expected);
}

#[test]
fn does_not_mix_extracts_made_with_different_settings() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let (month, mut options) = ("2026-11".parse().unwrap(), options(&server, &out));
    extract_month(month, &options).unwrap();
    options.daily_top = 5;
    for languages in [&["en", "pl"][..], &["es"]] {
        options.languages = wikis(languages);
        let error = format!("{:#}", extract_month(month, &options).unwrap_err());
        assert!(error.contains("different settings"), "{error}");
    }
}

#[test]
fn replaces_what_an_interrupted_run_left_behind() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let leftover = out.path().join(".unfinished-2026-11");
    fs::create_dir(&leftover).unwrap();
    fs::write(leftover.join("junk"), "").unwrap();
    extract_month("2026-11".parse().unwrap(), &options(&server, &out)).unwrap();
    assert!(!leftover.exists());
    assert!(!out.path().join("2026-11/junk").exists());
}

#[test]
fn only_one_run_at_a_time() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let lock = File::create(out.path().join(".lock")).unwrap();
    lock.try_lock().unwrap();
    assert!(extract_months(&[], &options(&server, &out)).is_err());
    // Closing the file is not enough: a process that another test is just starting may have a copy of it.
    lock.unlock().unwrap();
    assert!(extract_months(&[], &options(&server, &out)).is_ok());
}

/// Title and total views of every kept PL article.
fn pl_totals(clickstream: &str, views: &str) -> Vec<(String, String)> {
    let views = format!("en.wikipedia Cat 1 desktop 5 A5\n{views}");
    let (server, out) = (serve(dumps_with(clickstream, &views), 0), TempDir::new().unwrap());
    extract_month("2026-11".parse().unwrap(), &options(&server, &out)).unwrap();
    let articles = unzip(&out.path().join("2026-11/pl-articles.tsv.gz"));
    let rows = articles.lines().skip(1).map(|line| line.split('\t').collect::<Vec<_>>());
    rows.map(|row| (row[0].to_owned(), row[2].to_owned())).collect()
}

#[test]
fn a_renamed_article_keeps_the_views_of_its_old_title() {
    let totals = pl_totals(
        "other-search\tCat\texternal\t105\n",
        "pl.wikipedia Cat 4 desktop 10 ^10\n\
         pl.wikipedia Kitten 4 desktop 90 A90\n\
         pl.wikipedia Kitten null mobile-app 5 B5\n",
    );
    assert_eq!(totals, [("Cat".into(), "105".into())]);
}

#[test]
fn an_old_title_can_belong_to_a_new_article() {
    let totals = pl_totals(
        "other-search\tCat\texternal\t100\nother-search\tKitten\texternal\t20\n",
        "pl.wikipedia Cat 4 desktop 10 ^10\n\
         pl.wikipedia Kitten 4 desktop 90 A90\n\
         pl.wikipedia Kitten 9 desktop 20 ^20\n",
    );
    assert_eq!(totals, [("Cat".into(), "100".into()), ("Kitten".into(), "20".into())]);
}

#[test]
fn matches_titles_with_quotes_in_both_spellings() {
    let plain = r#"The_"Big"_Cat"#;
    let escaped = r#""The_\"Big\"_Cat""#;
    for clicks in [plain, escaped] {
        for views in [plain, escaped] {
            let totals = pl_totals(
                &format!("other-search\t{clicks}\texternal\t10\n"),
                &format!("pl.wikipedia {views} 4 desktop 10 A10\n"),
            );
            assert_eq!(totals, [(plain.into(), "10".into())], "{clicks} and {views}");
        }
    }
}

#[test]
fn extracts_only_the_chosen_languages() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let mut options = options(&server, &out);
    options.languages = wikis(&["es"]);
    assert_eq!(extract_month("2026-11".parse().unwrap(), &options).unwrap(), Outcome::Created);

    let month = out.path().join("2026-11");
    let articles = unzip(&month.join("es-articles.tsv.gz"));
    assert!(articles.lines().nth(1).unwrap().starts_with("Café\t30;"), "{articles}");
    assert!(!month.join("pl-articles.tsv.gz").exists());
    let manifest = manifest(&month);
    assert_eq!(manifest["wikis"].as_object().unwrap().keys().collect::<Vec<_>>(), ["es"]);
    assert_eq!(manifest["wikis"]["es"]["clickstream_rows"], 2);
    assert_eq!(manifest["pageviews_rows"], 1);
}

#[test]
fn adds_a_language_to_a_finished_month_without_touching_the_others() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let (month, mut options) = ("2026-11".parse().unwrap(), options(&server, &out));
    extract_month(month, &options).unwrap();
    let dir = out.path().join("2026-11");
    let files = |dir: &Path| {
        let mut names: Vec<_> = fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path()).collect();
        names.sort();
        names.into_iter().map(|path| (path.clone(), fs::read(path).unwrap())).collect::<Vec<_>>()
    };
    let before = files(&dir);
    let manifest_before = manifest(&dir);

    options.languages = wikis(&["es"]);
    assert_eq!(extract_month(month, &options).unwrap(), Outcome::Created);

    let after = files(&dir);
    for (path, content) in &before {
        if !path.ends_with("manifest.json") {
            assert!(after.contains(&(path.clone(), content.clone())), "{} changed", path.display());
        }
    }
    assert!(dir.join("es-articles.tsv.gz").exists());
    let manifest = manifest(&dir);
    for code in ["en", "pl"] {
        assert_eq!(manifest["wikis"][code], manifest_before["wikis"][code], "{code}");
    }
    assert_eq!(manifest["wikis"]["es"]["clickstream_rows"], 2);
    assert_eq!(manifest["settings"], manifest_before["settings"]);
    // The rows of each run are added up; the pageviews file is listed once.
    let rows = |manifest: &serde_json::Value| manifest["pageviews_rows"].as_u64().unwrap();
    assert_eq!(rows(&manifest), rows(&manifest_before) + 1);
    let sources: Vec<_> =
        manifest["sources"].as_array().unwrap().iter().map(|file| file["url"].clone()).collect();
    assert_eq!(sources.len(), 4, "{sources:?}");
    assert!(!out.path().join(".unfinished-2026-11").exists());
}

/// The files were moved in, but the run ended before the manifest was replaced.
#[test]
fn adds_a_language_again_when_the_last_run_was_interrupted() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let (month, mut options) = ("2026-11".parse().unwrap(), options(&server, &out));
    extract_month(month, &options).unwrap();
    let dir = out.path().join("2026-11");
    fs::write(dir.join("es-articles.tsv.gz"), "half a file").unwrap();

    options.languages = wikis(&["es"]);
    assert_eq!(extract_month(month, &options).unwrap(), Outcome::Created);
    assert!(unzip(&dir.join("es-articles.tsv.gz")).contains("Café\t30;"));
    assert_eq!(manifest(&dir)["wikis"].as_object().unwrap().len(), 3);
}

#[test]
fn skips_a_language_without_a_clickstream() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let mut options = options(&server, &out);
    options.languages = wikis(&["en", "nl", "pl"]);
    assert_eq!(extract_month("2026-11".parse().unwrap(), &options).unwrap(), Outcome::Created);
    let manifest = manifest(&out.path().join("2026-11"));
    assert_eq!(manifest["wikis"].as_object().unwrap().keys().collect::<Vec<_>>(), ["en", "pl"]);
}

#[test]
fn skips_a_month_without_a_clickstream_of_any_chosen_language() {
    let (server, out) = (serve(dumps(), 0), TempDir::new().unwrap());
    let mut options = options(&server, &out);
    options.languages = wikis(&["nl"]);
    let months = ["2026-11".parse().unwrap()];
    assert_eq!(extract_month(months[0], &options).unwrap(), Outcome::Skipped);
    assert!(!out.path().join("2026-11").exists());
    assert!(extract_months(&months, &options).unwrap().is_empty(), "a skipped month is not a failure");
}
