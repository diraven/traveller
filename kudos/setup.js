// What the site's code takes from a browser and QuickJS doesn't have. `graphemes` comes from Rust.
const MONTHS = ['січ.', 'лют.', 'бер.', 'квіт.', 'трав.', 'черв.', 'лип.', 'серп.', 'вер.', 'жовт.', 'лист.', 'груд.'];

globalThis.Intl = {
  Segmenter: class {
    segment(text) {
      return graphemes(text).map((segment) => ({ segment }));
    }
  },
  // Dates in Ukrainian, the only language the bot speaks, in the two forms cards have.
  DateTimeFormat: class {
    constructor(locale, { day }) {
      if (!locale.startsWith('uk')) throw new Error(`No dates in ${locale}.`);
      this.day = day;
    }
    format(date) {
      const month = `${MONTHS[date.getUTCMonth()]} ${date.getUTCFullYear()} р.`;
      return this.day ? `${date.getUTCDate()} ${month}` : month;
    }
  },
};
