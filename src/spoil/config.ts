/**
 * Every rule and number of the Spoil game. Raise `RULES_VERSION` with any
 * change here: each logged event carries it, so results before and after a
 * tuning change can be told apart.
 */
export const RULES_VERSION = 1;

export const MATERIALS = ["food", "wood", "stone", "scrap"] as const;
export type Material = (typeof MATERIALS)[number];
export type Amounts = Partial<Record<Material, number>>;

export const BUILDINGS = ["storage", "palisade"] as const;
export type Building = (typeof BUILDINGS)[number];

export const ACTIONS = [
	"hunt",
	"chop",
	"mine",
	"scavenge",
	"guard",
	"build",
	"repair",
] as const;
export type Action = (typeof ACTIONS)[number];

/** The lengths an action can have, and what each pays per hour. */
export const BLOCKS = { 2: 1, 4: 1.25, 8: 1.5 } as const;
export type Block = keyof typeof BLOCKS;

export const HOURS = { perDay: 8, cap: 24, start: 8 } as const;

export const FOOD_PER_HOUR = 1;
/** What an action achieves without enough food. */
export const HUNGRY_EFFICIENCY = 0.5;

/** Materials gathered per hour. */
export const YIELD: Record<"hunt" | "chop" | "mine" | "scavenge", Amounts> = {
	hunt: { food: 2 },
	chop: { wood: 1 },
	mine: { stone: 1 },
	scavenge: { food: 0.15, wood: 0.15, stone: 0.15, scrap: 0.75 },
};

export const GUARD = {
	defencePerHour: 3,
	scrapPerHour: 0.25,
	wearPerDay: 2,
} as const;

/** The cost of a community's first building, and of repairing one in full. */
export const BUILDING_WORK = 12;
export const BUILDING_MATERIALS: Record<Building, Amounts> = {
	storage: { wood: 12, stone: 12 },
	palisade: { wood: 24 },
};
/** Each building standing, of either kind, makes the next this much dearer. */
export const COST_GROWTH = 1.5;

export const BUILDING_HEALTH = 100;

/** How much of each material one storage keeps from decaying. */
export const STORAGE_CAPACITY = 50;
export const PALISADE_DEFENCE = 10;

/** Daily decay rate of what doesn't fit in storage. */
export const DECAY_PER_DAY: Record<Material, number> = {
	food: 0.1,
	wood: 0.03,
	stone: 0.01,
	scrap: 0.02,
};

export const RAID = {
	perDay: 1 / 3,
	/** The share of the stock taken and the health one building loses, with no
	 * defence. Both halve when defence reaches `halvedAt`. */
	loot: 0.3,
	damage: 60,
	halvedAt: 50,
	/** The share of the guards' defence a raid uses up. */
	guardsLost: 0.25,
} as const;

/** Enough for a first storage, with a little over for decay. */
export const START: Record<Material, number> = {
	food: 30,
	wood: 15,
	stone: 15,
	scrap: 4,
};

export const EVENT_CHANCE_PER_HOUR = 0.02;

export interface GameEvent {
	id: string;
	material: Material;
	change: number;
}

/** Each event's wording is in `text.ts`, under its id. */
export const EVENTS: Record<Action, readonly GameEvent[]> = {
	hunt: [
		{ id: "canned_food", material: "food", change: 5 },
		{ id: "old_snares", material: "scrap", change: 5 },
		{ id: "dogs_in_traps", material: "food", change: -4 },
		{ id: "broken_trap", material: "scrap", change: -4 },
	],
	chop: [
		{ id: "woodpile", material: "wood", change: 5 },
		{ id: "mushrooms", material: "food", change: 5 },
		{ id: "rotten_logs", material: "wood", change: -4 },
		{ id: "snapped_axe", material: "scrap", change: -4 },
	],
	mine: [
		{ id: "loose_bricks", material: "stone", change: 5 },
		{ id: "buried_toolbox", material: "scrap", change: 5 },
		{ id: "cave_in", material: "wood", change: -4 },
		{ id: "cracked_slabs", material: "stone", change: -4 },
	],
	scavenge: [
		{ id: "pantry", material: "food", change: 5 },
		{ id: "car_wreck", material: "scrap", change: 5 },
		{ id: "torn_bag", material: "scrap", change: -4 },
		{ id: "spoiled_cans", material: "food", change: -4 },
	],
	guard: [
		{ id: "grateful_traveller", material: "food", change: 5 },
		{ id: "dropped_pack", material: "scrap", change: 5 },
		{ id: "watch_fire", material: "wood", change: -4 },
		{ id: "night_snacks", material: "food", change: -4 },
	],
	build: [
		{ id: "spare_planks", material: "wood", change: 5 },
		{ id: "old_foundation", material: "stone", change: 5 },
		{ id: "bad_measure", material: "wood", change: -4 },
		{ id: "bent_nails", material: "scrap", change: -4 },
	],
	repair: [
		{ id: "salvaged_beams", material: "wood", change: 5 },
		{ id: "box_of_screws", material: "scrap", change: 5 },
		{ id: "wet_mortar", material: "stone", change: -4 },
		{ id: "split_boards", material: "wood", change: -4 },
	],
};
