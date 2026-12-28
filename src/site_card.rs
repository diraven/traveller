//! Draws a badge with the kudos site's own code: a headless Chromium opens a
//! blank page on the site's origin, imports its card renderer and stylesheet,
//! and screenshots the card. The Discord image is then the site's card, never a
//! copy of it. One browser stays open between cards; it starts on first use.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chromiumoxide::cdp::browser_protocol::browser::BrowserContextId;
use chromiumoxide::cdp::browser_protocol::emulation::{
    MediaFeature, SetDeviceMetricsOverrideParams, SetEmulatedMediaParams,
};
use chromiumoxide::cdp::browser_protocol::fetch::{
    self, EventRequestPaused, FulfillRequestParams, HeaderEntry, RequestPattern,
};
use chromiumoxide::cdp::browser_protocol::page::{CaptureScreenshotFormat, Viewport};
use chromiumoxide::cdp::browser_protocol::target::{
    CreateBrowserContextParams, CreateTargetParams,
};
use chromiumoxide::cdp::js_protocol::runtime::EvaluateParams;
use chromiumoxide::page::ScreenshotParams;
use chromiumoxide::{Browser, BrowserConfig, Page};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::json;
use tokio::sync::Mutex;
use tokio::time::{Instant, timeout, timeout_at};

use crate::errors;

const SCALE: f64 = 2.0;
const WIDTH: i64 = 440;
const HEIGHT: i64 = 400;
const TIMEOUT: Duration = Duration::from_secs(30);
const CLEANUP_TIMEOUT: Duration = Duration::from_secs(5);
const LANG: &str = "uk";

/// A page of our own on the site's origin, so the site's modules import as they
/// do there. It only holds the card and pauses the card's animations the way the
/// site's share image does: a still frame has no shine sweep to catch.
fn page_url(site: &str) -> String {
    format!("{site}__traveller_card")
}

fn page_html() -> String {
    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><style>
html, body {{ margin: 0; background: transparent; }}
#card {{ width: {WIDTH}px; }}
</style></head><body><div id="card"></div></body></html>"#
    )
}

const STILL: &str =
    "*, *::before, *::after { animation: none !important; transition: none !important; }
.hex::after { display: none !important; }";

/// What the page runs: draw the card with the site's SDK, pause it, wait for its
/// stylesheet and fonts, and tell where it is. The values go in as JSON.
fn draw_script(site: &str, link: &str) -> String {
    let sdk = json!(format!("{site}src/sdk.js"));
    let (link, lang, still) = (json!(link), json!(LANG), json!(STILL));
    format!(
        r##"(async () => {{
    const kudos = await import({sdk});
    const host = document.getElementById("card");
    if (await kudos.shelf(host, [{link}], {{ lang: {lang} }}) !== 1) {{
        throw new Error("The site drew no card for this link.");
    }}
    const style = document.createElement("style");
    style.textContent = {still};
    host.shadowRoot.append(style);
    const sheet = host.shadowRoot.querySelector("link[rel=stylesheet]");
    if (sheet && !sheet.sheet) {{
        await new Promise((resolve, reject) => {{
            sheet.addEventListener("load", resolve);
            sheet.addEventListener("error", () => reject(new Error("The site's stylesheet did not load.")));
        }});
    }}
    await document.fonts.ready;
    const card = host.shadowRoot.querySelector(".badge").getBoundingClientRect();
    return {{ left: card.left, top: card.top, right: card.right, bottom: card.bottom }};
}})()"##
    )
}

#[derive(Deserialize)]
struct Bounds {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

struct Running {
    browser: Browser,
    /// Set once the connection to the browser ends.
    gone: Arc<AtomicBool>,
}

pub struct SiteCards {
    chromium: PathBuf,
    /// The kudos site's address, ending in a slash.
    site: String,
    running: Mutex<Option<Running>>,
}

impl SiteCards {
    pub fn new(chromium: impl Into<PathBuf>, site: impl Into<String>) -> Self {
        Self {
            chromium: chromium.into(),
            site: site.into(),
            running: Mutex::new(None),
        }
    }

    async fn launch(&self) -> Result<Running> {
        // A directory of our own, so that a browser that was killed leaves no
        // lock behind for the next one.
        let profile = std::env::temp_dir().join(format!("traveller-{:x}", rand::random::<u64>()));
        let config = BrowserConfig::builder()
            .chrome_executable(&self.chromium)
            .user_data_dir(profile)
            .no_sandbox()
            .build()
            .map_err(|error| anyhow!(error))?;
        let (browser, mut handler) = Browser::launch(config)
            .await
            .context("Could not start Chromium")?;
        let gone = Arc::new(AtomicBool::new(false));
        let ended = gone.clone();
        tokio::spawn(async move {
            // Errors in between are messages the library does not know.
            while handler.next().await.is_some() {}
            ended.store(true, Ordering::Relaxed);
        });
        Ok(Running { browser, gone })
    }

    /// A context for one card, like a private window. The browser keeps it, with
    /// its pages, until it is disposed of.
    async fn open_context(&self) -> Result<BrowserContextId> {
        let mut running = self.running.lock().await;
        if running
            .as_ref()
            .is_some_and(|running| running.gone.load(Ordering::Relaxed))
        {
            *running = None;
        }
        let browser = match &mut *running {
            Some(running) => &running.browser,
            none => &none.insert(self.launch().await?).browser,
        };
        Ok(browser
            .create_browser_context(CreateBrowserContextParams {
                dispose_on_detach: Some(true),
                ..Default::default()
            })
            .await?)
    }

    async fn close_context(&self, context: BrowserContextId) -> Result<()> {
        if let Some(running) = &*self.running.lock().await {
            running.browser.dispose_browser_context(context).await?;
        }
        Ok(())
    }

    async fn open_page(&self, context: BrowserContextId) -> Result<Page> {
        let target = CreateTargetParams::builder()
            .url("about:blank")
            .browser_context_id(context)
            .build()
            .map_err(|error| anyhow!(error))?;
        let running = self.running.lock().await;
        let running = running.as_ref().context("Chromium was closed")?;
        Ok(running.browser.new_page(target).await?)
    }

    /// The site's card for a badge link, as a PNG with transparent corners.
    pub async fn draw(&self, link: &str) -> Result<Vec<u8>> {
        const TOO_LONG: &str = "Drawing the card took too long";
        let deadline = Instant::now() + TIMEOUT;
        let context = timeout_at(deadline, self.open_context())
            .await
            .context(TOO_LONG)??;
        let card = timeout_at(deadline, async {
            let page = self.open_page(context.clone()).await?;
            draw_on(&page, &self.site, link).await
        })
        .await;
        // However drawing went, or every card would leave its page open.
        match timeout(CLEANUP_TIMEOUT, self.close_context(context)).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => errors::log(&error),
            Err(error) => errors::log(&anyhow!(error).context("Closing the card's page")),
        }
        card.context(TOO_LONG)?
    }

    /// Closes the browser, for shutdown.
    pub async fn close(&self) -> Result<()> {
        if let Some(mut running) = self.running.lock().await.take() {
            running.browser.close().await?;
            running.browser.wait().await?;
        }
        Ok(())
    }
}

async fn draw_on(page: &Page, site: &str, link: &str) -> Result<Vec<u8>> {
    page.execute(SetDeviceMetricsOverrideParams::new(
        WIDTH, HEIGHT, SCALE, false,
    ))
    .await?;
    page.execute(
        SetEmulatedMediaParams::builder()
            .feature(MediaFeature::new("prefers-color-scheme", "dark"))
            .build(),
    )
    .await?;
    serve_page(page, site).await?;
    page.goto(page_url(site)).await?;

    let script = EvaluateParams::builder()
        .expression(draw_script(site, link))
        .await_promise(true)
        .return_by_value(true)
        .build()
        .map_err(|error| anyhow!(error))?;
    let bounds: Bounds = page.evaluate_expression(script).await?.into_value()?;
    let (left, top) = (bounds.left.floor(), bounds.top.floor());
    let clip = Viewport {
        x: left,
        y: top,
        width: bounds.right.ceil() - left,
        height: bounds.bottom.ceil() - top,
        scale: 1.0,
    };
    if clip.width <= 0.0 || clip.height <= 0.0 {
        bail!("The site drew an empty card.");
    }
    Ok(page
        .screenshot(
            ScreenshotParams::builder()
                .format(CaptureScreenshotFormat::Png)
                .clip(clip)
                .capture_beyond_viewport(true)
                .omit_background(true)
                .build(),
        )
        .await?)
}

/// Answers the request for our page ourselves; everything else goes to the site.
async fn serve_page(page: &Page, site: &str) -> Result<()> {
    let mut requests = page.event_listener::<EventRequestPaused>().await?;
    page.execute(
        fetch::EnableParams::builder()
            .pattern(
                RequestPattern::builder()
                    .url_pattern(page_url(site))
                    .build(),
            )
            .build(),
    )
    .await?;
    let page = page.clone();
    tokio::spawn(async move {
        if let Some(request) = requests.next().await {
            let mut answer = FulfillRequestParams::new(request.request_id.clone(), 200);
            answer.response_headers = Some(vec![HeaderEntry::new("Content-Type", "text/html")]);
            answer.body = Some(STANDARD.encode(page_html()).into());
            // A failure shows as the page not loading.
            let _ = page.execute(answer).await;
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use chromiumoxide::cdp::browser_protocol::target::GetBrowserContextsParams;

    use super::*;

    /// Needs a Chromium: point CHROMIUM_PATH at one.
    #[tokio::test]
    async fn leaves_nothing_open_after_a_failed_card() {
        let Ok(chromium) = std::env::var("CHROMIUM_PATH") else {
            return;
        };
        // Nothing listens there, so the site's code fails to load.
        let cards = SiteCards::new(chromium, "http://127.0.0.1:1/");
        cards.draw("link").await.unwrap_err();
        let running = cards.running.lock().await;
        let browser = &running.as_ref().unwrap().browser;
        let open = browser
            .execute(GetBrowserContextsParams::default())
            .await
            .unwrap();
        assert!(open.browser_context_ids.is_empty());
        drop(running);
        cards.close().await.unwrap();
    }
}
