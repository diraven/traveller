# Spoil proof of concept: a community survival game in traveller

## Intent

Spoil is a planned multiplayer, asynchronous survival RPG (design docs in the `diraven/spoil` repo). Its full design needs a web app; this proof of concept shelves that and ships the smallest playable seed of it as two slash commands in traveller.

Each Discord server is a community of survivors in the ruins of the modern world. Members spend their daily hours on actions (hunting, chopping wood, scavenging, standing guard, building) that feed a shared stockpile, while unstored resources rot, defence wears down and raiders strike. The question it answers: will a server's members keep coming back to look after something they share? Everything bigger (skills, crafting, locations, cooperation between communities) builds on a yes.

The prior art is the owner's earlier `/crab` command: one command, instant payoff, and people kept using it. The proof of concept aims for that weight, one command and a quick reply, with a shared goal behind it.

## Goals

- Players return on their own to keep their community fed and protected, and to finish its buildings.
- Specialization pays: spending a long block on one action beats splitting time across several, so members naturally split the work.
- Nobody needs to be online at the same time, and absence is never punished: a quiet week costs progress, never the community.

## Non-goals

- PvP and communities interacting with each other.
- Skills, crafting, items and gear, locations and travel, personal conditions such as sleep or exhaustion.
- Images and cards. Replies are text and Discord components.
- Moving a character between communities.

## Anti-goals

- **Chore-ware.** Upkeep with nothing to aim for. Buildings and lucky events exist to prevent it.
- **Spiral of death.** A hungry community must never become unable to recover.
- **Grinding beats playing.** A script that acts constantly must gain nothing over a human who spends their hours once every three days.

## Constraints

- **Runs inside traveller** on its existing gateway connection. No HTTP endpoint and no web pages.
- **No scheduler.** The bot never posts unprompted; the world advances only when a player acts.
- **Stays clear of protected post-apocalyptic IP.** No "Zone", "stalker", or "anomaly" and "artifact" in that franchise's sense, no exclusion-zone framing. The setting is the remains of the modern world after an apocalypse whose cause is deliberately undecided (see Open setting questions).
- **Traveller's stack and conventions:** discord.js, Postgres with plain SQL migrations applied at startup, Node running TypeScript by stripping types, Vitest, Biome. Commands register globally, so `/do` and `/status` appear on every server traveller is in; server admins can restrict them under Integrations.
- **Spoil's terminology** (`docs/terminology.md` in `diraven/spoil`): the player's move is an **action** (never "activity"), its report is a **debrief**, the server-level group is a **community** (a new term, to be added there).

## Approaches

1. **Inside traveller (chosen).** New commands and migrations in traveller, reusing its database, deployment and error reporting. Fastest, and the owner's communities can play without inviting anything. The costs are accepted: the game appears on every traveller server, and a game bug shares a process with ban sharing.
2. **A separate bot in the spoil repo.** Opt-in per server and isolated from ban sharing, at the cost of a second Discord application, a second Coolify service and copied startup code.
3. **A separate bot in a new repo.** As 2, with the design and code drifting apart across repos.

Also rejected along the way:

- **Static planning site.** Moving state through link fragments needed either copy-paste round trips or an internet-facing endpoint.
- **Channels as locations.** Discord's member list would reveal who is where.
- **A cron-driven world.** Needs a scheduler and a channel to post into.

## Design

### Commands

- **`/do <action> hours:<2|4|8>`** spends hours on an action. Actions: `hunt` (food), `chop` (wood), `mine` (stone), `scavenge` (a little of everything, mostly scrap), `guard` (defence), `build` (progress on the next storage).
- **`/status`** shows the community: stockpile, defence, buildings with progress, its last few events, the caller's own hours. Read-only: it computes the current state for display, persists nothing and rolls nothing.

The first `/do` a user runs in a server makes that server their home community and creates their character. In any other server, `/do` refuses and names their home. There is no confirmation step and no way to leave or start over in the proof of concept; the owner deletes a character by hand on request.

### Hours

- Each character gains 8 hours per real day, continuously, capped at 24. Anything above the cap is lost.
- Calculated on read: `hours = min(24, stored + (now − hours_at) × 8/24)`. No reset times and no global updates.
- A new character starts with 8 hours (builder's call, tunable).

### Yield

Each action has a base yield per hour. Longer blocks pay more per hour: 2h ×1, 4h ×1.25, 8h ×1.5. Chopping for 2 hours gives 2 wood; chopping for 8 gives 12. The longest block is one day's worth of hours, so a player who checks in every three days and one who acts the moment hours arrive (a script included) get the same best yield: three 8-hour blocks.

### Inputs

- **Food** is eaten by every action, per hour worked. Without enough food, the action runs at 50% efficiency.
- **Other inputs are required.** Guard also uses scrap; build uses wood and stone. If they're missing, `/do` refuses before spending any hours and says what's needed.
- Hunt, chop, mine and scavenge need only food, so a broke community can always work its way out.

### Community upkeep (deterministic, catches up exactly)

- **Defence** wears down linearly per day. It is not a material and never goes into storage.
- **Storage** is the only building. Each one holds a fixed amount of each material (food, wood, stone, scrap), so capacity is `storages × per-storage capacity`, per resource.
- **Decay.** The part of each material within capacity doesn't decay. The part above it decays exponentially at that material's rate (food fastest). So `amount = capacity + (amount₀ − capacity) × e^(−rate × elapsed)` while above capacity, and unchanged at or below it. Nothing needs tracking separately: what's stored is just `min(amount, capacity)`.
- **Upkeep.** Each storage consumes wood and stone per day, taken from the stockpile during catch-up. For each storage, its upkeep must stay below what it saves when full (capacity × the decay rates), so a well-used storage always pays for itself and an empty one doesn't.
- **Crumbling.** Unpaid upkeep accumulates as damage. When damage reaches a set number of days of one storage's upkeep, one storage crumbles, the damage resets, and whatever no longer fits starts decaying. Paying upkeep in full doesn't repair past damage. Applying crumbling once per catch-up rather than at the exact moment is fine.
- **Building.** `/do build` adds work toward the next storage and uses wood and stone per hour. When the work is done, the community has one more storage, and that's community news.
- **Fractional amounts.** Stored unrounded, shown rounded down, so frequent small ticks lose nothing to rounding.

### Raids (random)

- The chance of a raid during a tick is `1 − e^(−rate × elapsed)`, where `elapsed` is the time since the community's last tick. Acting often doesn't raise total risk over a week.
- At most one raid per tick, so a community left alone for two weeks takes one raid when someone returns, not fourteen.
- A raid takes a share of the stockpile that shrinks as defence grows, and uses up some defence. Storage protects against decay only, not raids: raids loot stored and unstored materials alike, and defence is what protects against them.

### Lucky and unlucky events

- Each action has a small table of events, good and bad, e.g. "found a woodpile someone left behind" (+wood) or "dogs got into the traps" (−food).
- Each event has a chance that grows with the hours spent, a line of text and a resource change. Events change resources only.
- The text commits to no particular cause of the apocalypse.

### Order of one `/do`

One transaction, with the community row locked (`SELECT … FOR UPDATE`) so simultaneous actions serialize:

1. **Catch up.** Apply hours regeneration, decay of unstored materials, defence decay, storage upkeep and crumbling from `ticked_at` to now. This is the state `/status` was already showing, so nothing surprising has happened yet.
2. **Resolve the player's action.** It acts on the state the player decided from: spend hours, apply inputs and yield, roll the action's event.
3. **Roll world events.** Roll for a raid over the elapsed time, then set `ticked_at` to now.
4. **Write the log.** One row in `spoil_events` per thing that happened.

### Visibility

- The **debrief** (what the player did, gained and spent, their hours left) is private: an ephemeral reply.
- **Community news** (raids, finished buildings, notable events) is a public follow-up to the same interaction, so it works in any channel without extra permissions. Discord shows who ran `/do`; anonymity is not a requirement for the proof of concept.
- `/status` is ephemeral.

### Language

Game text is in English. All player-facing strings sit in one module, so a translation later is cheap. Command and option names are English, like traveller's existing commands.

### Rules live in code

A config module holds every rule and number:

- resources
- action yields and the block multipliers
- inputs and the food cost per hour
- decay rates per material (above storage capacity) and for defence
- storage: build cost and work, capacity per material, upkeep per day, damage threshold for crumbling
- raid rate and loss formula
- the event tables
- the hours rate and cap
- starting stock

Tuning is a code change with tests. The database holds state only.

### Schema

```sql
CREATE TABLE spoil_communities (
  guild_id   bigint PRIMARY KEY,                -- no FK to guilds: see Retention
  name       text NOT NULL,                     -- the server's name, refreshed on every /do
  ticked_at  timestamptz NOT NULL DEFAULT now(),
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE spoil_community_stock (            -- food, wood, stone, scrap, defence
  guild_id bigint NOT NULL REFERENCES spoil_communities ON DELETE CASCADE,
  resource text NOT NULL,
  amount   double precision NOT NULL DEFAULT 0,
  PRIMARY KEY (guild_id, resource)
);

CREATE TABLE spoil_community_buildings (
  guild_id bigint NOT NULL REFERENCES spoil_communities ON DELETE CASCADE,
  building text NOT NULL,
  count    integer NOT NULL DEFAULT 0,             -- how many are standing
  progress double precision NOT NULL DEFAULT 0,  -- work toward the next one
  damage   double precision NOT NULL DEFAULT 0,  -- unpaid upkeep, toward crumbling
  PRIMARY KEY (guild_id, building)
);

CREATE TABLE spoil_characters (
  user_id   bigint PRIMARY KEY,
  public_id uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
  guild_id  bigint NOT NULL REFERENCES spoil_communities ON DELETE CASCADE,
  hours     double precision NOT NULL,            -- as of hours_at
  hours_at  timestamptz NOT NULL DEFAULT now(),
  joined_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE spoil_events (                      -- append-only
  id           bigserial PRIMARY KEY,
  guild_id     bigint NOT NULL REFERENCES spoil_communities ON DELETE CASCADE,
  character_id uuid,                             -- spoil_characters.public_id, no FK
  kind         text  NOT NULL,                   -- action | event | raid | build
  details      jsonb NOT NULL,
  created_at   timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ON spoil_events (guild_id, created_at);
```

- `name` lets `/do` name a player's home after the bot has left that server and its `guilds` row is gone.
- Stock and buildings are stored as rows, so adding a resource or a building needs no migration.
- `double precision` rather than `numeric`, because node-postgres returns `numeric` as a string.

### Retention and privacy

- **Communities survive the bot leaving a server.** There is no foreign key to `guilds`, so traveller's guild reconciliation deletes its own rows and leaves game state alone. If the bot comes back, the community is still there. The owner deletes communities by hand if needed.
- **Events are pseudonymous.** They reference a character by `public_id`, never by Discord user ID, and `details` never holds Discord IDs or names. Deleting a character's row on request removes the only link between its events and a Discord user. The event log is generated game data and is kept.
- **PRIVACY.md gains a section:** stored game data (characters tied to Discord user IDs, community state, a pseudonymous event log), that it's kept after the bot leaves a server, and that deleting your character on request unlinks the log.

## Open setting questions

- What the apocalypse was.
- Whether the world pits magic against technology; the owner is considering it.
- Neither affects the proof of concept: its actions and resources are mundane in any version.

## Left to the builder

- All tuning numbers: base yields, food per hour, spoilage, decay, raid rate and losses, building costs, starting stock, event chances. Start from the shapes above and aim for a community of 3 to 5 active players being able to hold steady and slowly build.
- Layout of the debrief and `/status`: embeds or the newer components, and whether `/do` uses subcommands or an action option.
- Module structure under `src/`. Keep the catch-up, the action resolution and the raid as pure functions with an injected clock and random source, so Vitest covers them without a database.
- Event text: a handful of events per action is enough.
