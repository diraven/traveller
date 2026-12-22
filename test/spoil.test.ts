import { MessageFlags } from "discord.js";
import type { Pool } from "pg";
import { describe, expect, it, vi } from "vitest";

import { COMMANDS } from "../src/commands.ts";
import { spoilDo, spoilStatus } from "../src/handlers/spoil.ts";
import { newCommunity } from "../src/spoil/rules.ts";
import { communityNews, status } from "../src/spoil/text.ts";
import {
	asCommand,
	type FakeDbResponse,
	fakeDb,
	fakeInteraction,
	firstArg,
	firstEmbed,
} from "./fakes.ts";

const NOW = new Date("2026-12-22T12:00:00Z");
const YESTERDAY = new Date("2026-12-21T12:00:00Z");

const character = (guildId = "guild1") => ({
	match: "FROM spoil_characters",
	rows: [
		{
			public_id: "uuid",
			guild_id: guildId,
			home: "Old Town",
			hours: 8,
			hours_at: YESTERDAY,
		},
	],
});
const stock = {
	match: "FROM spoil_community_stock",
	rows: [
		{ resource: "food", amount: 30 },
		{ resource: "wood", amount: 15 },
		{ resource: "stone", amount: 15 },
	],
};
const tick = { match: "SELECT ticked_at", rows: [{ ticked_at: YESTERDAY }] };

/** Runs `/do` against canned rows; `rolls` are used up in order. */
async function run(
	subcommand: string,
	responses: FakeDbResponse[],
	rolls: number[] = [],
) {
	const db = fakeDb(responses);
	const pool = {
		connect: async () => Object.assign(db, { release: vi.fn() }),
	} as unknown as Pool;
	const interaction = fakeInteraction({
		subcommand,
		integers: { hours: 8 },
		strings: { what: "storage" },
	});
	await spoilDo(
		pool,
		() => NOW,
		() => rolls.shift() ?? 0.999,
	)(asCommand(interaction), { db });
	return { interaction, db };
}

describe("/do", () => {
	it("reports privately and stays quiet when nothing concerns the others", async () => {
		const { interaction } = await run("chop", [character(), stock, tick]);
		expect(firstArg(interaction.deferReply)).toEqual({
			flags: MessageFlags.Ephemeral,
		});
		const { description } = firstEmbed(interaction.editReply);
		expect(description).toContain("Gained: 12 wood");
		expect(description).toContain("Hours left: 8");
		expect(interaction.followUp).not.toHaveBeenCalled();
	});

	it("tells everyone about a finished building and a raid", async () => {
		// No event, a raid, and it hits the storage just finished.
		const { interaction } = await run(
			"build",
			[character(), stock, tick],
			[0.999, 0, 0],
		);
		const payload = firstArg<{ flags?: number }>(interaction.followUp);
		expect(payload.flags).toBeUndefined();
		const { description } = firstEmbed(interaction.followUp);
		expect(description).toContain("finished a storage");
		expect(description).toContain("Raiders came");
		expect(description).toContain("lost 60 health");
	});

	it("refuses away from home without touching the community", async () => {
		const { interaction, db } = await run("hunt", [character("other")]);
		expect(firstEmbed(interaction.editReply).description).toContain("Old Town");
		expect(db.queries.some(({ sql }) => sql.includes("INSERT"))).toBe(false);
	});

	it("says what's missing, and logs the refusal without saving", async () => {
		const { interaction, db } = await run("guard", [character(), stock, tick]);
		expect(firstEmbed(interaction.editReply).description).toContain(
			"short of 2 scrap",
		);
		const logged = db.queries.find(({ sql }) => sql.includes("spoil_events"));
		expect(logged?.values).toContain("refused");
		expect(
			db.queries.some(({ sql }) => sql.includes("UPDATE spoil_characters")),
		).toBe(false);
	});
});

describe("/status", () => {
	it("answers privately where nobody has settled", async () => {
		const interaction = fakeInteraction();
		await spoilStatus(asCommand(interaction), { db: fakeDb([]) });
		expect(firstArg(interaction.reply)).toMatchObject({
			flags: MessageFlags.Ephemeral,
		});
		expect(firstEmbed(interaction.reply).title).toContain("Nobody");
	});

	it("shows what the next building still needs, and a damaged one", () => {
		const community = newCommunity();
		community.buildings.storage = { count: 1, progress: 0.5, health: 40 };
		const embed = status({
			community,
			workers: 1,
			news: [],
			character: { hours: 12.55, home: "Old Town", isHere: true },
		});
		const buildings = embed.fields?.find((f) => f.name === "Buildings")?.value;
		expect(buildings).toContain("one at 40/100 health");
		expect(buildings).toContain("50% done, needs 9 wood and 9 stone");
		expect(embed.description).toContain("1 survivor worked");
		expect(embed.description).toContain("12.5 of 24 hours");
	});
});

it("signs the change an event made", () => {
	const news = (changed: number) =>
		communityNews([
			{
				kind: "event",
				details: { event: "woodpile", material: "wood", changed },
			},
		]).description;
	expect(news(5)).toContain("(+5 wood)");
	expect(news(-4)).toContain("(-4 wood)");
});

it("registers no command name twice", () => {
	const names = COMMANDS.map((command) => `${command.type}:${command.name}`);
	expect(new Set(names).size).toBe(names.length);
});
