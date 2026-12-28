//! Kudos badge links (https://kudos.diraven.com): a badge travels in the URL
//! fragment as `<version>.<data>[.<signature>]`, where data is the badge JSON,
//! deflated and base64url-encoded, and the signature is Ed25519 over
//! `<version>.<data>`. This follows the site's own codec, so links made here
//! open there and links from there open here.

use std::io::Write;
use std::sync::LazyLock;

use base64::Engine;
use base64::alphabet::URL_SAFE;
use base64::engine::general_purpose::{GeneralPurpose, NO_PAD, URL_SAFE_NO_PAD};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use flate2::write::DeflateEncoder;
use flate2::{Compression, Decompress, FlushDecompress, Status};
use regex_lite::Regex;
use serde::Serialize;
use serde_json::Value;
use unicode_segmentation::UnicodeSegmentation;

pub const KUDOS_URL: &str = "https://kudos.diraven.com/";

const VERSION: &str = "1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    #[default]
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
    /// Only exists signed; anyone can make the rest.
    Unique,
}

impl Tier {
    pub const ALL: [Self; 6] = [
        Self::Common,
        Self::Uncommon,
        Self::Rare,
        Self::Epic,
        Self::Legendary,
        Self::Unique,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Uncommon => "uncommon",
            Self::Rare => "rare",
            Self::Epic => "epic",
            Self::Legendary => "legendary",
            Self::Unique => "unique",
        }
    }

    // Serde decides with a reference.
    #[allow(clippy::trivially_copy_pass_by_ref)]
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// A public key allowed to sign badges.
pub struct Key {
    pub id: String,
    pub owner: String,
    pub public_key: String,
}

/// The keys in the site's config.
pub static KEYS: LazyLock<Vec<Key>> = LazyLock::new(|| {
    vec![Key {
        id: "diraven-1".to_owned(),
        owner: "DiRaven".to_owned(),
        public_key: "HR5-jbiztVmOY2_0N7XbQha2Ffk_ikEPd6J-ZAFwwDs".to_owned(),
    }]
});

const MAX_LINK: usize = 8000;
const MAX_JSON: usize = 4096;
pub const MAX_TITLE: usize = 60;
pub const MAX_DESCRIPTION: usize = 200;
const MAX_NAME: usize = 40;

static DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]{4}(-(0[1-9]|1[0-2])(-(0[1-9]|[12][0-9]|3[01]))?)?$").expect("valid pattern")
});
static KEY_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^[a-z0-9-]{1,16}$").expect("valid pattern"));

/// A badge, its fields in the order the site's codec writes them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Badge {
    #[serde(rename = "t")]
    pub title: String,
    #[serde(rename = "d", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// One emoji or up to two letters.
    #[serde(rename = "i", skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Left out of a link when it is the default, which keeps links short.
    #[serde(rename = "r", skip_serializing_if = "Tier::is_default")]
    pub tier: Tier,
    /// Who unlocked it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Who gave it; signed badges come from their signer instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// YYYY, YYYY-MM or YYYY-MM-DD.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// The signing key's id.
    #[serde(rename = "k", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BadgeError {
    #[error("Broken link.")]
    BrokenLink,
    #[error("This badge is too big.")]
    TooBig,
    #[error("The badge needs a title.")]
    NoTitle,
    #[error("A field is too long.")]
    TooLong,
    #[error("The icon is one emoji or two letters.")]
    BadIcon,
    #[error("Unknown tier.")]
    BadTier,
    #[error("Broken date.")]
    BadDate,
    #[error("Made by a newer kudos.")]
    NewerVersion,
    #[error("This tier only exists signed.")]
    Unsigned,
    #[error("Signed with an unknown key.")]
    UnknownKey,
    #[error("The signature doesn't match.")]
    BadSignature,
}

fn graphemes(text: &str) -> usize {
    text.graphemes(true).count()
}

/// Lengths are the site's, which counts UTF-16 units.
fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// A clean badge with only known fields, or an error.
pub fn validate(input: &Value) -> Result<Badge, BadgeError> {
    let raw = input.as_object().ok_or(BadgeError::BrokenLink)?;
    let field = |key: &str| match raw.get(key) {
        None => Ok(None),
        Some(Value::String(text)) => {
            let text = text.trim();
            Ok((!text.is_empty()).then(|| text.to_owned()))
        }
        Some(_) => Err(BadgeError::BrokenLink),
    };
    let title = field("t")?;
    let description = field("d")?;
    let icon = field("i")?;
    let tier = field("r")?;
    let to = field("to")?;
    let by = field("by")?;
    let on = field("on")?;
    let key = field("k")?;

    let title = title.ok_or(BadgeError::NoTitle)?;
    let over = |text: &Option<String>, max| text.as_ref().is_some_and(|t| graphemes(t) > max);
    if graphemes(&title) > MAX_TITLE
        || over(&description, MAX_DESCRIPTION)
        || over(&to, MAX_NAME)
        || over(&by, MAX_NAME)
    {
        return Err(BadgeError::TooLong);
    }
    if icon
        .as_ref()
        .is_some_and(|icon| graphemes(icon) > 2 || utf16_len(icon) > 24)
    {
        return Err(BadgeError::BadIcon);
    }
    let tier = match tier {
        None => Tier::default(),
        Some(id) => Tier::ALL
            .into_iter()
            .find(|tier| tier.id() == id)
            .ok_or(BadgeError::BadTier)?,
    };
    if on.as_ref().is_some_and(|on| !DATE.is_match(on)) {
        return Err(BadgeError::BadDate);
    }
    if key.as_ref().is_some_and(|key| !KEY_ID.is_match(key)) {
        return Err(BadgeError::BrokenLink);
    }
    Ok(Badge {
        title,
        description,
        icon,
        tier,
        to,
        by,
        on,
        key,
    })
}

/// The site decodes leniently: leftover bits and a stray last character are
/// ignored.
fn from_base64url(text: &str) -> Result<Vec<u8>, BadgeError> {
    const LENIENT: GeneralPurpose =
        GeneralPurpose::new(&URL_SAFE, NO_PAD.with_decode_allow_trailing_bits(true));
    let bytes = text.as_bytes();
    let whole = if bytes.len() % 4 == 1 {
        &bytes[..bytes.len() - 1]
    } else {
        bytes
    };
    LENIENT.decode(whole).map_err(|_| BadgeError::BrokenLink)
}

fn inflate(data: &[u8]) -> Result<Vec<u8>, BadgeError> {
    // One byte over the limit is enough to tell that a badge is too big.
    let mut json = Vec::with_capacity(MAX_JSON + 1);
    let status = Decompress::new(false)
        .decompress_vec(data, &mut json, FlushDecompress::Finish)
        .map_err(|_| BadgeError::BrokenLink)?;
    if json.len() > MAX_JSON {
        return Err(BadgeError::TooBig);
    }
    if status != Status::StreamEnd {
        return Err(BadgeError::BrokenLink);
    }
    Ok(json)
}

/// An unsigned link for a badge.
pub fn encode(input: &Value) -> Result<String, BadgeError> {
    let badge = validate(input)?;
    let json = serde_json::to_vec(&badge).expect("a badge is plain text");
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&json).expect("writing to memory");
    let data = encoder.finish().expect("writing to memory");
    Ok(format!(
        "{KUDOS_URL}#{VERSION}.{}",
        URL_SAFE_NO_PAD.encode(data)
    ))
}

/// The fragment of a badge link, or the text itself if it has no "#".
pub fn fragment_of(link: &str) -> Result<&str, BadgeError> {
    let text = link.trim();
    match text.split_once('#') {
        Some((_, fragment)) => Ok(fragment),
        // A bare fragment has no slashes; an address without one carries no badge.
        None if text.contains('/') => Err(BadgeError::BrokenLink),
        None => Ok(text),
    }
}

#[derive(Debug)]
pub struct Opened {
    pub badge: Badge,
    /// The signer's name, or None for an unsigned badge.
    pub issuer: Option<String>,
    pub fragment: String,
}

/// Opens a badge link, checking its signature.
pub fn open(link: &str, keys: &[Key]) -> Result<Opened, BadgeError> {
    let fragment = fragment_of(link)?;
    if utf16_len(fragment) > MAX_LINK {
        return Err(BadgeError::TooBig);
    }
    let parts: Vec<&str> = fragment.split('.').collect();
    let (version, data, signature) = match parts[..] {
        [version, data] => (version, data, ""),
        [version, data, signature] => (version, data, signature),
        _ => return Err(BadgeError::BrokenLink),
    };
    if version != VERSION {
        return Err(BadgeError::NewerVersion);
    }
    let json = inflate(&from_base64url(data)?)?;
    let parsed: Value = serde_json::from_slice(&json).map_err(|_| BadgeError::BrokenLink)?;
    let badge = validate(&parsed)?;

    let issuer = if signature.is_empty() {
        if badge.tier == Tier::Unique {
            return Err(BadgeError::Unsigned);
        }
        None
    } else {
        let key = keys
            .iter()
            .find(|key| Some(&key.id) == badge.key.as_ref())
            .ok_or(BadgeError::UnknownKey)?;
        let signed = format!("{version}.{data}");
        if !signature_matches(key, &signed, &from_base64url(signature)?) {
            return Err(BadgeError::BadSignature);
        }
        Some(key.owner.clone())
    };
    Ok(Opened {
        badge,
        issuer,
        fragment: fragment.to_owned(),
    })
}

fn signature_matches(key: &Key, signed: &str, signature: &[u8]) -> bool {
    let public_key = from_base64url(&key.public_key)
        .ok()
        .and_then(|bytes| VerifyingKey::try_from(bytes.as_slice()).ok());
    let signature = Signature::from_slice(signature).ok();
    match (public_key, signature) {
        (Some(public_key), Some(signature)) => {
            public_key.verify(signed.as_bytes(), &signature).is_ok()
        }
        _ => false,
    }
}
