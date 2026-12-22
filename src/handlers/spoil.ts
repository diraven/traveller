/** `/do` and `/status`, the whole of the Spoil community survival game. */
import { MessageFlags } from "discord.js";
import type { Pool } from "pg";

import type { CommandHandler } from "../context.ts";
import type { Action, Block, Building } from "../spoil/config.ts";
import type { Move, Random } from "../spoil/rules.ts";
import { readStatus, takeAction } from "../spoil/store.ts";
import * as text from "../spoil/text.ts";

/**
 * Takes the pool rather than the context's database, because a move needs a
 * transaction, which has to stay on one connection.
 */
export function spoilDo(
	pool: Pool,
	clock = () => new Date(),
	random: Random = Math.random,
): CommandHandler {
	return async (interaction) => {
		const { options, guild, user } = interaction;
		// Discord only lets through the choices in `commands.ts`.
		const action = options.getSubcommand() as Action;
		const hours = options.getInteger("hours", true) as Block;
		const move: Move =
			action === "build"
				? {
						action,
						hours,
						building: options.getString("what", true) as Building,
					}
				: { action, hours };

		// Waiting for others in the community can outlast Discord's three seconds.
		await interaction.deferReply({ flags: MessageFlags.Ephemeral });
		const report = await takeAction(pool, {
			guildId: guild.id,
			guildName: guild.name,
			userId: user.id,
			move,
			clock,
			random,
		});
		if (report.status === "elsewhere") {
			await interaction.editReply({ embeds: [text.elsewhere(report.home)] });
			return;
		}
		if (report.status === "refused") {
			await interaction.editReply({
				embeds: [text.refused(report.refusal, report.newcomer)],
			});
			return;
		}
		await interaction.editReply({ embeds: [text.debrief(move, report)] });
		if (report.news.length > 0) {
			await interaction.followUp({ embeds: [text.communityNews(report.news)] });
		}
	};
}

export const spoilStatus: CommandHandler = async (interaction, ctx) => {
	const report = await readStatus(
		ctx.db,
		interaction.guild.id,
		interaction.user.id,
		new Date(),
	);
	await interaction.reply({
		embeds: [text.status(report)],
		flags: MessageFlags.Ephemeral,
	});
};
