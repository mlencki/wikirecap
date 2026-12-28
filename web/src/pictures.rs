//! The pictures that link previews show for a month or a story: its most read titles, in the type of the site.

#![expect(clippy::cast_precision_loss, reason = "a picture needs no more than seven digits")]

use std::sync::{Arc, LazyLock};

use resvg::{tiny_skia, usvg};

pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 630;

const MARGIN: f32 = 64.0;
const TOP: f32 = 140.0;
const BOTTOM: f32 = 520.0;
const INK: &str = "#202122";
const FADED: &str = "#54595d";
const MOST: usize = 8;

/// Loaded once, on the first picture.
static FONTS: LazyLock<usvg::FontdbResolver> = LazyLock::new(|| {
    usvg::FontdbResolver::new(|| {
        let mut fonts = usvg::fontdb::Database::new();
        for data in [
            include_bytes!("../resources/fonts/source-serif-4-400.ttf").as_slice(),
            include_bytes!("../resources/fonts/source-serif-4-600.ttf").as_slice(),
            include_bytes!("../resources/fonts/inter-tight-400.ttf").as_slice(),
            include_bytes!("../resources/fonts/inter-tight-600.ttf").as_slice(),
        ] {
            fonts.load_font_data(data.to_vec());
        }
        Arc::new(fonts)
    })
});

#[derive(PartialEq)]
pub struct TitleWithViews {
    pub title: String,
    pub views: u64,
}

/// What the picture says besides the titles.
#[derive(PartialEq)]
pub struct Words {
    /// `November 2026`, or a year.
    pub when: String,
    pub caption: String,
}

/// A PNG file with the titles as big as they were read, the first the biggest.
pub fn draw(words: &Words, titles: &[TitleWithViews], background: &[String]) -> laravel::Result<Vec<u8>> {
    render(&svg(words, titles, background))
}

/// The picture before it is drawn: its texts can be read here, and not in the pixels.
#[must_use]
pub fn svg(words: &Words, titles: &[TitleWithViews], background: &[String]) -> String {
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}"><rect width="100%" height="100%" fill="white"/>"#
    );
    svg += &behind(background);
    svg += &format!(
        r#"<text x="{MARGIN}" y="88" font-size="30" font-weight="600" fill="{INK}"><tspan font-family="'Source Serif 4'">Wiki</tspan><tspan font-family="Inter Tight">Recap</tspan></text>"#
    );
    svg += &format!(
        r#"<text x="{}" y="88" font-size="30" font-family="Inter Tight" text-anchor="end" fill="{INK}">{}</text>"#,
        WIDTH as f32 - MARGIN,
        escape(&words.when)
    );
    svg += &format!(
        r#"<text x="{MARGIN}" y="{}" font-size="26" font-family="Inter Tight" fill="{FADED}">{}</text>"#,
        HEIGHT as f32 - MARGIN,
        escape(&words.caption)
    );
    svg += &front(titles);
    svg + "</svg>"
}

/// Rows of every title, faint, as behind the pages of the site.
fn behind(titles: &[String]) -> String {
    if titles.is_empty() {
        return String::new();
    }
    let mut svg =
        format!(r#"<g font-family="'Source Serif 4'" font-size="20" fill="{INK}" fill-opacity="0.045">"#);
    let mut next = titles.iter().cycle();
    for row in 0..22 {
        let line: Vec<_> = (&mut next).take(12).map(|title| escape(title)).collect();
        // Every other row starts further left, so that the rows do not line up.
        let x = if row % 2 == 0 { -20 } else { -140 };
        svg += &format!(r#"<text x="{x}" y="{}">{}</text>"#, 22 + row * 30, line.join("   "));
    }
    svg + "</g>"
}

struct Placed {
    title: String,
    size: f32,
    x: f32,
    line: usize,
}

/// The biggest titles that fit between the name and the caption, in lines from the left.
fn front(titles: &[TitleWithViews]) -> String {
    let titles = &titles[..titles.len().min(MOST)];
    let Some(most) = titles.first().map(|title| title.views.max(1) as f32) else {
        return String::new();
    };
    // Width of each title at 1 px, measured once.
    let widths: Vec<f32> = titles.iter().map(|title| measure(&title.title) / 100.0).collect();
    let share = |title: &TitleWithViews| (title.views as f32 / most).sqrt().max(0.3);
    let mut biggest = 160.0;
    let (placed, heights) = loop {
        let (placed, heights) = place(titles, &widths, |title| biggest * share(title));
        if heights.iter().sum::<f32>() <= BOTTOM - TOP || biggest <= 24.0 {
            break (placed, heights);
        }
        biggest *= 0.95;
    };
    let mut svg = format!(r#"<g font-family="'Source Serif 4'" font-weight="600" fill="{INK}">"#);
    let space = BOTTOM - TOP - heights.iter().sum::<f32>();
    for (rank, title) in placed.iter().enumerate() {
        let above: f32 = heights[..title.line].iter().sum();
        // The baseline sits at about four fifths of a line.
        let y = TOP + space / 2.0 + above + heights[title.line] * 0.8;
        let opacity = if rank < 3 { 1.0 } else { 0.75 };
        svg += &format!(
            r#"<text x="{:.1}" y="{y:.1}" font-size="{:.1}" fill-opacity="{opacity}">{}</text>"#,
            title.x,
            title.size,
            escape(&title.title)
        );
    }
    svg + "</g>"
}

/// Titles in lines, each as big as `size` says or as fits the width, and the height of each line.
fn place(
    titles: &[TitleWithViews],
    widths: &[f32],
    size: impl Fn(&TitleWithViews) -> f32,
) -> (Vec<Placed>, Vec<f32>) {
    let room = WIDTH as f32 - 2.0 * MARGIN;
    let mut placed = Vec::new();
    let mut heights: Vec<f32> = Vec::new();
    let mut x = MARGIN;
    for (title, width) in titles.iter().zip(widths) {
        let size = size(title).min(room / width);
        let gap = size * 0.75;
        if heights.is_empty() || x + width * size > MARGIN + room {
            heights.push(0.0);
            x = MARGIN;
        }
        let line = heights.len() - 1;
        heights[line] = heights[line].max(size * 1.2);
        placed.push(Placed { title: title.title.clone(), size, x, line });
        x += width * size + gap;
    }
    (placed, heights)
}

/// Width of a title at 100 px.
fn measure(title: &str) -> f32 {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><text font-family="'Source Serif 4'" font-weight="600" font-size="100">{}</text></svg>"#,
        escape(title)
    );
    tree(&svg).ok().and_then(|tree| tree.root().abs_bounding_box()).map_or(0.0, |bounds| bounds.width())
}

fn tree(svg: &str) -> Result<usvg::Tree, usvg::Error> {
    let resolvers = usvg::Resolvers { font: &*FONTS, ..usvg::Resolvers::default() };
    usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers)
}

fn render(svg: &str) -> laravel::Result<Vec<u8>> {
    let tree = tree(svg)?;
    let mut pixmap = tiny_skia::Pixmap::new(WIDTH, HEIGHT)
        .ok_or_else(|| laravel::Error::msg("a picture without a size"))?;
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());
    Ok(pixmap.encode_png()?)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
