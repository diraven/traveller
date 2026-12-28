# Traveler

A simplistic discord bot developed for select Ukrainian discord communities.

Runs as a gateway client on Railway. State lives in Postgres. Layout: `src/bot.rs` (gateway loop and event routing), `src/commands.rs` (definitions, registered on connect), `src/handlers/` (one file or directory per command), `src/db.rs` and `migrations/` (persistence), `tests/` (integration tests against a stand-in for Discord).

Written in Rust on top of [twilight](https://twilight.rs). The Dockerfile compiles a release binary in one stage and copies it into a plain Alpine image, so the compiler does not ship.

Commands: `/faq`, `/slap`, `/rusni_pyzda`, `/verify`, `/verification`, `/bans_sharing`, `/kudos` and `/kudos_show` (achievement badges from [kudos](https://kudos.diraven.com), made in a form), plus "Поширити бан" and "Вручити досягнення" entries in a user's right-click "Apps" menu. The dictionary commands were dropped: sum.in.ua is unreachable and sum20ua.com put a captcha in front of its API.

# Development

```sh
docker compose up -d              # Postgres on localhost:5432
cp .env.example .env
vi .env                           # bot token from the Developer Portal
cargo run -- migrate              # optional, the bot also migrates on startup
cargo fmt && cargo clippy --all-targets
cargo test                        # database tests need TEST_DATABASE_URL
cargo run                         # registers commands globally; reload Discord to see changes
```

Database tests run only when pointed at a throwaway database. Each one works in a schema of its own, but point them somewhere other than the development database above all the same:

```sh
docker run --rm -e POSTGRES_PASSWORD=test -e POSTGRES_DB=traveller_test -p 55432:5432 postgres:18-alpine
TEST_DATABASE_URL=postgres://postgres:test@localhost:55432/traveller_test cargo test
```

The tests that draw kudos cards run only with `FONTS_PATH` set (see [Deployment](#deployment)). Install the commit hooks once with `lefthook install` ([lefthook](https://lefthook.dev)).

# Database

Plain SQL migrations in `migrations/`, applied in filename order and recorded in `schema_migrations`. The bot applies pending migrations at startup, so a deploy needs no separate step.

Snowflakes live in `bigint` columns. Note that `id_` means different things per table - the guild snowflake in `guilds`, the banned user's snowflake in `bans_sharing_bans`, and a surrogate `bigserial` in `bans_sharing_trusted_moderators`.

# Deployment

Railway builds the Dockerfile and deploys every push to `main`. To roll back, redeploy an earlier deployment in Railway. The service needs:

- A Postgres service, with `DATABASE_URL` pointing at it, or the standard `PGHOST`/`PGUSER`/`PGPASSWORD`/`PGDATABASE` variables.
- `DISCORD_TOKEN` (or `DISCORD_BOT_TOKEN`) from the Developer Portal.
- Optionally `SENTRY_DSN` for error reporting, and `RELEASE` to tag it.
- Optionally `FONTS_PATH`, a directory with the Inter and Noto Color Emoji fonts, which kudos cards are drawn with, and any others for letters that Inter lacks (Open Sans adds Hebrew). The image installs Alpine's, in the default `/usr/share/fonts`; on Debian and Ubuntu the packages are `fonts-inter`, `fonts-noto-color-emoji` and `fonts-open-sans`.

Kudos cards are drawn by the kudos site's own code, copied to `kudos/`. After the design changes there, [copy it again](kudos/README.md).

No privileged gateway intents are needed: the bot uses Guilds and Guild Moderation. It does need the **View Audit Log** permission on each server, which is how it notices bans.

# Шаринг банів між серверами

Бот розташований на мережі українських серверів та може повідомляти вам про бан якщо на іншому сервері когось забанили.

Для підключення до сповіщень про бани треба:

- Запросити бота на свій сервер: https://discord.com/oauth2/authorize?client_id=966727208586584135&permissions=268519556&scope=bot%20applications.commands
- Налаштувати канал сповіщень за допомогою `/bans_sharing set_channel`.
- Перевірити що все налаштовано правильно за допомогою `/bans_sharing check_config`.

Бот сам помічає бани в аудит лозі і питає у вашому каналі сповіщень, чи поширювати бан на інші сервери. Якщо бан стався коли бот був недоступний - скористайтеся командою `/bans_sharing share` або натисніть на користувача правою кнопкою і оберіть "Apps" → "Поширити бан".

Кожен бан опрацьовується один раз на всю мережу серверів. Якщо ви натиснули "Не поширювати" або пропустили запит - поширити той самий бан пізніше вже не вийде.

## ЧаПи

### Режими

Бот може працювати в двох режимах:

1. Якщо у бота є право на бан - повідомлення про бани будуть інтерактивні та матимуть кнопки "забанити" та "проігнорувати".
2. Якщо у бота немає права на бан - він просто буде постити повідомлення з командою бану яку треба буде скопіпастити у віконце введення повідомлення.

### Як оформити бан?

Баньте як зручно - бот сам запитає, чи поширювати бан. Повідомлення про бан надійде на інші сервери підключені до системи. Постарайтесь чітко вказати причину бану з посиланнями на скріншоти. Тоді шанси що ваш бан також застосують на інших серверах значно вищі.

### Кому можна довіряти?

Довірений модератор (`/bans_sharing add_trusted_moderator <ідентифікатор>`) отримує право банити на вашому сервері без вашого підтвердження. Саме рішення про бан лишається за тим модератором. Додавайте в довірені лише тих, кому справді довіряєте.

### Це безпечно?

В режимі без права на бан - так. Ніяких прав у бота крім як дивитися аудит лог, постити повідомлення в визначений канал і створювати слеш-команди нема. Тому використовувати його безпечно. Найгірше що може статися - бот запостить повідомлення сумнівного контенту в канали в який ви йому дозволили писати.

В режимі коли у бота є право на бан - ви фактично даєте право бану власнику бота, тобто мені. Чи варта зручність натискання кнопки замість копіювання команди такого ризику - вирішувати вам.

### Мені заважають інші слеш-команди бота. Як їх прибрати?

Discord дозволяє забрати доступ до використання окремих слеш-команд по ролях. Користуйтеся.

### А може краще окремого бота конкретно під цю задачу?

В ідеалі, так. Треба зробити окремого бота який не робитиме нічого крім повідомлення про бани. Можливо, колись. Або ні.
