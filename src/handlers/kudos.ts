/**
 * `/kudos` and the "Вручити досягнення" user menu entry open a form for an
 * achievement badge for a member; sending it posts the badge as the site's card
 * with a button opening it on the kudos site. `/kudos_show` does the same for
 * an existing badge link. Badges made here are unsigned, so the form offers
 * every rarity but unique, which only exists signed; a signed one shows fine.
 */
import {
	type APIModalInteractionResponseCallbackData,
	ButtonStyle,
	ComponentType,
	TextInputStyle,
	type User,
	userMention,
} from "discord.js";
import type {
	CommandHandler,
	ModalHandler,
	UserCommandHandler,
} from "../context.ts";
import { ephemeralError } from "../discord.ts";
import {
	BadgeError,
	type BadgeErrorCode,
	encode,
	KUDOS_URL,
	LIMITS,
	open,
	TIERS,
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
	interaction: Parameters<CommandHandler>[0] | Parameters<ModalHandler>[0],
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

/** The form's custom id: the prefix, then the member the badge is for. */
export const KUDOS_FORM_PREFIX = "kudos:give:";

const FIELD = {
	title: "title",
	description: "description",
	icon: "icon",
	rarity: "rarity",
} as const;

/** Where to copy an emoji from: a form's text field has no emoji picker. */
export const EMOJI_SITE = `${KUDOS_URL}emoji/?lang=uk`;

/** A badge sent without an icon gets the site's default. */
const DEFAULT_ICON = "🏆";

/** Discord caps a modal's title at 45 characters. */
const formTitle = (name: string) => {
	const title = `Досягнення для ${name}`;
	return title.length > 45 ? `${title.slice(0, 44)}…` : title;
};

/**
 * The form for a badge for `member`: five parts, Discord's most, rarity first.
 * The icon is pasted in, with a link below it to copy one from; the rarity
 * offers everything but unique.
 * The date is always the day it's given, so it isn't asked.
 */
export function kudosForm(
	member: User,
): APIModalInteractionResponseCallbackData {
	const text = (
		label: string,
		custom_id: string,
		extra: {
			style?: TextInputStyle;
			required?: boolean;
			max_length?: number;
			placeholder?: string;
			value?: string;
			description?: string;
		} = {},
	) => {
		const { description, ...input } = extra;
		return {
			type: ComponentType.Label as const,
			label,
			...(description ? { description } : {}),
			component: {
				type: ComponentType.TextInput as const,
				custom_id,
				style: TextInputStyle.Short,
				required: false,
				...input,
			},
		};
	};
	return {
		custom_id: `${KUDOS_FORM_PREFIX}${member.id}`,
		title: formTitle(member.displayName),
		components: [
			{
				type: ComponentType.Label,
				label: "Рідкість",
				component: {
					type: ComponentType.StringSelect,
					custom_id: FIELD.rarity,
					options: TIERS.filter((tier) => tier !== "unique").map((tier) => ({
						label: TIER_LABELS[tier],
						value: tier,
						default: tier === "common",
					})),
				},
			},
			text("Іконка", FIELD.icon, {
				max_length: 24,
				value: DEFAULT_ICON,
				description: "Один емодзі або до двох літер.",
			}),
			{
				type: ComponentType.TextDisplay,
				content: `[обрати емоджі](${EMOJI_SITE})`,
			},
			text("Назва", FIELD.title, { required: true, max_length: LIMITS.t }),
			text("Опис", FIELD.description, {
				style: TextInputStyle.Paragraph,
				max_length: LIMITS.d,
				placeholder: "Що зроблено, у рядок-два.",
			}),
		],
	};
}

/** `/kudos`: the form for the picked member. */
export const kudosGive: CommandHandler = async (interaction) => {
	await interaction.showModal(
		kudosForm(interaction.options.getUser("member", true)),
	);
};

/** "Вручити досягнення" in a member's Apps menu: the form for them. */
export const kudosGiveUser: UserCommandHandler = async (interaction) => {
	await interaction.showModal(kudosForm(interaction.targetUser));
};

/** The sent form: a badge from whoever sent it to the member it was for. */
export const kudosGiveSubmit: ModalHandler = (interaction) =>
	badgeErrors(interaction, async () => {
		const member = await interaction.client.users.fetch(
			interaction.customId.slice(KUDOS_FORM_PREFIX.length),
		);
		const field = (id: string) =>
			interaction.fields.getTextInputValue(id).trim() || undefined;
		const link = encode({
			t: field(FIELD.title),
			d: field(FIELD.description),
			i: field(FIELD.icon) ?? DEFAULT_ICON,
			r: interaction.fields.getStringSelectValues(FIELD.rarity)[0] ?? "common",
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
