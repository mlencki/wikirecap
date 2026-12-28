use std::{collections::HashMap, fs::File, path::Path};

use anyhow::{Context, Result, ensure};
use csv::StringRecord;
use serde::{Deserialize, de::DeserializeOwned};

use crate::decompress;

/// The month's most read articles of one language and the clicks between them.
#[derive(Debug)]
pub struct Top {
    pub articles: Vec<Article>,
    pub clicks: Vec<Clicks>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Article {
    pub title: String,
    pub daily: Vec<u64>,
    pub total: u64,
}

/// Articles are given by their position in [`Top::articles`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clicks {
    pub from: usize,
    pub to: usize,
    pub count: u64,
}

#[derive(Deserialize)]
struct ArticleRow {
    title: String,
    daily: String,
    total: u64,
}

#[derive(Deserialize)]
pub(crate) struct TransitionRow {
    pub prev: String,
    pub curr: String,
    /// As in the dump. Sums of larger numbers might not fit into 64 bits.
    pub n: u32,
}

impl Top {
    /// Reads the extract of one month. Its first `limit` articles are the month's most read ones;
    /// those after them were popular for a single day.
    pub fn read(dir: &Path, lang: &str, limit: usize) -> Result<Self> {
        let mut articles = Vec::new();
        read_table(&dir.join(format!("{lang}-articles.tsv.gz")), |row: ArticleRow| {
            if articles.len() < limit {
                let daily = row.daily.split(';').map(str::parse).collect::<Result<_, _>>()?;
                articles.push(Article { title: row.title, daily, total: row.total });
            }
            Ok(())
        })?;
        ensure!(!articles.is_empty(), "no {lang} articles in {}", dir.display());

        let positions: HashMap<&str, usize> =
            articles.iter().enumerate().map(|(index, article)| (article.title.as_str(), index)).collect();
        let mut clicks = Vec::new();
        read_table(&dir.join(format!("{lang}-transitions.tsv.gz")), |row: TransitionRow| {
            let ends = (positions.get(row.prev.as_str()), positions.get(row.curr.as_str()));
            if let (Some(&from), Some(&to)) = ends {
                clicks.push(Clicks { from, to, count: row.n.into() });
            }
            Ok(())
        })?;
        Ok(Self { articles, clicks })
    }
}

pub(crate) fn read_table<R: DeserializeOwned>(
    path: &Path,
    mut visit: impl FnMut(R) -> Result<()>,
) -> Result<()> {
    let file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    // Quotes are ordinary characters of a title.
    let mut table =
        csv::ReaderBuilder::new().delimiter(b'\t').quoting(false).from_reader(decompress::gzip(file));
    let headers = table.headers().with_context(|| format!("cannot read {}", path.display()))?.clone();
    for (index, row) in table.byte_records().enumerate() {
        // The dumps do not promise valid UTF-8. One damaged title must not make the month unreadable.
        row.map(StringRecord::from_byte_record_lossy)
            .and_then(|row| row.deserialize(Some(&headers)))
            .map_err(Into::into)
            .and_then(&mut visit)
            .with_context(|| format!("cannot read row {} of {}", index + 1, path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::{Compression, write::GzEncoder};
    use tempfile::TempDir;

    use super::*;

    fn write(dir: &TempDir, name: &str, text: impl AsRef<[u8]>) {
        let mut file = GzEncoder::new(File::create(dir.path().join(name)).unwrap(), Compression::fast());
        file.write_all(text.as_ref()).unwrap();
        file.finish().unwrap();
    }

    const ARTICLES: &str = "title\tdaily\ttotal\tdesktop_share\n\
        \"Big\"_Cat\t1;9\t10\t0.2\nDog\t4;4\t8\t0.2\nOne_day\t0;7\t7\t0.2\n";

    #[test]
    fn reads_the_monthly_top_and_the_clicks_inside_it() {
        let dir = TempDir::new().unwrap();
        write(&dir, "en-articles.tsv.gz", ARTICLES);
        write(
            &dir,
            "en-transitions.tsv.gz",
            "prev\tcurr\ttype\tn\n\"Big\"_Cat\tDog\tlink\t12\nDog\tOne_day\tlink\t13\nOther\tDog\tlink\t14\n",
        );
        let top = Top::read(dir.path(), "en", 2).unwrap();
        assert_eq!(
            top.articles,
            [
                Article { title: "\"Big\"_Cat".into(), daily: vec![1, 9], total: 10 },
                Article { title: "Dog".into(), daily: vec![4, 4], total: 8 }
            ]
        );
        assert_eq!(top.clicks, [Clicks { from: 0, to: 1, count: 12 }]);
    }

    #[test]
    fn a_title_in_invalid_utf_8_does_not_make_the_month_unreadable() {
        let dir = TempDir::new().unwrap();
        write(&dir, "en-articles.tsv.gz", b"title\tdaily\ttotal\nC\xff\xfet\t1\t1\nCat\t1\t1\n");
        write(&dir, "en-transitions.tsv.gz", "prev\tcurr\ttype\tn\n");
        assert_eq!(Top::read(dir.path(), "en", 2).unwrap().articles[1].title, "Cat");
    }

    #[test]
    fn says_which_file_cannot_be_used() {
        let dir = TempDir::new().unwrap();
        let error = format!("{:#}", Top::read(dir.path(), "en", 2).unwrap_err());
        assert!(error.contains("en-articles.tsv.gz"), "{error}");
        write(&dir, "en-articles.tsv.gz", "title\tdaily\ttotal\nCat\tx\t10\n");
        let error = format!("{:#}", Top::read(dir.path(), "en", 2).unwrap_err());
        assert!(error.contains("row 1 of") && error.contains("en-articles.tsv.gz"), "{error}");
    }
}
