# The kudos site's card

`card.js`, `i18n.js` and `logo.js` are unchanged copies of the [kudos site](https://github.com/diraven/kudos)'s files in `src/`, at commit `dd32d29767f4eabf9f8ea12106b34036e2703cfd`. They hold the whole design of a card, so the bot runs them rather than having a design of its own: see `src/site_card.rs`.

Don't edit them here. After the design changes on the site, copy them again and update the commit above:

```sh
kudos/update.sh <commit>
```

`setup.js` is the bot's own: what a browser has and the engine lacks.
