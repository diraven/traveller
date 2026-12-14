/**
 * Draws a badge with the kudos site's own code: a headless Chromium opens a
 * blank page on the site's origin, imports its card renderer and stylesheet,
 * and screenshots the card. The Discord image is then the site's card, never a
 * copy of it. One browser stays open between cards; it starts on first use.
 */
import process from "node:process";
import { type Browser, chromium, type Page } from "playwright-core";

import { KUDOS_URL } from "./kudos.ts";

/** Where Chromium lives: Alpine's package by default, overridable for development. */
const CHROMIUM = process.env.CHROMIUM_PATH ?? "/usr/bin/chromium-browser";
const SCALE = 2;
const WIDTH = 440;
const TIMEOUT = 15_000;

/**
 * A page of our own on the site's origin, so the site's modules import as
 * they do there. It only holds the card and pauses the card's animations the
 * way the site's share image does: a still frame has no shine sweep to catch.
 */
const PAGE_URL = new URL("__traveller_card", KUDOS_URL).href;
const PAGE = `<!doctype html><html><head><meta charset="utf-8"><style>
html, body { margin: 0; background: transparent; }
#card { width: ${WIDTH}px; }
</style></head><body><div id="card"></div></body></html>`;
const STILL = `*, *::before, *::after { animation: none !important; transition: none !important; }
.hex::after { display: none !important; }`;

/**
 * What the page runs: draw the card with the site's SDK, pause it, and wait
 * for its stylesheet and fonts. A string, since it runs in the browser rather
 * than here; the values go in as JSON.
 */
const drawScript = (link: string, lang: string) => `(async () => {
	const kudos = await import(${JSON.stringify(new URL("src/sdk.js", KUDOS_URL).href)});
	const host = document.getElementById("card");
	if (await kudos.shelf(host, [${JSON.stringify(link)}], { lang: ${JSON.stringify(lang)} }) !== 1) {
		throw new Error("The site drew no card for this link.");
	}
	const style = document.createElement("style");
	style.textContent = ${JSON.stringify(STILL)};
	host.shadowRoot.append(style);
	const sheet = host.shadowRoot.querySelector("link[rel=stylesheet]");
	if (sheet && !sheet.sheet) {
		await new Promise((resolve, reject) => {
			sheet.addEventListener("load", resolve);
			sheet.addEventListener("error", reject);
		});
	}
	await document.fonts.ready;
})()`;

let browser: Promise<Browser> | undefined;

function launch(): Promise<Browser> {
	browser ??= chromium
		.launch({ executablePath: CHROMIUM, args: ["--no-sandbox"] })
		.then((started) => {
			started.on("disconnected", () => {
				browser = undefined;
			});
			return started;
		})
		.catch((error) => {
			browser = undefined;
			throw error;
		});
	return browser;
}

async function openPage(): Promise<Page> {
	const page = await (await launch()).newPage({
		viewport: { width: WIDTH, height: 400 },
		deviceScaleFactor: SCALE,
		colorScheme: "dark",
	});
	await page.route(PAGE_URL, (route) =>
		route.fulfill({ contentType: "text/html", body: PAGE }),
	);
	return page;
}

/** The site's card for a badge link, as a PNG with transparent corners. */
export async function siteCard(link: string, lang = "uk"): Promise<Buffer> {
	const page = await openPage();
	try {
		page.setDefaultTimeout(TIMEOUT);
		await page.goto(PAGE_URL);
		await page.evaluate(drawScript(link, lang));
		return await page
			.locator("#card .badge")
			.screenshot({ omitBackground: true, animations: "disabled" });
	} finally {
		await page.close();
	}
}

/** Closes the browser, for shutdown. */
export async function closeSiteCards(): Promise<void> {
	const open = browser;
	browser = undefined;
	await (await open?.catch(() => undefined))?.close();
}
