/**
 * Loads and saves the Spoil game. `takeAction` is the only thing that moves a
 * community forward: the world stands still until someone acts.
 */
import type { Pool } from "pg";

import { type Queryable, transaction } from "../db.ts";
import {
	BUILDINGS,
	type Building,
	HOURS,
	MATERIALS,
	type Material,
	RULES_VERSION,
} from "./config.ts";
import {
	type ActionResult,
	act,
	type Community,
	catchUp,
	defence,
	hoursNow,
	type Move,
	newCommunity,
	type RaidResult,
	type Random,
	type Refusal,
	raid,
} from "./rules.ts";

const DAY = 24 * 60 * 60 * 1000;

/** The guards' defence is kept with the materials, under this name. */
const GUARDS = "defence";

export interface ActionRequest {
	guildId: string;
	guildName: string;
	userId: string;
	move: Move;
	clock: () => Date;
	random: Random;
}

export type ActionReport =
	| { status: "elsewhere"; home: string }
	| { status: "refused"; newcomer: boolean; refusal: Refusal }
	| {
			status: "done";
			newcomer: boolean;
			hoursLeft: number;
			result: ActionResult;
			news: News[];
	  };

/** What the whole community hears about, as it is logged in `spoil_events`. */
export type News =
	| {
			kind: "event";
			details: { event: string; material: Material; changed: number };
	  }
	| { kind: "build"; details: { building: Building; count: number } }
	| { kind: "raid"; details: Omit<RaidResult, "community"> };

export interface StatusReport {
	community: Community | null;
	/** Distinct characters who acted in the last seven days. */
	workers: number;
	news: (News & { at: Date })[];
	/** The caller's character, whichever server is its home. */
	character: { hours: number; home: string; isHere: boolean } | null;
}

const daysBetween = (from: Date, to: Date) =>
	Math.max(0, (to.getTime() - from.getTime()) / DAY);

async function loadCommunity(
	db: Queryable,
	guildId: string,
): Promise<Community> {
	const community = newCommunity();
	const stock = await db.query<{ resource: string; amount: number }>(
		"SELECT resource, amount FROM spoil_community_stock WHERE guild_id = $1",
		[guildId],
	);
	const amounts = new Map(stock.rows.map((row) => [row.resource, row.amount]));
	for (const material of MATERIALS) {
		community.stock[material] = amounts.get(material) ?? 0;
	}
	community.guards = amounts.get(GUARDS) ?? 0;

	const buildings = await db.query<{
		building: Building;
		count: number;
		progress: number;
		health: number;
	}>(
		`SELECT building, count, progress, health
     FROM spoil_community_buildings WHERE guild_id = $1`,
		[guildId],
	);
	for (const { building, count, progress, health } of buildings.rows) {
		community.buildings[building] = { count, progress, health };
	}
	return community;
}

async function saveCommunity(
	db: Queryable,
	guildId: string,
	community: Community,
	now: Date,
): Promise<void> {
	await db.query(
		`INSERT INTO spoil_community_stock (guild_id, resource, amount)
     SELECT $1, * FROM unnest($2::text[], $3::double precision[])
     ON CONFLICT (guild_id, resource) DO UPDATE SET amount = EXCLUDED.amount`,
		[
			guildId,
			[...MATERIALS, GUARDS],
			[...MATERIALS.map((m) => community.stock[m]), community.guards],
		],
	);
	const states = BUILDINGS.map((building) => community.buildings[building]);
	await db.query(
		`INSERT INTO spoil_community_buildings
       (guild_id, building, count, progress, health)
     SELECT $1, * FROM unnest(
       $2::text[], $3::integer[], $4::double precision[], $5::double precision[]
     )
     ON CONFLICT (guild_id, building) DO UPDATE SET
       count = EXCLUDED.count,
       progress = EXCLUDED.progress,
       health = EXCLUDED.health`,
		[
			guildId,
			[...BUILDINGS],
			states.map((state) => state.count),
			states.map((state) => state.progress),
			states.map((state) => state.health),
		],
	);
	await db.query(
		"UPDATE spoil_communities SET ticked_at = $2 WHERE guild_id = $1",
		[guildId, now],
	);
}

async function lastTick(db: Queryable, guildId: string): Promise<Date | null> {
	const { rows } = await db.query<{ ticked_at: Date }>(
		"SELECT ticked_at FROM spoil_communities WHERE guild_id = $1",
		[guildId],
	);
	return rows[0]?.ticked_at ?? null;
}

interface CharacterRow {
	public_id: string;
	guild_id: string;
	home: string;
	hours: number;
	hours_at: Date;
}

async function findCharacter(
	db: Queryable,
	userId: string,
): Promise<CharacterRow | null> {
	const { rows } = await db.query<CharacterRow>(
		`SELECT ch.public_id, ch.guild_id, co.name AS home, ch.hours, ch.hours_at
     FROM spoil_characters ch JOIN spoil_communities co USING (guild_id)
     WHERE ch.user_id = $1`,
		[userId],
	);
	return rows[0] ?? null;
}

/**
 * Locks the community, creating it if it's new, so its members' moves happen
 * one after another. Returns whether it was created.
 */
async function lockCommunity(
	db: Queryable,
	guildId: string,
	name: string,
): Promise<boolean> {
	const { rowCount } = await db.query(
		`INSERT INTO spoil_communities (guild_id, name) VALUES ($1, $2)
     ON CONFLICT (guild_id) DO NOTHING`,
		[guildId, name],
	);
	await db.query("UPDATE spoil_communities SET name = $2 WHERE guild_id = $1", [
		guildId,
		name,
	]);
	return Boolean(rowCount);
}

function newsFrom(result: ActionResult, raided: RaidResult | null): News[] {
	const news: News[] = [];
	if (result.event) {
		const { id, material, changed } = result.event;
		news.push({ kind: "event", details: { event: id, material, changed } });
	}
	if (result.built) {
		news.push({ kind: "build", details: result.built });
	}
	if (raided) {
		const { community: _, ...details } = raided;
		news.push({ kind: "raid", details });
	}
	return news;
}

export async function takeAction(
	pool: Pool,
	{ guildId, guildName, userId, move, clock, random }: ActionRequest,
): Promise<ActionReport> {
	return transaction(pool, async (db) => {
		// One move at a time per user: without this, two first moves made at once
		// in different servers would both try to set a home.
		await db.query("SELECT pg_advisory_xact_lock($1::bigint)", [userId]);
		const existing = await findCharacter(db, userId);
		if (existing && existing.guild_id !== guildId) {
			return { status: "elsewhere", home: existing.home };
		}

		const isNew = await lockCommunity(db, guildId, guildName);
		// Read only once the lock is held, so time never runs backwards.
		const now = clock();
		if (isNew) {
			await saveCommunity(db, guildId, newCommunity(), now);
		}
		if (!existing) {
			await db.query(
				`INSERT INTO spoil_characters (user_id, guild_id, hours, hours_at, joined_at)
         VALUES ($1, $2, $3, $4, $4)`,
				[userId, guildId, HOURS.start, now],
			);
		}
		const character = existing ?? (await findCharacter(db, userId));
		const tickedAt = await lastTick(db, guildId);
		if (!character || !tickedAt) {
			throw new Error("A community or character just saved is missing.");
		}
		const log = (kind: string, details: object) =>
			db.query(
				`INSERT INTO spoil_events (guild_id, character_id, kind, details, created_at)
         VALUES ($1, $2, $3, $4, $5)`,
				[
					guildId,
					character.public_id,
					kind,
					JSON.stringify({ rules: RULES_VERSION, ...details }),
					now,
				],
			);

		const newcomer = !existing;
		const days = daysBetween(tickedAt, now);
		const before = catchUp(await loadCommunity(db, guildId), days);
		const hours = hoursNow(
			character.hours,
			daysBetween(character.hours_at, now),
		);
		const result = act(before, hours, move, random);
		if ("reason" in result) {
			await log("refused", { ...move, refusal: result });
			return { status: "refused", newcomer, refusal: result };
		}
		const raided = raid(before, result.community, days, random);
		const hoursLeft = Math.max(0, hours - move.hours);

		const after = raided?.community ?? result.community;
		await saveCommunity(db, guildId, after, now);
		await db.query(
			"UPDATE spoil_characters SET hours = $2, hours_at = $3 WHERE user_id = $1",
			[userId, hoursLeft, now],
		);
		const { community: _, event: _event, built: _built, ...done } = result;
		await log("action", {
			...move,
			...done,
			hoursLeft,
			days,
			before: { ...before, defence: defence(before) },
		});
		const news = newsFrom(result, raided);
		for (const { kind, details } of news) {
			await log(kind, { days, ...details });
		}
		return { status: "done", newcomer, hoursLeft, result, news };
	});
}

/** The current state for display: nothing is saved and nothing is rolled. */
export async function readStatus(
	db: Queryable,
	guildId: string,
	userId: string,
	now: Date,
): Promise<StatusReport> {
	const character = await findCharacter(db, userId);
	const tickedAt = await lastTick(db, guildId);
	const workers = await db.query<{ count: number }>(
		`SELECT count(DISTINCT character_id)::integer AS count FROM spoil_events
     WHERE guild_id = $1 AND kind = 'action' AND created_at > $2`,
		[guildId, new Date(now.getTime() - 7 * DAY)],
	);
	const news = await db.query<News & { at: Date }>(
		`SELECT kind, details, created_at AS at FROM spoil_events
     WHERE guild_id = $1 AND kind IN ('event', 'build', 'raid')
     ORDER BY id DESC LIMIT 5`,
		[guildId],
	);
	return {
		community: tickedAt
			? catchUp(await loadCommunity(db, guildId), daysBetween(tickedAt, now))
			: null,
		workers: workers.rows[0]?.count ?? 0,
		news: news.rows,
		character: character && {
			hours: hoursNow(character.hours, daysBetween(character.hours_at, now)),
			home: character.home,
			isHere: character.guild_id === guildId,
		},
	};
}
