import { generateKeyPairSync, sign } from "node:crypto";
import process from "node:process";
import { userMention } from "discord.js";
import { describe, expect, it, vi } from "vitest";
import {
	badgeMessage,
	EMOJI_SITE,
	KUDOS_FORM_PREFIX,
	kudosForm,
	kudosGive,
	kudosGiveSubmit,
	kudosGiveUser,
	kudosShow,
	today,
} from "../src/handlers/kudos.ts";
import { encode, fragmentOf, KUDOS_URL, open } from "../src/kudos.ts";
import {
	asCommand,
	fakeClient,
	fakeInteraction,
	fakeUser,
	firstArg,
} from "./fakes.ts";

/** A key pair standing in for the site's, and a link it signed. */
async function signed(badge: Record<string, string>) {
	const pair = generateKeyPairSync("ed25519");
	// The raw 32-byte key ends the DER encoding.
	const publicKey = pair.publicKey
		.export({ format: "der", type: "spki" })
		.subarray(-32)
		.toString("base64url");
	const payload = fragmentOf(encode({ ...badge, k: "test-1" }));
	const sig = sign(null, Buffer.from(payload), pair.privateKey);
	return {
		link: `${KUDOS_URL}#${payload}.${sig.toString("base64url")}`,
		keys: [{ id: "test-1", owner: "Tester", publicKey }],
	};
}

interface Reply {
	content?: string;
	files?: { attachment: Buffer; name: string }[];
	components?: { components: { url: string }[] }[];
	embeds?: { description?: string }[];
	flags?: number;
	allowedMentions?: { users: string[] };
}

/** The link the reply's button opens. */
const buttonUrl = (reply: Reply) => reply.components?.[0]?.components[0]?.url;

describe("kudos links", () => {
	it("round-trips a badge", async () => {
		const link = encode({ t: "Fucking Řidič", i: "🚗", r: "epic", to: "iva" });
		expect(link.startsWith(`${KUDOS_URL}#1.`)).toBe(true);
		const { badge, issuer } = await open(link);
		expect(badge).toEqual({
			t: "Fucking Řidič",
			i: "🚗",
			r: "epic",
			to: "iva",
		});
		expect(issuer).toBeNull();
	});

	it("opens a link the site made", async () => {
		// Encoded by the site's own codec: "Test", from diraven.
		const { badge } = await open(
			`${KUDOS_URL}#1.q1YqUbJSCkktLlHSUUqqVLJSSsksSixLzVOqBQA`,
		);
		expect(badge.t).toBe("Test");
	});

	it("checks signatures", async () => {
		const { link, keys } = await signed({ t: "Signed", r: "unique" });
		expect((await open(link, keys)).issuer).toBe("Tester");
		await expect(open(link)).rejects.toMatchObject({ code: "unknown_key" });
		const forged = link.replace(/\.[^.]+$/, `.${"A".repeat(86)}`);
		await expect(open(forged, keys)).rejects.toMatchObject({
			code: "bad_signature",
		});
	});

	it("rejects an unsigned unique badge and broken links", async () => {
		await expect(
			open(encode({ t: "Fake", r: "unique" })),
		).rejects.toMatchObject({
			code: "unsigned",
		});
		await expect(open("https://example.com/")).rejects.toMatchObject({
			code: "broken_link",
		});
		await expect(open("#1.%%%")).rejects.toMatchObject({ code: "broken_link" });
	});
});

// Drawing needs resvg and the fonts; here it stands in, and the real drawing is
// checked below when they are at hand.
const drawn: string[] = [];
vi.mock("../src/site_card.ts", () => ({
	siteCard: vi.fn(async (link: string) => {
		drawn.push(link);
		return Buffer.from("png");
	}),
}));

describe("badgeMessage", () => {
	it("posts the site's card with a button opening the full card", async () => {
		const message = await badgeMessage("link");
		expect(message).not.toHaveProperty("embeds");
		expect(message.files[0]?.name).toBe("card.png");
		expect(drawn.at(-1)).toBe("link");
		expect(message.components[0]?.components[0]?.url).toBe("link");
	});

	it("dates in Kyiv", () => {
		expect(today(new Date("2026-12-14T22:30:00Z"))).toBe("2026-12-15");
	});
});

/** A sent kudos form for member 2, from user 1, with these field values. */
function sentForm(
	values: Record<string, string>,
	picked: Record<string, string> = {},
) {
	const member = fakeUser({ id: "2", username: "iva" });
	return Object.assign(
		fakeInteraction({
			user: fakeUser({ id: "1", username: "diraven" }),
			client: fakeClient([member]),
		}),
		{
			customId: `${KUDOS_FORM_PREFIX}2`,
			fields: {
				getTextInputValue: (id: string) => values[id] ?? "",
				getStringSelectValues: (id: string) => (picked[id] ? [picked[id]] : []),
			},
		},
	);
}

/** The custom ids of a form's fields, in order. */
const fieldIds = (form: ReturnType<typeof kudosForm>) =>
	form.components.map((row) =>
		"component" in row ? row.component.custom_id : undefined,
	);

describe("the kudos form", () => {
	it("opens from /kudos and from the member's Apps menu", async () => {
		const member = fakeUser({ id: "2", displayName: "Iva" });
		const command = fakeInteraction({ users: { member } });
		await kudosGive(asCommand(command), { db: {} as never });
		const fromCommand = firstArg<ReturnType<typeof kudosForm>>(
			command.showModal,
		);
		expect(fromCommand.custom_id).toBe(`${KUDOS_FORM_PREFIX}2`);
		expect(fromCommand.title).toBe("Досягнення для Iva");

		const menu = Object.assign(fakeInteraction(), { targetUser: member });
		await kudosGiveUser(menu as never, { db: {} as never });
		expect(firstArg(menu.showModal)).toEqual(fromCommand);
	});

	it("asks four things, with a link to copy an emoji from", () => {
		const form = kudosForm(fakeUser({ id: "2", displayName: "Iva" }) as never);
		expect(fieldIds(form)).toEqual([
			"rarity",
			"icon",
			undefined,
			"title",
			"description",
		]);
		const [rarity, icon, hint] = form.components;
		expect(hint && "content" in hint && hint.content).toContain(EMOJI_SITE);
		expect(icon && "component" in icon && icon.component).toMatchObject({
			value: "🏆",
		});
		const options =
			rarity && "component" in rarity && "options" in rarity.component
				? rarity.component.options
				: [];
		expect(options.map((option) => option.value)).not.toContain("unique");
		expect(options.find((option) => option.default)?.value).toBe("common");
	});

	it("posts the badge to the member, from whoever sent it", async () => {
		vi.useFakeTimers({
			now: new Date("2026-12-13T10:00:00Z"),
			toFake: ["Date"],
		});
		const interaction = sentForm(
			{ title: "Anhedonic Mountains", icon: "🔥" },
			{ rarity: "epic" },
		);
		await kudosGiveSubmit(interaction as never, { db: {} as never });

		// Deferred first: drawing the card can outlast Discord's three seconds.
		expect(interaction.deferReply).toHaveBeenCalled();
		const payload = firstArg<Reply>(interaction.editReply);
		expect(payload.content).toContain(userMention("2"));
		expect(payload.allowedMentions).toEqual({ users: ["2"] });
		const { badge } = await open(buttonUrl(payload) ?? "");
		expect(badge).toMatchObject({
			t: "Anhedonic Mountains",
			to: "iva",
			by: "diraven",
			i: "🔥",
			r: "epic",
			on: "2026-12-13",
		});
		vi.useRealTimers();
	});

	it("falls back to the trophy when the icon is cleared", async () => {
		const interaction = sentForm({ title: "x", icon: " " });
		await kudosGiveSubmit(interaction as never, { db: {} as never });
		const { badge } = await open(
			buttonUrl(firstArg<Reply>(interaction.editReply)) ?? "",
		);
		expect(badge.i).toBe("🏆");
	});

	it("answers a bad icon privately", async () => {
		const interaction = sentForm({ title: "x", icon: "abc" });
		await kudosGiveSubmit(interaction as never, { db: {} as never });
		const payload = firstArg<Reply>(interaction.reply);
		expect(payload.flags).toBeDefined();
		expect(payload.embeds?.[0]?.description).toContain("емодзі");
		expect(interaction.editReply).not.toHaveBeenCalled();
	});
});

describe("/kudos_show", () => {
	it("shows a badge from a link, on the site's address", async () => {
		const { link } = await signed({ t: "x" });
		const interaction = fakeInteraction({
			strings: { link: link.replace(KUDOS_URL, "https://evil.example/") },
		});
		// Unknown key: answered privately, not thrown.
		await kudosShow(asCommand(interaction), { db: {} as never });
		expect(firstArg<Reply>(interaction.reply).flags).toBeDefined();

		const plain = encode({ t: "Plain", d: "Text" });
		const other = fakeInteraction({
			strings: { link: plain.replace(KUDOS_URL, "https://evil.example/") },
		});
		await kudosShow(asCommand(other), { db: {} as never });
		expect(buttonUrl(firstArg<Reply>(other.editReply))).toBe(plain);
		expect(drawn.at(-1)).toBe(plain);
	});
});

// The real drawing, end to end: needs resvg (RESVG_PATH) and the image's fonts
// (FONTS_PATH), so it runs on demand. CI draws a card in the image it builds.
describe.runIf(process.env.RESVG_PATH)("siteCard", () => {
	it("draws the site's card, in Ukrainian", async () => {
		const { cardFor, siteCard } = await vi.importActual<
			typeof import("../src/site_card.ts")
		>("../src/site_card.ts");
		const link = encode({ t: "Test 🇺🇦", r: "epic", on: "2026-12-13" });
		const png = await siteCard(link);
		expect(png.subarray(1, 4).toString()).toBe("PNG");
		// Twice the card's width, for sharp text on dense screens.
		expect(png.readUInt32BE(16)).toBe(824);
		const { badge } = await open(link);
		expect(cardFor(badge, null)).toMatch(/ЕПІЧНИЙ.*13 груд/s);
	});
});
