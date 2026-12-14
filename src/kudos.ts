/**
 * Kudos badge links (https://kudos.diraven.com): a badge travels in the URL
 * fragment as "<version>.<data>[.<signature>]", where data is the badge JSON,
 * deflated and base64url-encoded, and the signature is Ed25519 over
 * "<version>.<data>". This follows the site's own codec, so links made here
 * open there and links from there open here.
 */
import { webcrypto } from "node:crypto";
import { deflateRawSync, inflateRawSync } from "node:zlib";

export const KUDOS_URL = "https://kudos.diraven.com/";

const VERSION = "1";
export const TIERS = [
	"common",
	"uncommon",
	"rare",
	"epic",
	"legendary",
	"unique",
] as const;
export type Tier = (typeof TIERS)[number];
/** Tiers that only exist signed; anyone can make the rest. */
const SIGNED_ONLY = new Set<Tier>(["unique"]);

/** Public keys allowed to sign badges, as in the site's config. */
export const KEYS: { id: string; owner: string; publicKey: string }[] = [
	{
		id: "diraven-1",
		owner: "DiRaven",
		publicKey: "HR5-jbiztVmOY2_0N7XbQha2Ffk_ikEPd6J-ZAFwwDs",
	},
];

const MAX_LINK = 8000;
const MAX_JSON = 4096;
export const LIMITS = { t: 60, d: 200, to: 40, by: 40 } as const;
const DATE = /^\d{4}(-(0[1-9]|1[0-2])(-(0[1-9]|[12]\d|3[01]))?)?$/;
const KEY_ID = /^[a-z0-9-]{1,16}$/;
const FIELDS = ["t", "d", "i", "r", "to", "by", "on", "k"] as const;

export interface Badge {
	/** Title. */
	t: string;
	/** Description. */
	d?: string;
	/** One emoji or up to two letters. */
	i?: string;
	r: Tier;
	/** Who unlocked it. */
	to?: string;
	/** Who gave it; signed badges come from their signer instead. */
	by?: string;
	/** YYYY, YYYY-MM or YYYY-MM-DD. */
	on?: string;
	/** The signing key's id. */
	k?: string;
}

export type BadgeErrorCode =
	| "broken_link"
	| "too_big"
	| "no_title"
	| "too_long"
	| "bad_icon"
	| "bad_tier"
	| "bad_date"
	| "newer_version"
	| "unsigned"
	| "unknown_key"
	| "bad_signature";

export class BadgeError extends Error {
	readonly code: BadgeErrorCode;
	constructor(code: BadgeErrorCode, message: string) {
		super(message);
		this.code = code;
	}
}

const segmenter = new Intl.Segmenter(undefined, { granularity: "grapheme" });
export const graphemes = (text: string) => [...segmenter.segment(text)].length;

/** A clean badge with only known fields, or a BadgeError. */
export function validate(input: unknown): Badge {
	if (!input || typeof input !== "object" || Array.isArray(input)) {
		throw new BadgeError("broken_link", "Broken badge.");
	}
	const raw = input as Record<string, unknown>;
	const badge: Record<string, string> = {};
	for (const key of FIELDS) {
		const value = raw[key];
		if (value === undefined || value === "") {
			continue;
		}
		if (typeof value !== "string") {
			throw new BadgeError("broken_link", `Field "${key}" must be text.`);
		}
		if (value.trim()) {
			badge[key] = value.trim();
		}
	}
	if (!badge.t) {
		throw new BadgeError("no_title", "The badge needs a title.");
	}
	for (const [key, max] of Object.entries(LIMITS)) {
		const value = badge[key];
		if (value && graphemes(value) > max) {
			throw new BadgeError("too_long", `Field "${key}" is over ${max}.`);
		}
	}
	if (badge.i && (graphemes(badge.i) > 2 || badge.i.length > 24)) {
		throw new BadgeError("bad_icon", "The icon is one emoji or two letters.");
	}
	badge.r ??= "common";
	if (!(TIERS as readonly string[]).includes(badge.r)) {
		throw new BadgeError("bad_tier", `Unknown tier "${badge.r}".`);
	}
	if (badge.on && !DATE.test(badge.on)) {
		throw new BadgeError("bad_date", "Broken date.");
	}
	if (badge.k && !KEY_ID.test(badge.k)) {
		throw new BadgeError("broken_link", "Broken key id.");
	}
	return badge as unknown as Badge;
}

const toB64url = (bytes: Uint8Array) =>
	Buffer.from(bytes).toString("base64url");

function fromB64url(text: string): Buffer {
	if (!/^[A-Za-z0-9_-]*$/.test(text)) {
		throw new BadgeError("broken_link", "Broken link.");
	}
	return Buffer.from(text, "base64url");
}

/** An unsigned link for a badge. */
export function encode(input: Record<string, string | undefined>): string {
	const badge: Partial<Badge> = validate(input);
	if (badge.r === "common") {
		delete badge.r; // the default; keeps links short
	}
	const data = deflateRawSync(Buffer.from(JSON.stringify(badge)));
	return `${KUDOS_URL}#${VERSION}.${toB64url(data)}`;
}

/** The fragment of a badge link, or the text itself if it has no "#". */
export function fragmentOf(link: string): string {
	const text = link.trim();
	const hash = text.indexOf("#");
	if (hash >= 0) {
		return text.slice(hash + 1);
	}
	// A bare fragment has no slashes; an address without one carries no badge.
	if (text.includes("/")) {
		throw new BadgeError("broken_link", "No badge in this link.");
	}
	return text;
}

/**
 * Opens a badge link, checking its signature. `issuer` is the signer's name,
 * or null for an unsigned badge.
 */
export async function open(
	link: string,
	keys = KEYS,
): Promise<{ badge: Badge; issuer: string | null; fragment: string }> {
	const fragment = fragmentOf(link);
	if (fragment.length > MAX_LINK) {
		throw new BadgeError("too_big", "This link is too long.");
	}
	const parts = fragment.split(".");
	if (parts.length < 2 || parts.length > 3) {
		throw new BadgeError("broken_link", "Broken link.");
	}
	const [version, data = "", sig] = parts;
	if (version !== VERSION) {
		throw new BadgeError("newer_version", "Made by a newer kudos.");
	}
	let parsed: unknown;
	try {
		const json = inflateRawSync(fromB64url(data), {
			maxOutputLength: MAX_JSON,
		});
		parsed = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(json));
	} catch (error) {
		if (error instanceof RangeError) {
			throw new BadgeError("too_big", "This badge is too big.");
		}
		if (error instanceof BadgeError) {
			throw error;
		}
		throw new BadgeError("broken_link", "Broken link.");
	}
	const badge = validate(parsed);
	if (!sig) {
		if (SIGNED_ONLY.has(badge.r)) {
			throw new BadgeError("unsigned", `An unsigned ${badge.r} badge.`);
		}
		return { badge, issuer: null, fragment };
	}
	const key = keys.find((candidate) => candidate.id === badge.k);
	if (!key) {
		throw new BadgeError("unknown_key", "Signed with an unknown key.");
	}
	const publicKey = await webcrypto.subtle.importKey(
		"raw",
		new Uint8Array(Buffer.from(key.publicKey, "base64url")),
		{ name: "Ed25519" },
		false,
		["verify"],
	);
	const ok = await webcrypto.subtle.verify(
		{ name: "Ed25519" },
		publicKey,
		new Uint8Array(fromB64url(sig)),
		new TextEncoder().encode(`${version}.${data}`),
	);
	if (!ok) {
		throw new BadgeError("bad_signature", "The signature doesn't match.");
	}
	return { badge, issuer: key.owner, fragment };
}
