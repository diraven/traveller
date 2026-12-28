// The card's design, all of it: one SVG made from plain data, with no page, stylesheet or browser needed. The site, its
// editor, share images and other pages put this SVG in a page (render.js), and programs without a browser turn the
// very same text into a picture. Every value from a link is escaped before it goes in.
//
// SVG doesn't wrap text, so the caller says how wide text is: measure(text, { size, weight, italic, emoji }) returns
// { width, ascent, descent } in pixels. Browsers ask a canvas (canvasMeasure); others read the font files.
//
// The parts that move have a class, and style.css moves them. Without it, the card is a still picture.

import { LOGO_PATHS } from './logo.js';

// What a page around the card might have changed for its own text
const PLAIN = { direction: 'ltr', 'letter-spacing': 0, 'word-spacing': 0 };
const FONT = 'system-ui, -apple-system, "Segoe UI", Roboto, sans-serif';

const DEFAULT_ICON = '🏆';

const TIERS = {
  common: ['#8e8a99', '#c9c6d1'],
  uncommon: ['#2f9e44', '#8ce99a'],
  rare: ['#1c6fd6', '#74c0fc'],
  epic: ['#9b36e8', '#e599f7'],
  legendary: ['#f07800', '#ffd43b'],
  unique: ['#d6283b', '#ffd75e'],
};
const LIGHT = { surface: '#ffffff', text: '#1d1a26', muted: '#6b6578' };
const DARK = { surface: '#211e2e', text: '#f1eef9', muted: '#a59fb6' };
const NIGHT = { surface: '#1b1830', text: '#f3f0ff', muted: '#b9b0d8' };
const SKIES = {
  legendary: { low: ['#f07800', 0.34], high: ['#ffd43b', 0.2], horizon: '#2a1606', stars: ['#ffffff'], meteor: '#ffffff', kicker: '#f07800', glow: '#f07800' },
  unique: { low: ['#d6283b', 0.32], high: ['#8a5cff', 0.3], horizon: '#1b0f2e', stars: ['#ff8a98', '#ffe08a', '#c9b4ff'], meteor: '#ffd75e', kicker: '#ffd75e', glow: '#b0429d' },
};
// Tiers whose page is under a night sky too.
export const SKY_TIERS = Object.keys(SKIES);

// Every size on the card, in pixels: `small` in other pages, `medium` in the site's lists, `big` on a card's own page.
const MEDIUM = { padX: 14.4, padY: 11.2, hex: 72, gap: 11.2, label: 11.2, to: 12, bandPad: 4, bandGap: 9.6, title: 18.4, desc: 16, descGap: 6.4, foot: 12.8, footGap: 8, mark: 20, markTop: 2.4, stars: 30 };
const SIZES = {
  small: { ...MEDIUM, hex: 48, title: 16.8, desc: 14.4 },
  medium: MEDIUM,
  big: { padX: 20.8, padY: 16, hex: 84, gap: 16, label: 12.8, to: 14.4, bandPad: 6.4, bandGap: 14.4, title: 25.6, desc: 16.8, descGap: 11.2, foot: 14.4, footGap: 14.4, mark: 25.6, markTop: 4, stars: 60 },
};
const LINE = 1.5, TITLE_LINE = 1.25;
const BORDER = 1, SIDE = 4, RADIUS = 14, MARK_RIGHT = 9.6, FOOT_PAD = 6.4;

const EDGE = [[0, '#d6283b'], [1, '#8a5cff']]; // unique's border, from side to side

// ---- helpers ----

const n = (value) => String(Math.round(value * 100) / 100);
const esc = (text) => String(text).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`)
  // what XML can't hold at all
  .replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f\ufffe\uffff]|[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/g, '');
const tag = (name, attrs, ...children) => `<${name}${Object.entries(attrs).filter(([, v]) => v !== undefined).map(([k, v]) => ` ${k}="${typeof v === 'number' ? n(v) : esc(v)}"`).join('')}>${children.flat().filter(Boolean).join('')}</${name}>`;
const mix = (a, share, b) => `#${[1, 3, 5].map((i) => Math.round(parseInt(a.slice(i, i + 2), 16) * share + parseInt(b.slice(i, i + 2), 16) * (1 - share)).toString(16).padStart(2, '0')).join('')}`;

const segmenter = new Intl.Segmenter(undefined, { granularity: 'grapheme' });
const graphemes = (text) => [...segmenter.segment(text)].map((s) => s.segment);
const isLetters = (icon) => /^\p{L}{1,2}$/u.test(icon);

const stop = ([offset, color, opacity]) => tag('stop', { offset, 'stop-color': color, 'stop-opacity': opacity });
// A gradient at an angle across a box, the way CSS draws one.
function linear(id, degrees, { x, y, w, h }, stops) {
  const a = (degrees * Math.PI) / 180, half = (Math.abs(w * Math.sin(a)) + Math.abs(h * Math.cos(a))) / 2;
  const cx = x + w / 2, cy = y + h / 2, dx = Math.sin(a) * half, dy = -Math.cos(a) * half;
  return tag('linearGradient', { id, gradientUnits: 'userSpaceOnUse', x1: cx - dx, y1: cy - dy, x2: cx + dx, y2: cy + dy }, stops.map(stop));
}
// A soft ellipse around a point given in shares of the box, reaching its far corner.
function glow(id, fx, fy, { x, y, w, h }, stops) {
  const rx = Math.max(fx, 1 - fx) * w * Math.SQRT2, ry = Math.max(fy, 1 - fy) * h * Math.SQRT2;
  return tag('radialGradient', { id, gradientUnits: 'userSpaceOnUse', cx: 0, cy: 0, r: 1, gradientTransform: `translate(${n(x + fx * w)} ${n(y + fy * h)}) scale(${n(rx)} ${n(ry)})` }, stops.map(stop));
}
// A night sky for a box, from back to front: glows at the bottom and in a corner, each as [x, y, where it ends].
const nightSky = (id, night, box, [lowX, lowY, lowEnd], [highX, highY, highEnd]) => ({
  defs: [
    linear(`${id}-night`, 180, box, [[0, '#060512'], [0.6, '#110c28'], [1, night.horizon]]),
    glow(`${id}-high`, highX, highY, box, [[0, ...night.high], [highEnd, night.high[0], 0]]),
    glow(`${id}-low`, lowX, lowY, box, [[0, ...night.low], [lowEnd, night.low[0], 0]]),
  ],
  fills: ['night', 'high', 'low'].map((name) => `url(#${id}-${name})`),
});
const hexagon = (cx, cy, w) => {
  const h = w * 1.1547;
  return [[0, -0.5], [0.5, -0.25], [0.5, 0.25], [0, 0.5], [-0.5, 0.25], [-0.5, -0.25]].map(([x, y]) => `${n(cx + x * w)},${n(cy + y * h)}`).join(' ');
};
// SVG has no gradient that goes around, so it is cut into thin slices.
function wheel(cx, cy, r, colors, slices = 72) {
  const at = (i) => { const a = (i / slices) * 2 * Math.PI; return `${n(cx + r * Math.sin(a))},${n(cy - r * Math.cos(a))}`; };
  return Array.from({ length: slices }, (_, i) => {
    const place = ((i + 0.5) / slices) * (colors.length - 1), from = Math.floor(place);
    // each slice reaches under the next one, so no seam shows
    return tag('polygon', { points: `${n(cx)},${n(cy)} ${at(i)} ${at(i + 1.6)}`, fill: mix(colors[from + 1], place - from, colors[from]) });
  });
}
// The same card always gets the same stars.
function random(seed) {
  let state = 2166136261;
  for (const c of seed) state = Math.imul(state ^ c.codePointAt(0), 16777619);
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let x = Math.imul(state ^ (state >>> 15), state | 1);
    x ^= x + Math.imul(x ^ (x >>> 7), x | 61);
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  };
}

// ---- text ----

// Browsers find a font for emoji by themselves. For what doesn't, emoji are drawn and measured apart from the letters
// around them, in a font of their own.
const isEmoji = (sign) => /\p{Emoji_Presentation}|\p{Emoji}\ufe0f|\u20e3/u.test(sign);
function runs(text, emojiFont) {
  if (!emojiFont) return [{ text, emoji: false }];
  const all = [];
  for (const sign of graphemes(text)) {
    const emoji = isEmoji(sign), last = all.at(-1);
    if (last?.emoji === emoji) last.text += sign; else all.push({ text: sign, emoji });
  }
  // from right to left, as a browser orders them itself
  return /[\p{Script=Hebrew}\p{Script=Arabic}]/u.test(text) && !/[\p{Script=Latin}\p{Script=Cyrillic}]/u.test(text) ? all.reverse() : all;
}

// How wide a line of text is, with the font's letter spacing.
const ruler = (measure, emojiFont) => (text, font) => runs(text, emojiFont).reduce((sum, run) => sum + measure(run.text, { ...font, emoji: run.emoji }).width, 0) + (font.spacing ? font.spacing * graphemes(text).length : 0);

// The most of some letters that pass a test, found by halving, as measuring text takes a while.
function most(parts, passes) {
  let from = 0, to = parts.length;
  while (from < to) {
    const middle = Math.ceil((from + to) / 2);
    if (passes(parts.slice(0, middle).join(''))) from = middle; else to = middle - 1;
  }
  return from;
}

// Breaks text into lines no wider than `width`: between words, or inside one that doesn't fit a line by itself.
function wrap(text, width, font, widthOf) {
  const fits = (line) => widthOf(line.trimEnd(), font) <= width;
  const lines = [];
  let line = '';
  for (const word of text.trim().replace(/\s+/g, ' ').match(/[^ -]*-+(?=[^ -])|[^ ]+ ?/g) ?? []) {
    if (fits(line + word)) { line += word; continue; }
    if (line) lines.push(line.trimEnd());
    line = word;
    while (!fits(line)) {
      const parts = graphemes(line);
      if (parts.length === 1) break;
      const count = Math.max(1, most(parts, fits));
      lines.push(parts.slice(0, count).join(''));
      line = parts.slice(count).join('');
    }
  }
  if (line.trim()) lines.push(line.trimEnd());
  return lines;
}

// Cuts the end off a text to fit `width`, with an ellipsis for what's gone; `cut` puts one there even if it fits.
function shorten(text, width, font, widthOf, cut = false) {
  if (!cut && widthOf(text, font) <= width) return text;
  const parts = graphemes(text), end = (start) => `${start.trimEnd()}…`;
  return end(parts.slice(0, most(parts, (start) => widthOf(end(start), font) <= width)).join(''));
}

// ---- the card ----

/**
 * Lays the card out and draws it.
 *   badge      a validated badge; `label` and `date` are its rarity and date in the reader's language
 *   width      in pixels; the height follows from the text, but is at least `minHeight`
 *   scale      makes everything on the card larger or smaller
 *   lang       the language of `label`
 *   lines      how many lines of the description to show, all of them by default
 *   tips       { to, by }: what pointing at the two names says
 *   edit       leaves out what the editor has fields for; { t, d } are heights those fields need at least, and `air` is
 *              what a field's outline takes beyond its text
 *   id         tells this card's gradients from those of others in the same page
 *   emojiFont  the font for emoji, where the usual one wouldn't find them
 * Returns { svg, height, natural, boxes }: `natural` is the height without `minHeight`, in whole pixels, and boxes says where
 * each part is, as { x, y, w, h }, with the `fill` and the font of its text: { size, weight, italic, line, spacing }.
 */
export function cardSvg(badge, { label, date = '', width: fullWidth, minHeight = 0, scale = 1, lang, size = 'medium', lines = Infinity, dark = false, signed = false, tips = {}, edit, font = FONT, emojiFont, id = 'kudos', measure }) {
  const width = fullWidth / scale; // everything below is in the card's own units
  const s = SIZES[size], [tier, tier2] = TIERS[badge.r], night = SKIES[badge.r];
  const { surface, text, muted } = night ? NIGHT : dark ? DARK : LIGHT;
  const left = SIDE + s.padX, right = width - BORDER - s.padX, inner = right - left;
  const widthOf = ruler(measure, emojiFont);
  const boxes = {};

  // Where the letters stand in a line of their font.
  const baseline = (f) => { const { ascent, descent } = measure('x', f); return (f.line - ascent - descent) / 2 + ascent; };
  const write = (content, x, y, f, fill, more = {}) => {
    let at = x;
    return runs(content, emojiFont).map((run) => {
      // a space that starts a text isn't drawn, so the rest begins after it
      const words = run.text.trimStart(), here = at + widthOf(run.text, f) - widthOf(words, f);
      at += widthOf(run.text, f);
      return words && tag('text', { x: here, y, 'font-family': run.emoji ? emojiFont : undefined, 'font-size': f.size, 'font-weight': f.weight, 'font-style': f.italic ? 'italic' : undefined, 'letter-spacing': f.spacing, fill, ...more }, esc(words));
    });
  };
  const part = (name, content, tip) => tag('g', { class: `card-${name}` }, tip && tag('title', {}, esc(tip)), content);
  const texts = [];

  // the band: the rarity, and who earned it
  const labelFont = { size: s.label, weight: 600, spacing: s.label * 0.08, line: s.label * LINE }, toFont = { size: s.to, weight: 600, spacing: s.to * 0.02, line: s.to * LINE };
  const caps = label.toLocaleUpperCase(lang), bandInk = badge.r === 'legendary' ? '#2a1606' : '#ffffff';
  const bandFonts = badge.to || edit ? [labelFont, toFont] : [labelFont];
  const bandBase = Math.max(...bandFonts.map((f) => baseline(f)));
  const bandH = s.bandPad * 2 + bandBase + Math.max(...bandFonts.map((f) => f.line - baseline(f)));
  const bandY = BORDER + s.bandPad, bandRight = signed ? width - BORDER - 38.4 : right, labelW = widthOf(caps, labelFont);
  boxes.r = { x: left, y: bandY, w: labelW, h: bandH - 2 * s.bandPad, fill: bandInk, ...labelFont };
  boxes.to = { x: left + labelW + 8, y: bandY, w: Math.max(0, bandRight - left - labelW - 8), h: bandH - 2 * s.bandPad, fill: bandInk, ...toFont };
  if (!edit) {
    texts.push(part('label', write(caps, left, bandY + bandBase, labelFont, bandInk)));
    if (badge.to) {
      const to = shorten(badge.to, boxes.to.w, toFont, widthOf);
      texts.push(part('to', write(to, bandRight - widthOf(to, toFont), bandY + bandBase, toFont, bandInk), tips.to));
    }
  }

  // the emblem, with the title beside it
  const headY = BORDER + bandH + s.bandGap, hexH = s.hex * 1.1547;
  const titleFont = { size: s.title, weight: 700, line: s.title * TITLE_LINE };
  const titleX = left + s.hex + s.gap, titles = wrap(badge.t, right - titleX, titleFont, widthOf);
  const titleH = Math.max(titles.length * titleFont.line, (edit?.t ?? 0) / scale), headH = Math.max(hexH, titleH + 4);
  const titleY = headY + (headH - titleH - 4) / 2 + 1.6;
  if (!edit) texts.push(part('title', titles.map((line, i) => write(line, titleX, titleY + i * titleFont.line + baseline(titleFont), titleFont, text))));
  boxes.t = { x: titleX, y: titleY, w: right - titleX, h: titleH, fill: text, ...titleFont };
  boxes.i = { x: left, y: headY, w: s.hex, h: hexH, fill: text, ...titleFont };

  // the description
  let y = headY + headH;
  if (badge.d || edit) {
    const descFont = { size: s.desc, weight: 400, line: s.desc * LINE };
    let told = wrap(badge.d ?? '', inner, descFont, widthOf);
    if (told.length > lines) told = [...told.slice(0, lines - 1), shorten(told[lines - 1], inner, descFont, widthOf, true)];
    y += s.descGap;
    if (!edit) texts.push(part('desc', told.map((line, i) => write(line, left, y + i * descFont.line + baseline(descFont), descFont, muted))));
    boxes.d = { x: left, y, w: inner, h: Math.max(told.length * descFont.line, (edit?.d ?? 0) / scale), fill: muted, ...descFont };
    y += boxes.d.h;
  }

  // the giver and the date sign it off at the bottom, the date on a line of its own when it doesn't fit
  const footFont = { size: s.foot, weight: 400, line: s.foot * LINE }, byFont = { ...footFont, italic: true };
  const DASH = '— ', after = date && `, ${date}`;
  const sign = []; // [giver, the rest] of each line
  if (edit) sign.push(['', after]);
  else {
    if (badge.by) sign.push(...wrap(DASH + badge.by, inner, byFont, widthOf).map((line) => [line, '']));
    if (sign.length && widthOf(sign.at(-1)[0], byFont) + widthOf(after, footFont) <= inner) sign.at(-1)[1] = after;
    else if (date) sign.push(['', date]);
  }
  const footH = sign.length && s.footGap + 1 + FOOT_PAD + sign.length * footFont.line;
  const natural = Math.ceil((y + footH + s.padY + BORDER) * scale), fullHeight = Math.max(minHeight, natural), height = fullHeight / scale;
  const ruleY = height - BORDER - s.padY - footH + s.footGap;
  const footText = sign.map(([giver, rest], i) => {
    const base = ruleY + 1 + FOOT_PAD + i * footFont.line + baseline(footFont), restX = right - widthOf(rest, footFont);
    return [part('by', write(giver, restX - widthOf(giver, byFont), base, byFont, text), tips.by), part('when', write(rest, restX, base, footFont, muted))];
  });
  if (edit) {
    const air = edit.air / scale, end = right - widthOf(after, footFont) - air, dash = widthOf(DASH, byFont) + air;
    const w = Math.min(widthOf(badge.by ?? '', byFont) + 2, end - left - dash);
    boxes.by = { x: end - w, y: ruleY + 1 + FOOT_PAD, w, h: footFont.line, fill: text, ...byFont };
    footText.push(write(DASH, end - w - dash, boxes.by.y + baseline(footFont), byFont, text));
  }
  texts.push(tag('g', { class: 'card-foot' }, footText.flat(2)));

  // ---- drawing ----

  const inside = { x: SIDE, y: BORDER, w: width - SIDE - BORDER, h: height - 2 * BORDER };
  const whole = { x: 0, y: 0, w: width, h: height };
  const ref = (name) => `url(#${id}-${name})`;
  const defs = [], back = [];
  const fillBody = (fill) => back.push(tag('path', { d: bodyPath, fill }));
  // the corners inside a border that is thicker on the left; the body is what's below the band
  const rx = RADIUS - SIDE, r = RADIUS - BORDER, x2 = width - BORDER, y2 = height - BORDER;
  const bandEnd = n(BORDER + bandH), corners = `V${n(y2 - r)}A${r} ${r} 0 0 1 ${n(x2 - r)} ${n(y2)}H${n(SIDE + rx)}A${rx} ${r} 0 0 1 ${SIDE} ${n(y2 - r)}`;
  const bodyPath = `M${SIDE} ${bandEnd}H${n(x2)}${corners}Z`;
  const insidePath = `M${n(SIDE + rx)} ${BORDER}H${n(x2 - r)}A${r} ${r} 0 0 1 ${n(x2)} ${BORDER + r}${corners}V${BORDER + r}A${rx} ${r} 0 0 1 ${n(SIDE + rx)} ${BORDER}Z`;
  defs.push(tag('clipPath', { id: `${id}-body` }, tag('path', { d: bodyPath })));

  if (badge.r === 'unique') defs.push(linear(`${id}-edge`, 90, whole, EDGE));
  back.push(tag('rect', { width, height, rx: RADIUS, fill: badge.r === 'unique' ? ref('edge') : tier }));
  if (night) {
    const sky = nightSky(id, night, inside, [0.5, 1.4, 0.65], [0.9, -0.3, 0.6]);
    defs.push(...sky.defs);
    sky.fills.forEach(fillBody);
    night.stars.forEach((color, i) => defs.push(tag('radialGradient', { id: `${id}-star${i}` }, [[0, color, 0.3], [1, color, 0]].map(stop))));
    const next = random(badge.t);
    const stars = Array.from({ length: s.stars }, (_, i) => {
      const at = { cx: SIDE + next() * inside.w, cy: BORDER + next() * inside.h }, kind = i % night.stars.length;
      const r = (next() < 0.85 ? 1 + next() * 1.5 : 2.5 + next() * 1.5) / 2;
      return tag('g', { class: 'card-star' }, tag('circle', { ...at, r: r + 3, fill: ref(`star${kind}`) }), tag('circle', { ...at, r, fill: night.stars[kind] }));
    });
    // a shooting star, which only shows while it flies
    const meteor = { x: SIDE + inside.w * 0.95, y: BORDER + inside.h * 0.12, w: 140, h: 2 };
    defs.push(linear(`${id}-tail`, 90, meteor, [[0, night.meteor, 0], [1, night.meteor]]));
    back.push(tag('g', { 'clip-path': ref('body') }, stars, tag('rect', { class: 'card-meteor', x: meteor.x, y: meteor.y, width: meteor.w, height: meteor.h, rx: 1, fill: ref('tail'), opacity: 0 })));
  } else if (badge.r === 'rare' || badge.r === 'epic') {
    defs.push(linear(`${id}-wash`, 135, inside, [[0, mix(tier2, 0.22, surface)], [0.55, mix(tier, 0.08, surface)], [1, mix(tier2, 0.18, surface)]]));
    fillBody(ref('wash'));
  } else fillBody(surface);

  // the band is as wide as the inside, and has the colour of the border already unless it is a gradient
  if (night) {
    const band = { x: SIDE, y: BORDER, w: inside.w, h: bandH };
    defs.push(linear(`${id}-band`, 90, band, badge.r === 'unique' ? EDGE : [[0, tier], [1, tier2]]),
      tag('clipPath', { id: `${id}-inside` }, tag('path', { d: insidePath })));
    back.push(tag('rect', { x: band.x, y: band.y, width: band.w, height: band.h, fill: ref('band'), 'clip-path': ref('inside') }));
  }
  if (signed) {
    boxes.mark = { x: width - BORDER - MARK_RIGHT - s.mark, y: BORDER + s.markTop, w: s.mark, h: s.mark };
    back.push(tag('g', { transform: `translate(${n(boxes.mark.x)} ${n(boxes.mark.y)}) scale(${(s.mark / 48).toFixed(4)})`, fill: bandInk, 'fill-rule': 'evenodd', opacity: 0.9 }, LOGO_PATHS.map((d) => tag('path', { d }))));
  }

  // the emblem: a rim, a dark core and the icon
  const cx = left + s.hex / 2, cy = headY + hexH / 2, coreW = s.hex * 0.84, coreH = hexH * 0.84;
  const hexPoints = hexagon(cx, cy, s.hex), emblem = [];
  defs.push(tag('radialGradient', { id: `${id}-core`, gradientUnits: 'userSpaceOnUse', cx, cy: cy - coreH * 0.15, r: Math.hypot(coreW / 2, coreH * 0.65) }, [[0, mix(tier, 0.35, '#2a2438')], [0.8, '#15121d']].map(stop)),
    tag('clipPath', { id: `${id}-hex` }, tag('polygon', { points: hexPoints })),
    tag('filter', { id: `${id}-shade`, x: -0.5, y: -0.5, width: 2, height: 2 }, tag('feDropShadow', { dx: 0, dy: 2, stdDeviation: 3, 'flood-opacity': 0.35 })));
  if (badge.r === 'unique') emblem.push(tag('g', { class: 'card-wheel' }, wheel(cx, cy, hexH, ['#d6283b', '#ffd75e', '#ff6b9a', '#8a5cff', '#d6283b'])));
  else {
    defs.push(linear(`${id}-rim`, 150, boxes.i, [[0, tier2], [0.6, tier]]));
    emblem.push(tag('polygon', { points: hexPoints, fill: ref('rim') }));
  }
  emblem.push(tag('polygon', { points: hexagon(cx, cy, coreW), fill: ref('core') }));
  // letters are drawn larger than two emoji, and one emoji larger still
  const icon = badge.i || DEFAULT_ICON, [share, spacing] = isLetters(icon) ? [0.34, 0.02] : graphemes(icon).length > 1 ? [0.3, -0.04] : [0.42, 0];
  const iconFont = { size: s.hex * share, weight: 700, spacing: s.hex * share * spacing || undefined, line: s.hex * share };
  emblem.push(part('icon', write(icon, cx - widthOf(icon, iconFont) / 2, cy - iconFont.size / 2 + baseline(iconFont), iconFont, '#ffffff', { filter: ref('shade') })));
  // epic and up: a shine that passes over it, which only shows while it moves
  if (night || badge.r === 'epic') {
    const shine = { x: cx - s.hex, y: cy - hexH, w: s.hex * 2, h: hexH * 2 };
    defs.push(linear(`${id}-shine`, 115, shine, [[0.4, '#ffffff', 0], [0.5, '#ffffff', 0.55], [0.6, '#ffffff', 0]]));
    emblem.push(tag('rect', { class: 'card-shine', x: shine.x, y: shine.y, width: shine.w, height: shine.h, fill: ref('shine'), opacity: 0 }));
  }
  back.push(tag('g', { class: 'card-emblem', 'clip-path': ref('hex') }, emblem));

  if (footH) back.push(tag('rect', { x: left, y: ruleY, width: inner, height: 1, fill: tier, opacity: 0.22 }));

  const svg = tag('svg', { xmlns: 'http://www.w3.org/2000/svg', width: fullWidth, height: fullHeight, viewBox: `0 0 ${n(width)} ${n(height)}`, 'font-family': font, ...PLAIN }, tag('defs', {}, defs), back, texts);
  for (const box of Object.values(boxes)) for (const key of ['x', 'y', 'w', 'h', 'size', 'line', 'spacing']) if (box[key]) box[key] *= scale;
  return { svg, height: fullHeight, natural, boxes };
}

/**
 * The share image, 1200×630: the big card in the dark on a page of its own, under `kicker` and with the site's `host` in
 * the corner. The other options are cardSvg()'s.
 */
export function shareSvg(badge, { kicker, host = '', lang, font = FONT, emojiFont, id = 'kudos', measure, ...options }) {
  const w = 1200, h = 630, scale = 1.625, page = { x: 0, y: 0, w, h };
  const widthOf = ruler(measure, emojiFont), [tier] = TIERS[badge.r], night = SKIES[badge.r], defs = [], back = [];
  const card = cardSvg(badge, { lines: 3, ...options, width: 1000, scale, size: 'big', dark: true, lang, font, emojiFont, id: `${id}-card`, measure });
  const ref = (name) => `url(#${id}-${name})`;
  const fill = (paint, more = {}) => back.push(tag('rect', { width: w, height: h, fill: paint, ...more }));
  if (night) {
    const sky = nightSky(id, night, page, [0.5, 1.15, 0.6], [0.85, -0.1, 0.55]);
    defs.push(...sky.defs);
    sky.fills.forEach((paint) => fill(paint));
    fill('#000000', { opacity: 0.5 });
    const next = random(`${badge.t} sky`);
    for (let i = 0; i < 160; i += 1) back.push(tag('circle', { cx: next() * w, cy: next() * h, r: 0.8 + next(), fill: night.stars[i % night.stars.length], opacity: 0.25 }));
  } else fill('#16141f');
  const kickFont = { size: 22.1, weight: 700, spacing: 22.1 * 0.16 }, hostFont = { size: 18, weight: 600 };
  const caps = kicker.toLocaleUpperCase(lang), cardH = card.height, gap = 26;
  const top = (h - cardH - gap - 33) / 2, cardY = top + 33 + gap;
  const line = (text, x, y, f, color) => tag('text', { x, y, 'font-size': f.size, 'font-weight': f.weight, 'letter-spacing': f.spacing, fill: color }, esc(text));
  if (night || badge.r === 'epic') {
    defs.push(tag('filter', { id: `${id}-glow`, x: -0.1, y: -0.3, width: 1.2, height: 1.6 }, tag('feGaussianBlur', { stdDeviation: 14 })));
    back.push(tag('rect', { x: 100, y: cardY, width: 1000, height: cardH, rx: RADIUS * scale, fill: night?.glow ?? tier, opacity: 0.55, filter: ref('glow') }));
  }
  return tag('svg', { xmlns: 'http://www.w3.org/2000/svg', width: w, height: h, viewBox: `0 0 ${w} ${h}`, 'font-family': font, ...PLAIN },
    tag('defs', {}, defs), back,
    line(caps, (w - widthOf(caps, kickFont)) / 2, top + 24, kickFont, night?.kicker ?? DARK.muted),
    tag('g', { transform: `translate(100 ${n(cardY)})` }, card.svg),
    host && line(host, w - 32 - widthOf(host, hostFont), h - 24, hostFont, night ? NIGHT.muted : DARK.muted));
}

/** Text widths as this browser draws them. */
export function canvasMeasure() {
  const context = document.createElement('canvas').getContext('2d');
  return (text, { size, weight, italic }) => {
    context.font = `${italic ? 'italic ' : ''}${weight} ${size}px ${FONT}`;
    const m = context.measureText(text);
    return { width: m.width, ascent: m.fontBoundingBoxAscent, descent: m.fontBoundingBoxDescent };
  };
}
