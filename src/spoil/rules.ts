/**
 * The Spoil game's rules as pure functions over a community's state. The time
 * passed and the random source come from the caller, so nothing here needs a
 * database or a clock. Functions return new states and leave their input alone.
 */
import {
	type Action,
	type Amounts,
	BLOCKS,
	type Block,
	BUILDING_HEALTH,
	BUILDING_MATERIALS,
	BUILDING_WORK,
	BUILDINGS,
	type Building,
	COST_GROWTH,
	DECAY_PER_DAY,
	EVENT_CHANCE_PER_HOUR,
	EVENTS,
	FOOD_PER_HOUR,
	type GameEvent,
	GUARD,
	HOURS,
	HUNGRY_EFFICIENCY,
	MATERIALS,
	type Material,
	PALISADE_DEFENCE,
	RAID,
	START,
	STORAGE_CAPACITY,
	YIELD,
} from "./config.ts";

/** Returns a number from 0 up to, but not including, 1. */
export type Random = () => number;

export interface BuildingState {
	count: number;
	/** The finished share of the next building of this kind. */
	progress: number;
	/** Of the one building raids are wearing down; at 0 it is destroyed. */
	health: number;
}

export interface Community {
	stock: Record<Material, number>;
	/** What the guards built up; palisades come on top, see `defence`. */
	guards: number;
	buildings: Record<Building, BuildingState>;
}

export type Move =
	| { action: Exclude<Action, "build">; hours: Block }
	| { action: "build"; building: Building; hours: Block };

export type Refusal =
	| { reason: "hours"; missing: number }
	| { reason: "materials"; missing: Amounts }
	| { reason: "nothing_damaged" };

export interface ActionResult {
	community: Community;
	efficiency: number;
	/** Materials used up, food included. */
	used: Amounts;
	gained: Amounts;
	defenceGained: number;
	/** The building worked on, and the share of it that was built or repaired. */
	work: { building: Building; share: number } | null;
	/** Set when the work finished a building: how many now stand. */
	built: { building: Building; count: number } | null;
	event: (GameEvent & { changed: number }) | null;
}

export interface RaidResult {
	community: Community;
	defenceBefore: number;
	defenceAfter: number;
	looted: Amounts;
	/** The building hit and the health it lost. */
	damaged: { building: Building; health: number; destroyed: boolean } | null;
	/** What was lost inside a destroyed storage. */
	lostInside: Amounts;
}

/** Absorbs floating-point error, so 0.1 + 0.2 worth of wood pays for 0.3. */
const EPSILON = 1e-9;

export function newCommunity(): Community {
	return {
		stock: { ...START },
		guards: 0,
		buildings: {
			storage: { count: 0, progress: 0, health: BUILDING_HEALTH },
			palisade: { count: 0, progress: 0, health: BUILDING_HEALTH },
		},
	};
}

export function defence(community: Community): number {
	return (
		community.guards + community.buildings.palisade.count * PALISADE_DEFENCE
	);
}

/** How much of each material is safe from decay. */
export function capacity(community: Community): number {
	return community.buildings.storage.count * STORAGE_CAPACITY;
}

/** What the community's next building costs, as a multiple of the first. */
export function costFactor({ buildings }: Community): number {
	return COST_GROWTH ** (buildings.storage.count + buildings.palisade.count);
}

export function hoursNow(stored: number, days: number): number {
	return Math.min(HOURS.cap, stored + Math.max(0, days) * HOURS.perDay);
}

/** The building kind `repair` works on, or null when nothing is damaged. */
function mostDamaged({ buildings }: Community): Building | null {
	const building =
		buildings.palisade.health < buildings.storage.health
			? "palisade"
			: "storage";
	return buildings[building].health + EPSILON < BUILDING_HEALTH
		? building
		: null;
}

/** Applies the decay and wear of the days since the last tick. */
export function catchUp(community: Community, days: number): Community {
	const next = structuredClone(community);
	const safe = capacity(community);
	for (const material of MATERIALS) {
		const amount = next.stock[material];
		if (amount > safe) {
			next.stock[material] =
				safe + (amount - safe) * Math.exp(-DECAY_PER_DAY[material] * days);
		}
	}
	next.guards = Math.max(0, next.guards - GUARD.wearPerDay * days);
	return next;
}

function scale(amounts: Amounts, factor: number): Amounts {
	const scaled: Amounts = {};
	for (const material of MATERIALS) {
		const amount = amounts[material];
		if (amount) {
			scaled[material] = amount * factor;
		}
	}
	return scaled;
}

function pickEvent(move: Move, random: Random): GameEvent | null {
	if (random() >= EVENT_CHANCE_PER_HOUR * move.hours) {
		return null;
	}
	const events = EVENTS[move.action];
	return events[Math.floor(random() * events.length)] ?? null;
}

/** Carries out a move, or says why it can't be done. */
export function act(
	community: Community,
	hoursLeft: number,
	move: Move,
	random: Random,
): ActionResult | Refusal {
	if (hoursLeft + EPSILON < move.hours) {
		return { reason: "hours", missing: move.hours - hoursLeft };
	}

	const next = structuredClone(community);
	const { stock, buildings } = next;
	const food = FOOD_PER_HOUR * move.hours;
	const efficiency = stock.food + EPSILON >= food ? 1 : HUNGRY_EFFICIENCY;
	// Effort in base hours: what a longer block pays, less what hunger costs.
	const effort = move.hours * BLOCKS[move.hours] * efficiency;

	let inputs: Amounts = {};
	let gained: Amounts = {};
	let defenceGained = 0;
	let work: ActionResult["work"] = null;

	switch (move.action) {
		case "guard":
			inputs = { scrap: GUARD.scrapPerHour * move.hours };
			defenceGained = effort * GUARD.defencePerHour;
			break;
		case "build": {
			const factor = costFactor(community);
			const share = effort / (BUILDING_WORK * factor);
			work = { building: move.building, share };
			inputs = scale(BUILDING_MATERIALS[move.building], factor * share);
			break;
		}
		case "repair": {
			const building = mostDamaged(community);
			if (!building) {
				return { reason: "nothing_damaged" };
			}
			const share = Math.min(
				1 - buildings[building].health / BUILDING_HEALTH,
				effort / BUILDING_WORK,
			);
			work = { building, share };
			inputs = scale(BUILDING_MATERIALS[building], share);
			break;
		}
		default:
			gained = scale(YIELD[move.action], effort);
	}

	const missing: Amounts = {};
	for (const material of MATERIALS) {
		const short = (inputs[material] ?? 0) - stock[material];
		if (short > EPSILON) {
			missing[material] = short;
		}
	}
	if (Object.keys(missing).length > 0) {
		return { reason: "materials", missing };
	}

	const used: Amounts = { ...inputs, food: Math.min(food, stock.food) };
	for (const material of MATERIALS) {
		stock[material] =
			Math.max(0, stock[material] - (used[material] ?? 0)) +
			(gained[material] ?? 0);
	}
	next.guards += defenceGained;

	let built: ActionResult["built"] = null;
	if (work && move.action === "repair") {
		buildings[work.building].health += work.share * BUILDING_HEALTH;
	} else if (work) {
		const target = buildings[work.building];
		target.progress += work.share;
		if (target.progress + EPSILON >= 1) {
			target.progress = Math.max(0, target.progress - 1);
			target.count += 1;
			built = { building: work.building, count: target.count };
		}
	}

	const picked = pickEvent(move, random);
	let event: ActionResult["event"] = null;
	if (picked) {
		const before = stock[picked.material];
		stock[picked.material] = Math.max(0, before + picked.change);
		event = { ...picked, changed: stock[picked.material] - before };
	}

	return {
		community: next,
		efficiency,
		used,
		gained,
		defenceGained,
		work,
		built,
		event,
	};
}

/**
 * Rolls for a raid over the days since the last tick. The raiders came while
 * the players were away, so they can't take what the current action brought in:
 * `before` is the community as the action found it, `after` as it left it.
 */
export function raid(
	before: Community,
	after: Community,
	days: number,
	random: Random,
): RaidResult | null {
	if (random() >= 1 - Math.exp(-RAID.perDay * days)) {
		return null;
	}
	const next = structuredClone(after);
	const { stock, buildings } = next;
	const defenceBefore = defence(after);
	const exposure = RAID.halvedAt / (RAID.halvedAt + defenceBefore);

	const looted: Amounts = {};
	const reachable: Record<Material, number> = { ...stock };
	for (const material of MATERIALS) {
		const exposed = Math.min(before.stock[material], stock[material]);
		const loot = exposed * RAID.loot * exposure;
		reachable[material] = exposed - loot;
		if (loot > 0) {
			looted[material] = loot;
			stock[material] -= loot;
		}
	}

	let damaged: RaidResult["damaged"] = null;
	const lostInside: Amounts = {};
	const standing = BUILDINGS.reduce((sum, b) => sum + buildings[b].count, 0);
	if (standing > 0) {
		const building =
			random() * standing < buildings.storage.count ? "storage" : "palisade";
		const target = buildings[building];
		const health = RAID.damage * exposure;
		const destroyed = target.health <= health + EPSILON;
		damaged = { building, health, destroyed };
		if (!destroyed) {
			target.health -= health;
		} else {
			if (building === "storage") {
				const safe = capacity(after);
				for (const material of MATERIALS) {
					const lost = Math.min(reachable[material], safe) / target.count;
					if (lost > 0) {
						lostInside[material] = lost;
						stock[material] -= lost;
					}
				}
			}
			target.count -= 1;
			target.health = BUILDING_HEALTH;
		}
	}
	next.guards *= 1 - RAID.guardsLost;

	return {
		community: next,
		defenceBefore,
		defenceAfter: defence(next),
		looted,
		damaged,
		lostInside,
	};
}
