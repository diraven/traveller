-- The Spoil community survival game. A server is a community; its rows survive
-- the bot leaving, so there is deliberately no foreign key to guilds.

CREATE TABLE spoil_communities (
  guild_id bigint PRIMARY KEY,
  name text NOT NULL,
  ticked_at timestamptz NOT NULL DEFAULT now(),
  created_at timestamptz NOT NULL DEFAULT now()
);

-- Food, wood, stone, scrap, and the defence the guards built up.
CREATE TABLE spoil_community_stock (
  guild_id bigint NOT NULL REFERENCES spoil_communities ON DELETE CASCADE,
  resource text NOT NULL,
  amount double precision NOT NULL DEFAULT 0,
  PRIMARY KEY (guild_id, resource)
);

-- progress is the finished share (0 to 1) of the next building of the kind.
-- Raids wear down one building of each kind at a time, and health is that one's;
-- the others stand at full health.
CREATE TABLE spoil_community_buildings (
  guild_id bigint NOT NULL REFERENCES spoil_communities ON DELETE CASCADE,
  building text NOT NULL,
  count integer NOT NULL DEFAULT 0,
  progress double precision NOT NULL DEFAULT 0,
  health double precision NOT NULL DEFAULT 100,
  PRIMARY KEY (guild_id, building)
);

CREATE TABLE spoil_characters (
  user_id bigint PRIMARY KEY,
  public_id uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
  guild_id bigint NOT NULL REFERENCES spoil_communities ON DELETE CASCADE,
  hours double precision NOT NULL,
  hours_at timestamptz NOT NULL DEFAULT now(),
  joined_at timestamptz NOT NULL DEFAULT now()
);

-- Append-only. character_id is spoil_characters.public_id with no foreign key:
-- deleting a character is what unlinks its events from a Discord user.
CREATE TABLE spoil_events (
  id bigserial PRIMARY KEY,
  guild_id bigint NOT NULL REFERENCES spoil_communities ON DELETE CASCADE,
  character_id uuid,
  kind text NOT NULL,
  details jsonb NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX ON spoil_events (guild_id, created_at);
