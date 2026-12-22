# Spoil proof of concept: a community survival game in traveller

## Intent

Spoil is a planned multiplayer, asynchronous survival RPG (design docs in the `diraven/spoil` repo). Its full design needs a web app; this proof of concept shelves that and ships the smallest playable seed of it as two slash commands in traveller.

Each Discord server is a community of survivors in the ruins of the modern world. Members spend their daily hours on actions (hunting, chopping wood, scavenging, standing guard, building) that feed a shared stockpile, while unstored resources rot, defence wears down and raiders strike. The question it answers: will a server's members keep coming back to look after something they share? Everything bigger (skills, crafting, locations, cooperation between communities) builds on a yes.

**It's a yes if**, in at least one server, three or more people act in both the third and the fourth week after that server's first `/do`. The event log answers it.

The prior art is the owner's earlier `/crab` command: one command, instant payoff, and people kept using it. The proof of concept aims for that weight, one command and a quick reply, with a shared goal behind it.

## Goals

- Players return on their own to keep their community fed and protected, and to finish its buildings.
- Members cooperate through one shared stockpile and shared buildings.
- Nobody needs to be online at the same time, and absence is never punished: a quiet week costs at most one raid, so at most one building, never the community.

## Non-goals

- PvP and communities interacting with each other.
- Specialization. One player can hunt one day and chop the next, both at the best rate; rewarding a role needs skills, which come later.
- Skills, crafting, items and gear, locations and travel, personal conditions such as sleep or exhaustion.
- Images and cards. Replies are text and Discord components.
- Moving a character between communities.

## Anti-goals

- **Chore-ware.** Upkeep with nothing to aim for. Buildings and lucky events exist to prevent it.
- **Spiral of death.** A hungry community must never become unable to recover.
- **Grinding beats playing.** A script that acts constantly must gain nothing over a human who spends their hours on time, and little over one who checks in every three days.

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

- **`/do <action> hours:<2|4|8>`** spends hours on an action. Actions: `hunt` (food), `chop` (wood), `mine` (stone), `scavenge` (a little of everything, mostly scrap), `guard` (defence), `build <storage|palisade>` (progress on the next building of that kind), `repair` (fixes the most damaged building).
- **`/status`** shows the community: stockpile, defence, buildings with progress and health, its last few events, how many survivors worked this week (a count, no names), the caller's own hours. Read-only: it computes the current state for display, persists nothing and rolls nothing.

The first `/do` a user runs in a server makes that server their home community and creates their character. In any other server, `/do` refuses and names their home. There is no confirmation step and no way to leave or start over in the proof of concept; the owner deletes a character by hand on request.

### Hours

- Each character gains 8 hours per real day, continuously, capped at 24. Anything above the cap is lost.
- Calculated on read: `hours = min(24, stored + (now − hours_at) × 8/24)`. No reset times and no global updates.
- A new character starts with 8 hours (builder's call, tunable).

### Yield

Each action has a base yield per hour. Longer blocks pay more per hour: 2h ×1, 4h ×1.25, 8h ×1.5. Chopping for 2 hours gives 2 wood; chopping for 8 gives 12. The longest block is one day's worth of hours, so a player who checks in every three days and one who acts the moment hours arrive (a script included) get the same best yield: three 8-hour blocks. Coming later than that loses the hours above the cap.

### Inputs

- **Food** is eaten by every action, per hour worked. Without enough food, the action runs at 50% efficiency.
- **Other inputs are required.** Guard also uses scrap; building a storage uses wood and stone, a palisade wood only, in proportion to the work done; repairing uses the same materials as the building. If they're missing, `/do` refuses before spending any hours and says what's needed.
- Hunt, chop, mine and scavenge need only food, so a broke community can always work its way out.

### Community upkeep (deterministic, catches up exactly)

- **Defence** wears down linearly per day. It is not a material and never goes into storage.
- **Buildings.** There are two, storage and palisade. A community can build several of each. A finished building needs no upkeep and doesn't wear down with time; only raids damage it.
- **Storage.** Each one holds a fixed amount of each material (food, wood, stone, scrap), so capacity is `storages × per-storage capacity`, per resource.
- **Decay.** The part of each material within capacity doesn't decay. The part above it decays exponentially at that material's rate (food fastest). So `amount = capacity + (amount₀ − capacity) × e^(−rate × elapsed)` while above capacity, and unchanged at or below it. Nothing needs tracking separately: what's stored is just `min(amount, capacity)`.
- **Palisade.** Each palisade adds a fixed amount of defence that never wears down, on top of the defence guards build up. Raids see the sum.
- **Building.** `/do build <storage|palisade>` adds work toward the next building of that kind and uses its materials in proportion to that work. When the work is done, the community has one more, leftover work carries over, and that's community news.
- **Rising cost.** Each building costs 1.5 times the last in work and materials: `base × 1.5ⁿ`, where `n` counts storages and palisades together. This is the only thing that scales with community size: a big community is ahead by a few buildings, not by twenty times as many. Raids don't scale with the number of players, so a newcomer is never a burden; they barely trouble a big community, which is accepted because the proof of concept tests small ones.
- **Progress is a share.** It's stored as the finished share (0 to 1) of the next building, so finishing a building of the other kind raises the price of the remaining work without moving the progress back.
- **Fractional amounts.** Stored unrounded, shown rounded down, so frequent small ticks lose nothing to rounding.

### Raids (random)

- The chance of a raid during a tick is `1 − e^(−rate × elapsed)`, where `elapsed` is the time since the community's last tick. Acting often doesn't raise the chance of being raided at least once in a week.
- At most one raid per tick, so a community left alone for two weeks takes one raid when someone returns, not several. The flip side is that an active community sees more raids: at one per 3 days on average, about 2 a week with daily play against 0.9 with one weekly visit. That's accepted: it also produces far more.
- A raid loots a share of the stockpile, `30% × 50 / (50 + defence)`, damages a finished building and uses up some of the guards' defence. Unfinished work is safe.
- **Health.** Every building has 100 health points. A raid picks a kind of building at random, in proportion to how many of each stand, and one building of that kind loses `60 × 50 / (50 + defence)` health. Raids keep hitting the same building of a kind until it's repaired or its health reaches 0, and then it's destroyed. So an undefended building falls to the second raid, and a well-guarded one takes four or so.
- **A destroyed storage takes its contents with it.** Stored goods, the part of each material within capacity, count as spread evenly over the storages, so losing one of three loses a third of them. Goods above capacity lie outside, so they only face looting and decay. The next building is also cheaper again, which lets a community recover.
- **Repair.** `/do repair` fixes the most damaged building. Restoring all 100 health costs what the first building of that kind did, in work and materials, whatever the building cost, and a smaller repair costs its share. It refuses when nothing is damaged.
- Damage and destruction are community news.
- Raiders came while the players were away, and the news says so. They can't take what the current action just brought in: for each material, looting and a destroyed storage count from the smaller of the amounts before and after the action.
- Storage protects against decay only, not raids: raids loot stored and unstored materials alike, and defence is what protects against them.
- One hit destroying a building was rejected: a simulated community of 3 that never guards or repairs then ends the month with nothing standing about 9% of the time, against 2% with the rule above.

### Lucky and unlucky events

- Each action has a small table of events, good and bad, e.g. "found a woodpile someone left behind" (+wood) or "dogs got into the traps" (−food).
- Each event has a chance that grows with the hours spent, a line of text and a resource change. Events change resources only.
- The text commits to no particular cause of the apocalypse.

### Order of one `/do`

One transaction, with the community row locked (`SELECT … FOR UPDATE`) so simultaneous actions serialize:

1. **Catch up.** Apply hours regeneration, decay of unstored materials and defence decay from `ticked_at` to now. This is the state `/status` was already showing, so nothing surprising has happened yet.
2. **Resolve the player's action.** It acts on the state the player decided from: spend hours, apply inputs and yield, roll the action's event.
3. **Roll world events.** Roll for a raid over the elapsed time, sparing what step 2 brought in, then set `ticked_at` to now.
4. **Write the log.** One row in `spoil_events` per thing that happened (see Event log).

### Visibility

- The **debrief** (what the player did, gained and spent, their hours left) is private: an ephemeral reply.
- **Community news** (raids, finished and destroyed buildings, notable events) is a public follow-up to the same interaction, so it works in any channel without extra permissions. Discord shows who ran `/do`; anonymity is not a requirement for the proof of concept.
- `/status` is ephemeral.

### Event log

The log has to be enough to tune the numbers later, so `details` holds, besides `rules` (a version number of the config module, raised with every tuning change):

- `action`: the action, hours spent, hours left, efficiency, inputs used, amounts gained, days since the last tick, and the stock, defence, building progress and health before it.
- `event`: which event and what it changed.
- `raid`: days since the last tick, defence before and after, what was looted, which building was damaged and by how much, and, if it was destroyed, what was lost inside.
- `build`: the kind and the community's new building count.
- `refused`: the action, hours asked for and what was missing. A refused `/do` writes this row and changes nothing else, and it doesn't count as acting. Refusals for being in the wrong server aren't logged.

It shows who returns, what they choose, what they run short of and where they stop. It can't show what's fun, so the owner asks players directly.

### Language

Game text is in English. All player-facing strings sit in one module, so a translation later is cheap. Command and option names are English, like traveller's existing commands.

### Rules live in code

A config module holds every rule and number:

- resources
- action yields and the block multipliers
- inputs and the food cost per hour
- decay rates per material (above storage capacity) and for defence
- storage: base build cost and work, capacity per material
- palisade: base build cost and work, defence per palisade
- the building cost growth
- raid rate, loot and damage formulas
- repair cost
- the event tables
- the hours rate and cap
- starting stock

Tuning is a code change with tests. The database holds state only.

### Starting numbers

Checked by simulating 30 days with 3, 5, 20 and 100 players who act daily, every three days, weekly, or drop out. They play sensibly and spend everything they have, so real communities will be slower. All are meant to be retuned from the event log.

| Rule                          | Value                                                                                         |
| ----------------------------- | --------------------------------------------------------------------------------------------- |
| Food eaten                    | 1 per hour                                                                                    |
| Hunt, chop, mine              | 2 food, 1 wood, 1 stone per hour                                                              |
| Scavenge                      | 0.75 scrap and 0.15 of each other material per hour                                           |
| Guard                         | 3 defence per hour, uses 0.25 scrap per hour                                                  |
| Guards' defence wears down    | 2 per day                                                                                     |
| First building                | 12 work (one 8-hour block), plus 12 wood and 12 stone for a storage or 24 wood for a palisade |
| Cost growth                   | ×1.5 per building                                                                             |
| Storage capacity              | 50 of each material                                                                           |
| Palisade                      | 10 defence                                                                                    |
| Decay above capacity, per day | food 10%, wood 3%, scrap 2%, stone 1%                                                         |
| Raids                         | one per 3 days on average, using up 25% of the guards' defence                                |
| Building health               | 100                                                                                           |
| Raid loot and damage          | 30% of the stock and 60 health with no defence, half that at 50 defence                       |
| Full repair                   | 12 work, plus the materials of a first building of that kind                                  |
| Starting stock                | 30 food, 15 wood, 15 stone, 4 scrap                                                           |
| Lucky and unlucky events      | 2% chance per hour spent, about 5 of a material gained or 4 lost                              |

| Players (mixed) | First building | Buildings after 7 days | After 30 days |
| --------------- | -------------- | ---------------------- | ------------- |
| 3               | after 4 days   | 1                      | 4             |
| 5               | after 2 days   | 2                      | 5             |
| 20              | on day 1       | 6                      | 9             |
| 100             | on day 1       | 9                      | 13            |

Raids are felt but survivable. Buildings standing after 30 days, with destroyed buildings per month in brackets:

| Players (mixed) | Guard and repair | Repair only | Neither   |
| --------------- | ---------------- | ----------- | --------- |
| 3               | 3.8 (0.0)        | 3.1 (1.0)   | 2.9 (3.1) |
| 5               | 5.4 (0.0)        | 5.1 (0.4)   | 4.4 (2.8) |
| 20              | 9.0 (0.0)        | 9.0 (0.1)   | 7.5 (2.6) |

If four of five daily players leave for two weeks and one stays, that one player usually holds everything. If nobody guards or repairs, about one such community in four loses two or more buildings in those two weeks.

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
  progress double precision NOT NULL DEFAULT 0,  -- finished share of the next one, 0 to 1
  health   double precision NOT NULL DEFAULT 100,  -- of the one building raids are wearing down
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
  kind         text  NOT NULL,                   -- action | event | raid | build | refused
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
- **PRIVACY.md** limits its promise to delete a server's records when the bot is removed to configuration records, says game data is an exception, and gains a section: stored game data (characters tied to Discord user IDs, community state, a pseudonymous event log), that it's kept after the bot leaves a server, and that deleting your character on request unlinks the log.

## Open setting questions

- What the apocalypse was.
- Whether the world pits magic against technology; the owner is considering it.
- Neither affects the proof of concept: its actions and resources are mundane in any version.

## Left to the builder

- Adjusting the starting numbers, as long as a community of 3 to 5 active players can hold steady and slowly build, and guarding stays worth its hours.
- Database access for handlers: `Context.db` only offers single queries, and `/do` needs a transaction on one connection.
- Layout of the debrief and `/status`: embeds or the newer components, and whether `/do` uses subcommands or an action option.
- Module structure under `src/`. Keep the catch-up, the action resolution and the raid as pure functions with an injected clock and random source, so Vitest covers them without a database.
- Event text: a handful of events per action is enough.
