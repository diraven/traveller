/** Every string the Spoil game shows, and how its reports are laid out. */
import { type APIEmbed, TimestampStyles, time } from "discord.js";

import { Color, errorEmbed } from "../discord.ts";
import {
	type Action,
	type Amounts,
	BUILDING_HEALTH,
	BUILDING_MATERIALS,
	BUILDINGS,
	type Building,
	HOURS,
	MATERIALS,
} from "./config.ts";
import {
	type Community,
	capacity,
	costFactor,
	defence,
	type Move,
	type Refusal,
} from "./rules.ts";
import type { ActionReport, News, StatusReport } from "./store.ts";

const DONE: Record<Action, string> = {
	hunt: "You went hunting",
	chop: "You chopped wood",
	mine: "You mined stone",
	scavenge: "You scavenged the ruins",
	guard: "You stood guard",
	build: "You worked on a building",
	repair: "You repaired a building",
};

/** Wording for the events in `config.ts`, by id. */
export const EVENT_TEXT: Record<string, string> = {
	canned_food: "A hunter came back with a crate of canned food.",
	old_snares: "A hunter found old wire snares.",
	dogs_in_traps: "Dogs got into the traps before the hunters did.",
	broken_trap: "Something big broke a trap and got away.",
	woodpile: "Someone left a neat woodpile behind. Finders, keepers.",
	mushrooms: "The woodcutters came back with a basket of mushrooms.",
	rotten_logs: "Some of the logs turned out to be rotten.",
	snapped_axe: "An axe head snapped clean off.",
	loose_bricks: "A wall fell over and left a heap of good bricks.",
	buried_toolbox: "The miners dug up a toolbox.",
	cave_in: "A pit caved in and took its wooden props along.",
	cracked_slabs: "Half a load of slabs cracked on the way home.",
	pantry: "A scavenger found a pantry nobody had touched.",
	car_wreck: "A car wreck gave up its useful parts.",
	torn_bag: "A bag tore, leaving a trail of scrap on the road.",
	spoiled_cans: "Some cans at home had gone bad and spoiled the rest.",
	grateful_traveller: "A passing traveller thanked the guards with food.",
	dropped_pack: "Someone fled from the guards and dropped a pack.",
	watch_fire: "The night was cold and the watch fire ate a lot of wood.",
	night_snacks: "The guards got hungry at night. Very hungry.",
	spare_planks: "The builders found spare planks under a tarp.",
	old_foundation: "The builders dug up good stone from an old foundation.",
	bad_measure: "Measured once, cut twice.",
	bent_nails: "A whole box of nails went in bent.",
	salvaged_beams: "The old beams were still good after all.",
	box_of_screws: "A box of screws turned up behind a wall.",
	wet_mortar: "Rain washed out the fresh mortar.",
	split_boards: "The new boards split down the middle.",
};

/** One decimal at most, rounded down so nothing shown is more than there is. */
const number = (value: number) => String(Math.floor(value * 10 + 1e-6) / 10);
/** For what's still needed, which has to round up. */
const needed = (value: number) => String(Math.ceil(value * 10 - 1e-6) / 10);
const whole = (value: number) => String(Math.floor(value + 1e-6));
const percent = (share: number) => `${whole(share * 100)}%`;

function list(amounts: Amounts, format = number): string {
	return MATERIALS.flatMap((material) => {
		const amount = amounts[material] ?? 0;
		return amount > 0 ? [`${format(amount)} ${material}`] : [];
	}).join(", ");
}

const NEWCOMER =
	"This server is now your home, for good. What you do here feeds everyone in it.";

export function elsewhere(home: string): APIEmbed {
	return errorEmbed(
		"Your home is elsewhere",
		`You live in **${home}**, and you can only act there.`,
	);
}

function whyRefused(refusal: Refusal): string {
	switch (refusal.reason) {
		case "hours":
			return `You need ${needed(refusal.missing)} more hours. You get ${HOURS.perDay} a day.`;
		case "materials":
			return `The community is short of ${list(refusal.missing, needed)}.`;
		case "nothing_damaged":
			return "Nothing needs repair.";
	}
}

export function refused(refusal: Refusal, newcomer: boolean): APIEmbed {
	const lines = [
		whyRefused(refusal),
		"No hours were spent.",
		newcomer && NEWCOMER,
	];
	return errorEmbed("That can't be done yet", lines.filter(Boolean).join("\n"));
}

/** The private report on what the player's action did. */
export function debrief(
	move: Move,
	{ result, hoursLeft, newcomer }: Extract<ActionReport, { status: "done" }>,
): APIEmbed {
	const { work, gained, used, defenceGained, efficiency } = result;
	const lines = [
		list(gained) && `Gained: ${list(gained)}`,
		defenceGained > 0 && `Defence: +${number(defenceGained)}`,
		work &&
			(move.action === "repair"
				? `The ${work.building} got ${whole(work.share * BUILDING_HEALTH)} health back.`
				: `The next ${work.building} got ${percent(work.share)} closer.`),
		list(used) && `Used: ${list(used)}`,
		efficiency < 1 && "There wasn't enough food, so you got half as much done.",
		`Hours left: ${number(hoursLeft)}`,
		newcomer && NEWCOMER,
	];
	return {
		title: `${DONE[move.action]} for ${move.hours} hours`,
		description: lines.filter(Boolean).join("\n"),
		color: Color.green,
	};
}

function newsLine(news: News): string {
	switch (news.kind) {
		case "event": {
			const { event, material, changed } = news.details;
			const change = `${changed < 0 ? "-" : "+"}${number(Math.abs(changed))} ${material}`;
			return `${EVENT_TEXT[event] ?? "Something happened."} (${change})`;
		}
		case "build":
			return `The community finished a ${news.details.building}. Standing now: ${news.details.count}.`;
		case "raid": {
			const { looted, damaged, lostInside } = news.details;
			const hit =
				damaged &&
				(damaged.destroyed
					? `They destroyed a ${damaged.building}.`
					: `A ${damaged.building} lost ${whole(damaged.health)} health.`);
			return [
				"Raiders came while you were away.",
				list(looted) && `They took ${list(looted)}.`,
				hit,
				list(lostInside) && `Lost inside: ${list(lostInside)}.`,
			]
				.filter(Boolean)
				.join(" ");
		}
	}
}

/** The public post about what concerns the whole community. */
export function communityNews(news: News[]): APIEmbed {
	return {
		title: "Community news",
		description: news.map(newsLine).join("\n"),
		color: Color.blue,
	};
}

function buildingLine(community: Community, building: Building): string {
	const { count, progress, health } = community.buildings[building];
	const left = (1 - progress) * costFactor(community);
	const materials = Object.entries(BUILDING_MATERIALS[building]).map(
		([material, amount]) => `${needed(amount * left)} ${material}`,
	);
	return [
		`**${building}**: ${count} standing`,
		health < BUILDING_HEALTH &&
			`one at ${whole(health)}/${BUILDING_HEALTH} health`,
		`next one ${percent(progress)} done, needs ${materials.join(" and ")}`,
	]
		.filter(Boolean)
		.join(", ");
}

/** The private answer to `/status`. */
export function status(report: StatusReport): APIEmbed {
	const { community, character, news, workers } = report;
	const you = character
		? character.isHere
			? `You have ${number(character.hours)} of ${HOURS.cap} hours.`
			: `Your home is **${character.home}**.`
		: "You don't live anywhere yet. Your first `/do` makes that server your home, for good.";
	if (!community) {
		return {
			title: "Nobody has settled here yet",
			description: you,
			color: Color.blue,
		};
	}
	const stock = MATERIALS.map(
		(material) => `${whole(community.stock[material])} ${material}`,
	);
	return {
		title: "The community",
		description: `${workers} ${workers === 1 ? "survivor" : "survivors"} worked here in the last 7 days.\n${you}`,
		fields: [
			{
				name: "Stockpile",
				value: `${stock.join(", ")}\nStorage keeps ${capacity(community)} of each from rotting.`,
			},
			{ name: "Defence", value: whole(defence(community)) },
			{
				name: "Buildings",
				value: BUILDINGS.map((b) => buildingLine(community, b)).join("\n"),
			},
			...(news.length > 0
				? [
						{
							name: "Lately",
							value: news
								.map(
									(item) =>
										`${time(item.at, TimestampStyles.RelativeTime)} ${newsLine(item)}`,
								)
								.join("\n"),
						},
					]
				: []),
		],
		color: Color.blue,
	};
}
