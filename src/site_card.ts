/**
 * Draws a badge as the kudos site does. The site's own code makes the card, as
 * an SVG (https://github.com/diraven/kudos, src/card.js), and resvg turns that
 * into a PNG, so the Discord image is the site's card, never a copy of it. A
 * new design arrives with `pnpm update kudos`.
 */
import { execFile } from "node:child_process";
import { readFileSync } from "node:fs";
import process from "node:process";
import { create, type Font } from "fontkit";
import { cardSvg, type Measure } from "kudos/src/card.js";
import { setLang, wordsFor } from "kudos/src/i18n.js";
import { type Badge, open } from "./kudos.ts";

/** Where the image has them (see the Dockerfile); overridable for development. */
const RESVG = process.env.RESVG_PATH ?? "resvg";
const FONTS = process.env.FONTS_PATH ?? "/usr/share/fonts";
const EMOJI_FONT = "Noto Color Emoji";
/** How wide that font draws every emoji, for a size of 1. */
const EMOJI_WIDTH = 1.245;
const SCALE = 2;
const WIDTH = 412;
const TIMEOUT = 15_000;

setLang("uk");

const STYLES: Record<number, string> = { 600: "SemiBold", 700: "Bold" };
const fonts = new Map<string, Font>();
let inter: Buffer | undefined;

/** One style of Inter; the file holds them all. */
function interStyle(style: string): Font {
	let font = fonts.get(style);
	if (!font) {
		inter ??= readFileSync(`${FONTS}/inter/Inter.ttc`);
		// Named by style, the collection opens as the one font.
		font = create(inter, `Inter-${style}`) as Font;
		fonts.set(style, font);
	}
	return font;
}

const segmenter = new Intl.Segmenter();
const PICTURE = /\p{Extended_Pictographic}/u;

const measure: Measure = (text, { size, weight, italic, emoji }) => {
	const font = interStyle(italic ? "Italic" : (STYLES[weight] ?? "Regular"));
	// What Inter lacks, such as a bare ✔, comes from the emoji font too. Accents take no room, and measuring piles of
	// them would hold up the bot.
	let letters = "";
	let others = 0;
	for (const { segment } of segmenter.segment(text)) {
		const code = segment.codePointAt(0) ?? 0;
		const letter = String.fromCodePoint(code);
		if (emoji || (!font.hasGlyphForCodePoint(code) && PICTURE.test(letter))) {
			others += 1;
		} else {
			letters += letter;
		}
	}
	const scale = size / font.unitsPerEm;
	return {
		width:
			font.layout(letters).advanceWidth * scale + others * EMOJI_WIDTH * size,
		ascent: font.ascent * scale,
		descent: -font.descent * scale,
	};
};

/** The site's card as SVG. `issuer` is who signed the badge, if anyone did. */
export function cardFor(badge: Badge, issuer: string | null): string {
	return cardSvg(badge, {
		...wordsFor(badge),
		width: WIDTH,
		size: "small",
		lines: 3,
		dark: true,
		signed: issuer !== null,
		font: "Inter",
		emojiFont: EMOJI_FONT,
		measure,
	}).svg;
}

/** An SVG as a PNG. resvg runs on its own, so if it crashes, the bot doesn't. */
function toPng(svg: string): Promise<Buffer> {
	return new Promise((resolve, reject) => {
		const { stdin } = execFile(
			RESVG,
			[
				"--skip-system-fonts",
				`--use-fonts-dir=${FONTS}`,
				`--zoom=${SCALE}`,
				"--quiet",
				"-",
				"-c",
			],
			{ encoding: "buffer", timeout: TIMEOUT, maxBuffer: 16 * 1024 * 1024 },
			(error, stdout) => (error ? reject(error) : resolve(stdout)),
		);
		// If it fails before reading everything, the callback says why.
		stdin?.on("error", () => {});
		stdin?.end(svg);
	});
}

/** The site's card for a badge link, as a PNG with transparent corners. */
export async function siteCard(link: string): Promise<Buffer> {
	const { badge, issuer } = await open(link);
	return toPng(cardFor(badge, issuer));
}
