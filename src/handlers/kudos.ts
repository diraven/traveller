/**
 * `/kudos` makes an achievement badge for a member and posts it as an
 * embed whose title opens the full badge on the kudos site; `/kudos_show` does
 * the same for an existing badge link. Badges made here are unsigned, so a
 * unique one, which only exists signed, is refused; a signed one shows fine.
 */
import { ButtonStyle, ComponentType, userMention } from "discord.js";
import type { CommandHandler } from "../context.ts";
import { ephemeralError } from "../discord.ts";
import {
	BadgeError,
	type BadgeErrorCode,
	encode,
	KUDOS_URL,
	open,
	type Tier,
} from "../kudos.ts";
import { siteCard } from "../site_card.ts";

export const TIER_LABELS: Record<Tier, string> = {
	common: "Звичайне досягнення",
	uncommon: "Незвичайне досягнення",
	rare: "Рідкісне досягнення",
	epic: "Епічне досягнення",
	legendary: "Легендарне досягнення",
	unique: "Унікальне досягнення",
};

const ERRORS: Record<BadgeErrorCode, string> = {
	broken_link: "Посилання пошкоджене.",
	too_big: "Значок завеликий.",
	no_title: "Значку потрібна назва.",
	too_long: "Текст задовгий.",
	bad_icon: "Іконка - це один емодзі або до двох літер.",
	bad_tier: "Невідома рідкість.",
	bad_date: "Дата має виглядати як 2026, 2026-12 або 2026-12-13.",
	newer_version: "Значок зроблено новішою версією kudos.",
	unsigned: "Цей значок не підписаний, тож він не справжній.",
	unknown_key: "Значок підписано невідомим ключем.",
	bad_signature: "Підпис значка не збігається.",
};

/** Today in Kyiv, as YYYY-MM-DD. */
export function today(now = new Date()): string {
	return new Intl.DateTimeFormat("en-CA", { timeZone: "Europe/Kyiv" }).format(
		now,
	);
}

const CARD = "card.png";

/**
 * The badge as the site draws it, with a button opening the full card:
 * Discord opens images in its own viewer, so the picture itself can't link
 * anywhere. Drawing takes a browser, which can outlast Discord's three seconds
 * to answer, so the commands defer their reply first.
 */
export async function badgeMessage(link: string) {
	return {
		files: [{ attachment: await siteCard(link), name: CARD }],
		components: [
			{
				type: ComponentType.ActionRow,
				components: [
					{
						type: ComponentType.Button,
						style: ButtonStyle.Link,
						label: "Відкрити на kudos",
						url: link,
					},
				],
			},
		],
	};
}

/** Replies with a private error for a broken badge; anything else is rethrown. */
async function badgeErrors(
	interaction: Parameters<CommandHandler>[0],
	run: () => Promise<void>,
): Promise<void> {
	try {
		await run();
	} catch (error) {
		if (!(error instanceof BadgeError)) {
			throw error;
		}
		await interaction.reply(ephemeralError("Помилка", ERRORS[error.code]));
	}
}

/** `/kudos`: a new badge from whoever ran the command to the picked member. */
export const kudosGive: CommandHandler = (interaction) =>
	badgeErrors(interaction, async () => {
		const member = interaction.options.getUser("member", true);
		const rarity = interaction.options.getString("rarity") ?? "common";
		if (rarity === "unique") {
			await interaction.reply(
				ephemeralError(
					"Помилка",
					"Унікальні досягнення підписані, і вручати їх може лише DiRaven.",
				),
			);
			return;
		}
		const link = encode({
			t: interaction.options.getString("title", true),
			d: interaction.options.getString("description") ?? undefined,
			i: interaction.options.getString("icon") ?? undefined,
			r: rarity,
			to: member.username,
			by: interaction.user.username,
			on: today(),
		});
		await open(link);
		await interaction.deferReply();
		await interaction.editReply({
			content: `${userMention(interaction.user.id)} вручає досягнення ${userMention(member.id)}!`,
			...(await badgeMessage(link)),
			allowedMentions: { users: [member.id] },
		});
	});

/** `/kudos_show`: the badge behind a link, signature checked. */
export const kudosShow: CommandHandler = (interaction) =>
	badgeErrors(interaction, async () => {
		const { fragment } = await open(
			interaction.options.getString("link", true),
		);
		// Rebuilt on the site's address, so the button never links elsewhere.
		const link = `${KUDOS_URL}#${fragment}`;
		await interaction.deferReply();
		await interaction.editReply(await badgeMessage(link));
	});
