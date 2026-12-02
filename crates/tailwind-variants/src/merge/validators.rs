//! Predicates usable in custom Tailwind class groups.
use regex_lite::Regex;
use std::sync::LazyLock;

macro_rules! pattern {
    ($name:ident, $pattern:literal) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).unwrap());
    };
}
pattern!(FRACTION, r"^[0-9]+(?:\.[0-9]+)?/[0-9]+(?:\.[0-9]+)?$");
pattern!(TSHIRT, r"^(?:[0-9]+(?:\.[0-9]+)?)?(?:xs|sm|md|lg|xl)$");
pattern!(
    LENGTH,
    r"[0-9]+(?:%|px|r?em|[sdl]?v(?:[hwib]|min|max)|pt|pc|in|cm|mm|cap|ch|ex|r?lh|cq(?:w|h|i|b|min|max))|\b(?:calc|min|max|clamp)\(.+\)|^0$"
);
pattern!(COLOR, r"^(?:rgba?|hsla?|hwb|(?:ok)?(?:lab|lch)|color-mix)\(.+\)$");
pattern!(
    SHADOW,
    r"^(?:inset_)?-?(?:(?:[0-9]+)?\.?(?:[0-9]+)[a-z]+|0)_-?(?:(?:[0-9]+)?\.?(?:[0-9]+)[a-z]+|0)"
);
pattern!(
    IMAGE,
    r"^(?:url|image|image-set|cross-fade|element|(?:repeating-)?(?:linear|radial|conic)-gradient)\(.+\)$"
);

pub fn any(_: &str) -> bool {
    true
}
fn numeric(s: &str) -> Option<f64> {
    if s.is_empty() {
        return None;
    }
    let s = s.trim();
    if s.is_empty() {
        return Some(0.0);
    }
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if s.get(..2).is_some_and(|head| head.eq_ignore_ascii_case(prefix)) {
            return u64::from_str_radix(&s[2..], radix).ok().map(|n| n as f64);
        }
    }
    if s.ends_with("inf") || s.to_ascii_lowercase().ends_with("infinity") && !s.ends_with("Infinity") {
        return None;
    }
    s.parse::<f64>().ok().filter(|n| !n.is_nan())
}
pub fn number(s: &str) -> bool {
    numeric(s).is_some()
}
pub fn integer(s: &str) -> bool {
    numeric(s).is_some_and(|n| n.fract() == 0.0)
}
pub fn fraction(s: &str) -> bool {
    FRACTION.is_match(s)
}
pub fn percent(s: &str) -> bool {
    s.strip_suffix('%').is_some_and(number)
}
pub fn tshirt_size(s: &str) -> bool {
    TSHIRT.is_match(s)
}
pub fn named_container_query(s: &str) -> bool {
    ["@container/", "@container-size/", "@container-normal/"]
        .iter()
        .any(|p| s.strip_prefix(p).is_some_and(|tail| !tail.is_empty()))
}

fn arbitrary(s: &str, delimiters: (char, char)) -> Option<(Option<&str>, &str)> {
    let inner = s.strip_prefix(delimiters.0)?.strip_suffix(delimiters.1)?;
    if inner.is_empty() {
        return None;
    }
    if let Some((label, value)) = inner.split_once(':')
        && !value.is_empty()
        && !label.is_empty()
        && !label.starts_with('-')
        && label
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
    {
        return Some((Some(label), value));
    }
    Some((None, inner))
}
pub fn arbitrary_value(s: &str) -> bool {
    arbitrary(s, ('[', ']')).is_some()
}
pub fn arbitrary_variable(s: &str) -> bool {
    arbitrary(s, ('(', ')')).is_some()
}
pub fn any_non_arbitrary(s: &str) -> bool {
    !arbitrary_value(s) && !arbitrary_variable(s)
}

macro_rules! arbitrary_test {
    ($name:ident, $bounds:expr, $labels:pat, $unlabeled:expr) => {
        pub fn $name(s: &str) -> bool {
            match arbitrary(s, $bounds) {
                Some((Some(label), _)) => matches!(label, $labels),
                Some((None, value)) => ($unlabeled)(value),
                None => false,
            }
        }
    };
}
fn never(_: &str) -> bool {
    false
}
arbitrary_test!(arbitrary_family_name, ('[', ']'), "family-name", |v| !number(v));
arbitrary_test!(arbitrary_weight, ('[', ']'), "number" | "weight", number);
arbitrary_test!(arbitrary_number, ('[', ']'), "number", number);
arbitrary_test!(arbitrary_length, ('[', ']'), "length", |v| LENGTH.is_match(v)
    && !COLOR.is_match(v));
arbitrary_test!(arbitrary_image, ('[', ']'), "image" | "url", |v| IMAGE.is_match(v));
arbitrary_test!(arbitrary_shadow, ('[', ']'), "shadow", |v| SHADOW.is_match(v));
arbitrary_test!(arbitrary_position, ('[', ']'), "position" | "percentage", never);
arbitrary_test!(arbitrary_size, ('[', ']'), "length" | "size" | "bg-size", never);
arbitrary_test!(arbitrary_variable_family_name, ('(', ')'), "family-name", never);
arbitrary_test!(arbitrary_variable_image, ('(', ')'), "image" | "url", never);
arbitrary_test!(arbitrary_variable_length, ('(', ')'), "length", never);
arbitrary_test!(
    arbitrary_variable_position,
    ('(', ')'),
    "position" | "percentage",
    never
);
arbitrary_test!(arbitrary_variable_shadow, ('(', ')'), "shadow", any);
arbitrary_test!(
    arbitrary_variable_size,
    ('(', ')'),
    "length" | "size" | "bg-size",
    never
);
arbitrary_test!(arbitrary_variable_weight, ('(', ')'), "weight" | "number", any);

pub(super) fn builtin(name: &str) -> fn(&str) -> bool {
    match name {
        "Any" => any,
        "AnyNonArbitrary" => any_non_arbitrary,
        "Number" => number,
        "Integer" => integer,
        "Fraction" => fraction,
        "Percent" => percent,
        "TshirtSize" => tshirt_size,
        "NamedContainerQuery" => named_container_query,
        "ArbitraryValue" => arbitrary_value,
        "ArbitraryVariable" => arbitrary_variable,
        "ArbitraryFamilyName" => arbitrary_family_name,
        "ArbitraryWeight" => arbitrary_weight,
        "ArbitraryNumber" => arbitrary_number,
        "ArbitraryLength" => arbitrary_length,
        "ArbitraryImage" => arbitrary_image,
        "ArbitraryShadow" => arbitrary_shadow,
        "ArbitraryPosition" => arbitrary_position,
        "ArbitrarySize" => arbitrary_size,
        "ArbitraryVariableFamilyName" => arbitrary_variable_family_name,
        "ArbitraryVariableImage" => arbitrary_variable_image,
        "ArbitraryVariableLength" => arbitrary_variable_length,
        "ArbitraryVariablePosition" => arbitrary_variable_position,
        "ArbitraryVariableShadow" => arbitrary_variable_shadow,
        "ArbitraryVariableSize" => arbitrary_variable_size,
        "ArbitraryVariableWeight" => arbitrary_variable_weight,
        _ => unreachable!("unknown validator in built-in table: {name}"),
    }
}
