import { describe, expect, it } from "vitest";

import {
	ACTIONS,
	BUILDING_HEALTH,
	EVENTS,
	RAID,
	START,
} from "../src/spoil/config.ts";
import {
	type ActionResult,
	act,
	type Community,
	catchUp,
	hoursNow,
	type Move,
	newCommunity,
	raid,
} from "../src/spoil/rules.ts";
import { EVENT_TEXT } from "../src/spoil/text.ts";

/** Rolls that never trigger anything, then the given ones first. */
const rolls = (...values: number[]) => {
	const queue = [...values];
	return () => queue.shift() ?? 0.999;
};

function community(change: (state: Community) => void = () => {}): Community {
	const state = newCommunity();
	change(state);
	return state;
}

function done(state: Community, move: Move, random = rolls()): ActionResult {
	const result = act(state, 24, move, random);
	if ("reason" in result) {
		throw new Error(`Refused: ${JSON.stringify(result)}`);
	}
	return result;
}

describe("hours", () => {
	it("come at 8 a day, up to the cap, and never run backwards", () => {
		expect(hoursNow(0, 0.5)).toBe(4);
		expect(hoursNow(10, 7)).toBe(24);
		expect(hoursNow(5, -1)).toBe(5);
	});
});

describe("catchUp", () => {
	it("decays only what doesn't fit in storage", () => {
		const before = community((c) => {
			c.buildings.storage.count = 1;
			c.stock.food = 150;
			c.stock.wood = 50;
		});
		const after = catchUp(before, 2);
		expect(after.stock.food).toBeCloseTo(50 + 100 * Math.exp(-0.2));
		expect(after.stock.wood).toBe(50);
		expect(before.stock.food).toBe(150);
	});

	it("gives the same result in many small steps as in one", () => {
		const start = community((c) => {
			c.guards = 40;
		});
		let stepped = start;
		for (let i = 0; i < 100; i++) {
			stepped = catchUp(stepped, 0.1);
		}
		const once = catchUp(start, 10);
		expect(stepped.stock.food).toBeCloseTo(once.stock.food);
		expect(stepped.guards).toBeCloseTo(once.guards);
	});

	it("wears the guards' defence down to nothing, but not below", () => {
		const start = community((c) => {
			c.guards = 5;
		});
		expect(catchUp(start, 1).guards).toBe(3);
		expect(catchUp(start, 30).guards).toBe(0);
	});
});

describe("act", () => {
	it("pays more per hour for longer blocks", () => {
		const wood = (hours: 2 | 4 | 8) =>
			done(newCommunity(), { action: "chop", hours }).gained.wood;
		expect([wood(2), wood(4), wood(8)]).toEqual([2, 5, 12]);
	});

	it("eats food, and gets half as much done without enough of it", () => {
		const fed = done(newCommunity(), { action: "chop", hours: 8 });
		expect(fed.community.stock.food).toBe(START.food - 8);

		const hungry = done(
			community((c) => {
				c.stock.food = 3;
			}),
			{ action: "hunt", hours: 8 },
		);
		expect(hungry.efficiency).toBe(0.5);
		expect(hungry.community.stock.food).toBe(12);
	});

	it("refuses without enough hours, materials or damage", () => {
		const state = community((c) => {
			c.stock.scrap = 1;
		});
		expect(act(state, 6, { action: "hunt", hours: 8 }, rolls())).toEqual({
			reason: "hours",
			missing: 2,
		});
		expect(act(state, 24, { action: "guard", hours: 8 }, rolls())).toEqual({
			reason: "materials",
			missing: { scrap: 1 },
		});
		expect(act(state, 24, { action: "repair", hours: 2 }, rolls())).toEqual({
			reason: "nothing_damaged",
		});
	});

	it("finishes the first storage in one long block", () => {
		const { built, community: after } = done(newCommunity(), {
			action: "build",
			building: "storage",
			hours: 8,
		});
		expect(built).toEqual({ building: "storage", count: 1 });
		expect(after.buildings.storage.progress).toBeCloseTo(0);
		expect(after.stock).toMatchObject({
			wood: START.wood - 12,
			stone: START.stone - 12,
		});
	});

	it("makes each building dearer, whichever kind came before", () => {
		const { work, used } = done(
			community((c) => {
				c.buildings.palisade.count = 2;
				c.stock.wood = c.stock.stone = 100;
			}),
			{ action: "build", building: "storage", hours: 8 },
		);
		expect(work?.share).toBeCloseTo(1 / 1.5 ** 2);
		// The same materials per hour of work, however dear the building.
		expect(used.wood).toBeCloseTo(12);
	});

	it("carries leftover work over to the next building", () => {
		const { community: after } = done(
			community((c) => {
				c.buildings.storage.progress = 0.75;
			}),
			{ action: "build", building: "storage", hours: 8 },
		);
		expect(after.buildings.storage).toMatchObject({ count: 1, progress: 0.75 });
	});

	it("repairs the most damaged building, paying only for what it fixed", () => {
		const { community: after, used } = done(
			community((c) => {
				c.buildings.storage = { count: 1, progress: 0, health: 80 };
				c.buildings.palisade = { count: 1, progress: 0, health: 75 };
			}),
			{ action: "repair", hours: 8 },
		);
		expect(after.buildings.palisade.health).toBe(BUILDING_HEALTH);
		expect(after.buildings.storage.health).toBe(80);
		expect(used.wood).toBe(6);
	});

	it("applies an event, taking no more than there is", () => {
		// Below the chance, then the third event: dogs, for 4 food.
		const { event, community: after } = done(
			community((c) => {
				c.stock.food = 2;
			}),
			{ action: "hunt", hours: 2 },
			rolls(0, 0.5),
		);
		expect(event?.id).toBe("dogs_in_traps");
		expect(event?.changed).toBe(-4);
		expect(after.stock.food).toBe(0);
	});
});

describe("raid", () => {
	const standing = community((c) => {
		c.stock = { food: 100, wood: 100, stone: 0, scrap: 0 };
		c.buildings.storage.count = 2;
	});

	it("comes with a chance that grows with the time passed", () => {
		const chance = 1 - Math.exp(-RAID.perDay * 3);
		expect(raid(standing, standing, 3, rolls(chance))).toBeNull();
		expect(raid(standing, standing, 3, rolls(chance - 0.01))).not.toBeNull();
		expect(raid(standing, standing, 0, rolls(0))).toBeNull();
	});

	it("loots and damages less the better the defence", () => {
		const guarded = community((c) => {
			Object.assign(c, structuredClone(standing));
			c.guards = 40;
			c.buildings.palisade.count = 1;
		});
		const open = raid(standing, standing, 3, rolls(0, 0));
		const safe = raid(guarded, guarded, 3, rolls(0, 0));
		expect(open?.looted.food).toBeCloseTo(30);
		expect(safe?.looted.food).toBeCloseTo(15);
		expect(open?.damaged?.health).toBeCloseTo(60);
		expect(safe?.damaged?.health).toBeCloseTo(30);
		// Palisades never wear down; the guards' part does.
		expect(safe?.defenceAfter).toBeCloseTo(40);
	});

	it("destroys an undefended building on the second hit, contents and all", () => {
		const first = raid(standing, standing, 3, rolls(0, 0));
		expect(first?.damaged?.destroyed).toBe(false);
		expect(first?.community.buildings.storage).toMatchObject({
			count: 2,
			health: 40,
		});

		const hurt = first?.community as Community;
		const second = raid(hurt, hurt, 3, rolls(0, 0));
		expect(second?.damaged?.destroyed).toBe(true);
		expect(second?.community.buildings.storage).toMatchObject({
			count: 1,
			health: BUILDING_HEALTH,
		});
		// 70 food, 21 looted, and half of the 49 left was in that storage.
		expect(second?.lostInside.food).toBeCloseTo(24.5);
		expect(second?.community.stock.food).toBeCloseTo(24.5);
	});

	it("can't take what the current action brought in", () => {
		const before = community((c) => {
			c.stock.food = 0;
		});
		const after = community((c) => {
			c.stock.food = 24;
		});
		expect(raid(before, after, 3, rolls(0))?.community.stock.food).toBe(24);
	});

	it("only loots when nothing is standing", () => {
		const bare = newCommunity();
		expect(raid(bare, bare, 3, rolls(0))?.damaged).toBeNull();
	});
});

it("has wording for every event", () => {
	const ids = ACTIONS.flatMap((action) => EVENTS[action].map((e) => e.id));
	expect(Object.keys(EVENT_TEXT).sort()).toEqual([...ids].sort());
});
