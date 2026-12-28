//! Draws a badge as the kudos site does. The site's own code, copied to `kudos/`,
//! makes the card as an SVG in a small JavaScript engine, and resvg turns that
//! into a PNG. The Discord image is then the site's card, not a design of ours.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, anyhow};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::fontdb::{Database, FaceInfo, Family, ID, Query, Style, Weight};
use resvg::usvg::{FontdbResolver, Options, Resolvers, Tree};
use rquickjs::loader::{BuiltinLoader, BuiltinResolver};
use rquickjs::{CatchResultExt as _, Context, Ctx, Function, Module, Object, Runtime};
use rustybuzz::{Face, UnicodeBuffer};
use tokio::sync::Semaphore;
use unicode_segmentation::UnicodeSegmentation as _;

use crate::kudos::Badge;

const FONT: &str = "Inter";
const EMOJI_FONT: &str = "Noto Color Emoji";
/// How wide that font draws every emoji, for a size of 1.
const EMOJI_WIDTH: f64 = 1.245;

const WIDTH: u32 = 412;
const SCALE: f32 = 2.0;

/// Far more than a card takes; the text of a badge is anyone's.
const TIMEOUT: Duration = Duration::from_secs(5);
/// For the whole drawing, waiting for other cards included.
const DRAW_TIMEOUT: Duration = Duration::from_secs(30);
/// Cards drawn at once, which bounds their memory together.
const AT_ONCE: usize = 2;
const MEMORY_LIMIT: usize = 64 * 1024 * 1024;

const SETUP: &str = include_str!("../kudos/setup.js");
const SITE: [(&str, &str); 3] = [
    ("card.js", include_str!("../kudos/card.js")),
    ("i18n.js", include_str!("../kudos/i18n.js")),
    ("logo.js", include_str!("../kudos/logo.js")),
];

const MAIN: &str = r"
import { cardSvg } from './card.js';
import { setLang, wordsFor } from './i18n.js';

setLang('uk');
globalThis.draw = (json, options) => {
  const badge = { r: 'common', ...JSON.parse(json) };
  const measure = (text, { size, weight, italic, emoji }) => {
    const [width, ascent, descent] = measureText(text, weight, Boolean(italic), Boolean(emoji));
    return { width: width * size, ascent: ascent * size, descent: descent * size };
  };
  return cardSvg(badge, { ...wordsFor(badge), tips: {}, size: 'small', lines: 3, dark: true, measure, ...options }).svg;
};
";

struct Fonts {
    database: Arc<Database>,
    /// The same for resvg.
    resolver: FontdbResolver,
    /// Widths of signs that Inter lacks: looking through every font is slow, and
    /// wrapping lines measures the same text again and again.
    fallback_widths: Mutex<HashMap<char, Option<f64>>>,
}

impl Fonts {
    fn load(directory: &Path) -> Result<Self> {
        let mut database = Database::new();
        database.load_fonts_dir(directory);
        let faces: Vec<ID> = database.faces().map(|face| face.id).collect();
        for id in faces {
            // SAFETY: the files must not change while mapped, and nothing writes to
            // installed fonts. Without this resvg copies whole files for every card.
            unsafe { database.make_shared_face_data(id) };
        }
        let database = Arc::new(database);
        let fonts = Self {
            database: database.clone(),
            resolver: FontdbResolver::new(move || database),
            fallback_widths: Mutex::default(),
        };
        for family in [FONT, EMOJI_FONT] {
            fonts
                .find(family, 400, false)
                .with_context(|| format!("No {family} font in {}", directory.display()))?;
        }
        Ok(fonts)
    }

    fn find(&self, family: &str, weight: u16, italic: bool) -> Option<ID> {
        self.database.query(&Query {
            families: &[Family::Name(family)],
            weight: Weight(weight),
            style: if italic { Style::Italic } else { Style::Normal },
            ..Query::default()
        })
    }

    /// How wide a sign that Inter lacks is, for a size of 1.
    fn fallback_width(&self, sign: char) -> Option<f64> {
        let mut widths = self.fallback_widths.lock().ok()?;
        *widths
            .entry(sign)
            .or_insert_with(|| self.find_fallback_width(sign))
    }

    /// Looks through the fonts in resvg's order, so it finds the one resvg draws
    /// with.
    fn find_fallback_width(&self, sign: char) -> Option<f64> {
        let has_name = |face: &FaceInfo, name| face.families.iter().any(|family| family.0 == name);
        let mut others = self.database.faces().filter(|face| !has_name(face, FONT));
        others.find_map(|info| {
            self.database.with_face_data(info.id, |data, index| {
                let face = Face::from_slice(data, index)?;
                let glyph = face.glyph_index(sign)?;
                if has_name(info, EMOJI_FONT) {
                    return Some(EMOJI_WIDTH);
                }
                Some(f64::from(face.glyph_hor_advance(glyph)?) / f64::from(face.units_per_em()))
            })?
        })
    }

    /// The width, ascent and descent of a line of text, for a size of 1.
    fn measure(&self, text: &str, weight: u16, italic: bool, emoji: bool) -> Option<[f64; 3]> {
        let id = self.find(FONT, weight, italic)?;
        self.database.with_face_data(id, |data, index| {
            let face = Face::from_slice(data, index)?;
            let unit = f64::from(face.units_per_em());
            // What Inter lacks, such as a bare ✔ or Hebrew, comes from another font.
            // Accents take no room, and shaping piles of them takes long.
            let mut letters = UnicodeBuffer::new();
            let mut others = 0.0;
            for first in text.graphemes(true).filter_map(|sign| sign.chars().next()) {
                if emoji {
                    others += EMOJI_WIDTH;
                } else if face.glyph_index(first).is_none()
                    && let Some(width) = self.fallback_width(first)
                {
                    others += width;
                } else {
                    letters.add(first, letters.len().try_into().ok()?);
                }
            }
            letters.guess_segment_properties();
            let shaped = rustybuzz::shape(&face, &[], letters);
            let advances = shaped.glyph_positions().iter().map(|glyph| glyph.x_advance);
            let width = f64::from(advances.sum::<i32>()) / unit + others;
            let ascent = f64::from(face.ascender()) / unit;
            let descent = -f64::from(face.descender()) / unit;
            Some([width, ascent, descent])
        })?
    }
}

/// The site's card as SVG.
fn svg(fonts: &Arc<Fonts>, badge: &str, signed: bool) -> Result<String> {
    // A new engine for every card: it starts in milliseconds and leaves nothing
    // behind in between.
    let runtime = Runtime::new()?;
    runtime.set_memory_limit(MEMORY_LIMIT);
    let deadline = Instant::now() + TIMEOUT;
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() > deadline)));
    let mut resolver = BuiltinResolver::default();
    let mut loader = BuiltinLoader::default();
    for (name, code) in SITE {
        resolver.add_module(name);
        loader.add_module(name, code);
    }
    runtime.set_loader(resolver, loader);
    Context::full(&runtime)?.with(|js| {
        run(&js, fonts, badge, signed)
            .catch(&js)
            .map_err(|error| anyhow!("The site's code failed: {error}"))
    })
}

fn run(js: &Ctx, fonts: &Arc<Fonts>, badge: &str, signed: bool) -> rquickjs::Result<String> {
    let globals = js.globals();
    let graphemes =
        |text: String| -> Vec<String> { text.graphemes(true).map(str::to_owned).collect() };
    globals.set("graphemes", Function::new(js.clone(), graphemes)?)?;
    let fonts = fonts.clone();
    let measure = move |text: String, weight: u16, italic: bool, emoji: bool| {
        let measured = fonts.measure(&text, weight, italic, emoji);
        // There is a font: loading checked that.
        measured.unwrap_or_default().to_vec()
    };
    globals.set("measureText", Function::new(js.clone(), measure)?)?;

    js.eval::<(), _>(SETUP)?;
    Module::evaluate(js.clone(), "main.js", MAIN)?.finish::<()>()?;
    let options = Object::new(js.clone())?;
    options.set("width", WIDTH)?;
    options.set("signed", signed)?;
    options.set("font", FONT)?;
    options.set("emojiFont", EMOJI_FONT)?;
    globals
        .get::<_, Function>("draw")?
        .call::<_, String>((badge, options))
}

fn png(fonts: &Fonts, svg: &str) -> Result<Vec<u8>> {
    let resolvers = Resolvers {
        font: &fonts.resolver,
        ..Resolvers::default()
    };
    let tree = Tree::from_str(svg, &Options::default(), &resolvers)
        .context("The site's card is not a proper SVG")?;
    let size = tree
        .size()
        .to_int_size()
        .scale_by(SCALE)
        .context("The site drew an empty card")?;
    let mut picture =
        Pixmap::new(size.width(), size.height()).context("The site drew an empty card")?;
    resvg::render(
        &tree,
        Transform::from_scale(SCALE, SCALE),
        &mut picture.as_mut(),
    );
    Ok(picture.encode_png()?)
}

pub struct SiteCards {
    directory: PathBuf,
    /// Loaded with the first card.
    fonts: Arc<OnceLock<Arc<Fonts>>>,
    turns: Arc<Semaphore>,
}

impl SiteCards {
    /// Cards drawn with the fonts in a directory.
    pub fn new(fonts: impl Into<PathBuf>) -> Self {
        Self {
            directory: fonts.into(),
            fonts: Arc::default(),
            turns: Arc::new(Semaphore::new(AT_ONCE)),
        }
    }

    /// The site's card for a badge, as a PNG with transparent corners.
    pub async fn draw(&self, badge: &Badge, signed: bool) -> Result<Vec<u8>> {
        tokio::time::timeout(DRAW_TIMEOUT, self.draw_in_turn(badge, signed))
            .await
            .context("Drawing the card took too long")?
    }

    async fn draw_in_turn(&self, badge: &Badge, signed: bool) -> Result<Vec<u8>> {
        let badge = serde_json::to_string(badge)?;
        let (directory, loaded) = (self.directory.clone(), self.fonts.clone());
        let turn = self.turns.clone().acquire_owned().await?;
        // Off the threads that keep up with Discord.
        tokio::task::spawn_blocking(move || {
            // Kept until the work really ends: a timeout can't stop this thread.
            let _turn = turn;
            let fonts = match loaded.get() {
                Some(fonts) => fonts.clone(),
                None => {
                    let fonts = Arc::new(Fonts::load(&directory)?);
                    loaded.get_or_init(|| fonts).clone()
                }
            };
            png(&fonts, &svg(&fonts, &badge, signed)?)
        })
        .await?
    }
}
