/** The parts of the kudos site's code that are used here; it is plain JavaScript. */
declare module "kudos/src/card.js" {
	import type { Badge } from "./kudos.ts";

	export type Measure = (
		text: string,
		font: { size: number; weight: number; italic?: boolean; emoji?: boolean },
	) => { width: number; ascent: number; descent: number };

	export function cardSvg(
		badge: Badge,
		options: {
			label: string;
			lang?: string;
			date?: string;
			tips?: { to?: string; by?: string };
			width: number;
			size?: "small" | "medium" | "big";
			lines?: number;
			dark?: boolean;
			signed?: boolean;
			font?: string;
			emojiFont?: string;
			measure: Measure;
		},
	): { svg: string; height: number };
}

declare module "kudos/src/i18n.js" {
	import type { Badge } from "./kudos.ts";

	export function setLang(lang: string): void;
	/** The words on a card that aren't in the badge, in the set language. */
	export function wordsFor(badge: Badge): {
		label: string;
		lang: string;
		date: string;
	};
}
