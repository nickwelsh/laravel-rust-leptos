//! Configurable Tailwind v4 conflict resolution.
pub mod validators;

use indexmap::IndexMap;
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

/// A complete utility, a predicate on the suffix after a prefix, or a theme scale.
#[derive(Clone, Debug)]
pub enum Rule {
    Literal(String),
    Validator { prefix: String, test: fn(&str) -> bool },
    Theme { prefix: String, scale: String },
}
impl From<&str> for Rule {
    fn from(value: &str) -> Self {
        Self::Literal(value.into())
    }
}
impl Rule {
    pub fn validator(prefix: &str, test: fn(&str) -> bool) -> Self {
        Self::Validator {
            prefix: prefix.into(),
            test,
        }
    }
    pub fn from_theme(prefix: &str, scale: &str) -> Self {
        Self::Theme {
            prefix: prefix.into(),
            scale: scale.into(),
        }
    }
    fn decode(value: &str) -> Self {
        if let Some((prefix, name)) = value.split_once('?') {
            Self::validator(prefix, validators::builtin(name))
        } else if let Some((prefix, scale)) = value.split_once('$') {
            Self::from_theme(prefix, scale)
        } else {
            value.into()
        }
    }
}

/// Edit a fresh default config to extend or replace groups, scales, or conflicts.
#[derive(Clone, Debug)]
pub struct MergeConfig {
    pub prefix: String,
    pub cache_size: usize,
    pub theme: IndexMap<String, Vec<Rule>>,
    pub class_groups: IndexMap<String, Vec<Rule>>,
    pub conflicts: IndexMap<String, Vec<String>>,
    pub postfix_conflicts: IndexMap<String, Vec<String>>,
    pub postfix_lookup: Vec<String>,
    pub order_sensitive: Vec<String>,
}
impl MergeConfig {
    pub fn empty() -> Self {
        Self {
            prefix: String::new(),
            cache_size: 0,
            theme: Default::default(),
            class_groups: Default::default(),
            conflicts: Default::default(),
            postfix_conflicts: Default::default(),
            postfix_lookup: vec![],
            order_sensitive: vec![],
        }
    }
}
impl Default for MergeConfig {
    fn default() -> Self {
        let mut cfg = Self::empty();
        for row in include_str!("../defaults.tsv").lines().skip(1) {
            let mut fields = row.split('\t');
            let section = fields.next().unwrap();
            match section {
                "cacheSize" => cfg.cache_size = fields.next().unwrap().parse().unwrap(),
                "orderSensitiveModifiers" => cfg.order_sensitive = fields.map(str::to_owned).collect(),
                "postfixLookupClassGroups" => cfg.postfix_lookup = fields.map(str::to_owned).collect(),
                _ => {
                    let name = fields.next().unwrap().to_owned();
                    match section {
                        "theme" => {
                            cfg.theme.insert(name, fields.map(Rule::decode).collect());
                        }
                        "classGroups" => {
                            cfg.class_groups.insert(name, fields.map(Rule::decode).collect());
                        }
                        "conflictingClassGroups" => {
                            cfg.conflicts.insert(name, fields.map(str::to_owned).collect());
                        }
                        "conflictingClassGroupModifiers" => {
                            cfg.postfix_conflicts.insert(name, fields.map(str::to_owned).collect());
                        }
                        _ => unreachable!("unknown built-in config section"),
                    }
                }
            }
        }
        cfg
    }
}

type Predicate = (fn(&str) -> bool, String);
#[derive(Default)]
struct Groups {
    literals: HashMap<String, String>,
    predicates: HashMap<String, Vec<Predicate>>,
}
fn join_prefix(a: &str, b: &str) -> String {
    match (a, b) {
        ("", b) => b.into(),
        (a, "") => a.into(),
        _ => format!("{a}-{b}"),
    }
}
impl Groups {
    fn add(
        &mut self,
        id: &str,
        prefix: &str,
        rules: &[Rule],
        theme: &IndexMap<String, Vec<Rule>>,
        visiting: &mut Vec<String>,
    ) -> Result<(), String> {
        for rule in rules {
            match rule {
                Rule::Literal(value) => {
                    self.literals.insert(join_prefix(prefix, value), id.into());
                }
                Rule::Validator { prefix: sub, test } => {
                    self.predicates
                        .entry(join_prefix(prefix, sub))
                        .or_default()
                        .push((*test, id.into()));
                }
                Rule::Theme { prefix: sub, scale } => {
                    if visiting.contains(scale) {
                        return Err(format!("recursive theme scale: {scale}"));
                    }
                    if let Some(rules) = theme.get(scale) {
                        visiting.push(scale.clone());
                        self.add(id, &join_prefix(prefix, sub), rules, theme, visiting)?;
                        visiting.pop();
                    }
                }
            }
        }
        Ok(())
    }

    fn classify<'a>(&'a self, value: &'a str) -> Option<Group<'a>> {
        if let Some(property) = value.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            let (key, _) = property.split_once(':')?;
            return (!key.is_empty()).then_some(Group::Property(key));
        }
        let value = value.strip_prefix('-').unwrap_or(value);
        if let Some(group) = self.literals.get(value) {
            return Some(Group::Named(group));
        }
        for (prefix, tail) in value
            .rmatch_indices('-')
            .map(|(pos, _)| (&value[..pos], &value[pos + 1..]))
            .chain(std::iter::once(("", value)))
        {
            if let Some(predicates) = self.predicates.get(prefix)
                && let Some((_, group)) = predicates.iter().find(|(test, _)| test(tail))
            {
                return Some(Group::Named(group));
            }
        }
        None
    }
}
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Group<'a> {
    Named(&'a str),
    Property(&'a str),
}

pub struct Merger {
    config: MergeConfig,
    groups: Groups,
    cache: Mutex<HashMap<String, String>>,
}
impl Merger {
    pub fn new(config: MergeConfig) -> Result<Self, String> {
        let mut groups = Groups::default();
        for (id, rules) in &config.class_groups {
            groups.add(id, "", rules, &config.theme, &mut Vec::new())?;
        }
        Ok(Self {
            config,
            groups,
            cache: Default::default(),
        })
    }
    pub fn into_config(self) -> crate::Config {
        crate::Config::custom(move |classes| self.merge(classes))
    }
    pub fn merge(&self, input: &str) -> String {
        if self.config.cache_size == 0 {
            return self.resolve(input);
        }
        if let Some(hit) = self.cache.lock().unwrap().get(input) {
            return hit.clone();
        }
        let result = self.resolve(input);
        let mut cache = self.cache.lock().unwrap();
        if cache.len() >= self.config.cache_size {
            cache.clear();
        }
        cache.insert(input.into(), result.clone());
        result
    }
    fn resolve(&self, input: &str) -> String {
        let mut claimed = HashSet::new();
        let mut kept = Vec::new();
        for token in input.split_whitespace().rev() {
            if let Some((context, important, group, postfix)) = self.parse(token) {
                if !claimed.insert((context.clone(), important, group)) {
                    continue;
                }
                if let Group::Named(id) = group {
                    for other in self.config.conflicts.get(id).into_iter().flatten().chain(
                        self.config
                            .postfix_conflicts
                            .get(id)
                            .filter(|_| postfix)
                            .into_iter()
                            .flatten(),
                    ) {
                        claimed.insert((context.clone(), important, Group::Named(other)));
                    }
                }
            }
            kept.push(token);
        }
        kept.reverse();
        kept.join(" ")
    }
    fn parse<'a>(&'a self, token: &'a str) -> Option<(String, bool, Group<'a>, bool)> {
        let token = if self.config.prefix.is_empty() {
            token
        } else {
            token.strip_prefix(self.config.prefix.as_str())?.strip_prefix(':')?
        };
        let mut depth = 0i32;
        let mut start = 0;
        let mut slash = None;
        let mut modifiers = Vec::new();
        for (i, b) in token.bytes().enumerate() {
            match b {
                b'[' | b'(' => depth += 1,
                b']' | b')' => depth -= 1,
                b':' if depth == 0 => {
                    modifiers.push(&token[start..i]);
                    start = i + 1;
                    slash = None;
                }
                b'/' if depth == 0 => slash = Some(i),
                _ => {}
            }
        }
        let raw = &token[start..];
        let suffix = raw.ends_with('!');
        let legacy = !suffix && raw.starts_with('!');
        let value = if suffix {
            &raw[..raw.len() - 1]
        } else if legacy {
            &raw[1..]
        } else {
            raw
        };
        let mut simple = None;
        if let Some(i) = slash.filter(|i| *i > start)
            && let Some(before) = value.get(..i - start)
            && before.len() < value.len()
        {
            simple = self.groups.classify(before);
        }
        let mut postfix = simple.is_some();
        let group = match simple {
            Some(Group::Named(id)) if self.config.postfix_lookup.iter().any(|g| g == id) => {
                let full = self.groups.classify(value).unwrap_or(Group::Named(id));
                postfix = full == Group::Named(id);
                full
            }
            Some(group) => group,
            None => self.groups.classify(value)?,
        };
        let mut first = 0;
        for i in 0..modifiers.len() {
            if modifiers[i].starts_with('[') || self.config.order_sensitive.iter().any(|m| m == modifiers[i]) {
                modifiers[first..i].sort_unstable();
                first = i + 1;
            }
        }
        modifiers[first..].sort_unstable();
        Some((modifiers.join(":"), suffix || legacy, group, postfix))
    }
}

pub fn default_merger() -> &'static Merger {
    static MERGER: LazyLock<Merger> =
        LazyLock::new(|| Merger::new(MergeConfig::default()).expect("valid built-in Tailwind groups"));
    &MERGER
}
