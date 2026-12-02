use crate::{ClassValue, Config, cx};
use indexmap::IndexMap;

pub type ClassesBySlot = IndexMap<String, String>;
pub type Variants = IndexMap<String, IndexMap<String, VariantClasses>>;
pub type Conditions = IndexMap<String, Vec<String>>;
pub type Props = IndexMap<String, Option<String>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownChoice {
    pub axis: &'static str,
    pub value: String,
}
impl UnknownChoice {
    #[doc(hidden)]
    pub fn new(axis: &'static str, value: &str) -> Self {
        Self {
            axis,
            value: value.into(),
        }
    }
}
impl std::fmt::Display for UnknownChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unknown {} choice {:?}", self.axis, self.value)
    }
}
impl std::error::Error for UnknownChoice {}

#[derive(Clone, Debug, Default)]
pub struct Compound {
    pub when: Conditions,
    pub classes: ClassesBySlot,
}

/// Preserve the author's value shape because upstream extension treats lists
/// and slot dictionaries differently even when they produce the same text.
#[derive(Clone, Debug)]
pub enum VariantClasses {
    Text(String),
    List(String),
    Slots(ClassesBySlot),
}
impl VariantClasses {
    pub fn from_value(value: impl Into<ClassValue>) -> Self {
        let value = value.into();
        if matches!(value, ClassValue::List(_)) {
            Self::List(cx(value))
        } else {
            Self::Text(cx(value))
        }
    }
    fn for_slot(&self, slot: &str) -> Option<&String> {
        match self {
            Self::Text(s) | Self::List(s) => (slot == "base").then_some(s),
            Self::Slots(slots) => slots.get(slot),
        }
    }
    fn into_list(self) -> String {
        match self {
            Self::Text(s) | Self::List(s) => s,
            Self::Slots(slots) => slots
                .into_iter()
                .filter(|(_, s)| !s.is_empty())
                .map(|(k, _)| k)
                .collect::<Vec<_>>()
                .join(" "),
        }
    }
    fn inherit(parent: Self, child: Self) -> Self {
        match (parent, child) {
            (parent @ Self::List(_), child) | (parent, child @ Self::List(_)) => {
                let mut list = parent.into_list();
                append(&mut list, &child.into_list());
                Self::List(list)
            }
            (Self::Text(mut a), Self::Text(b)) => {
                append(&mut a, &b);
                Self::Text(a)
            }
            (Self::Slots(a), Self::Slots(b)) => Self::Slots(merge_slots(a, &b)),
            (Self::Text(a), Self::Slots(b)) => Self::Slots(merge_slots(base_slot(a), &b)),
            (Self::Slots(a), Self::Text(b)) => Self::Slots(merge_slots(a, &base_slot(b))),
        }
    }
}

/// Reusable, ordered recipe definition. A value can be inspected, edited, and composed.
#[derive(Clone, Default)]
pub struct Recipe {
    pub base: String,
    pub slots: Option<ClassesBySlot>,
    pub variants: Variants,
    pub defaults: IndexMap<String, String>,
    pub compound_variants: Vec<Compound>,
    pub compound_slots: Vec<Compound>,
    pub config: Config,
}

fn append(dst: &mut String, value: &str) {
    if !value.is_empty() {
        if !dst.is_empty() {
            dst.push(' ');
        }
        dst.push_str(value);
    }
}
fn merge_slots(mut first: ClassesBySlot, later: &ClassesBySlot) -> ClassesBySlot {
    for (name, classes) in later {
        append(first.entry(name.clone()).or_default(), classes);
    }
    first
}

impl Recipe {
    /// Fold flattened parents from left to right, then apply the child definition.
    pub fn extend(mut self, parents: &[&Recipe]) -> Self {
        let parent = parents.iter().copied().cloned().reduce(|mut acc, next| {
            acc.slots = match (acc.slots.take(), next.slots.as_ref()) {
                (None, None) => None,
                (a, b) => {
                    let a = a.unwrap_or_else(|| base_slot(acc.base.clone()));
                    let b = b.cloned().unwrap_or_else(|| base_slot(next.base.clone()));
                    Some(merge_slots(a, &b))
                }
            };
            let mut child = next;
            child.slots = acc.slots.take();
            child.inherit_fields(acc);
            child
        });
        let inherited_base = parent.as_ref().map(|p| p.base.as_str()).unwrap_or("");
        let inherited_slots = parent.as_ref().and_then(|p| p.slots.as_ref());
        self.slots = match (inherited_slots, self.slots.take()) {
            (None, None) => None,
            (None, Some(local)) => {
                let mut base = self.base.clone();
                append(&mut base, inherited_base);
                let mut slots = base_slot(base);
                slots.extend(local);
                Some(slots)
            }
            (Some(parent), local) => {
                let mut extra = base_slot(self.base.clone());
                extra.extend(local.unwrap_or_default());
                Some(merge_slots(parent.clone(), &extra))
            }
        };
        if let Some(parent) = parent {
            self.inherit_fields(parent);
        }
        self
    }

    fn inherit_fields(&mut self, mut parent: Recipe) {
        append(&mut parent.base, &self.base);
        self.base = parent.base;
        // Upstream enumerates the child's axes first, then the parent-only axes.
        for (axis, options) in parent.variants {
            let child = self.variants.entry(axis).or_default();
            for (key, inherited) in options {
                match child.entry(key) {
                    indexmap::map::Entry::Occupied(mut entry) => {
                        let merged = VariantClasses::inherit(inherited, entry.get().clone());
                        entry.insert(merged);
                    }
                    indexmap::map::Entry::Vacant(entry) => {
                        entry.insert(inherited);
                    }
                }
            }
        }
        parent.defaults.extend(std::mem::take(&mut self.defaults));
        self.defaults = parent.defaults;
        parent.compound_variants.append(&mut self.compound_variants);
        self.compound_variants = parent.compound_variants;
        parent.compound_slots.append(&mut self.compound_slots);
        self.compound_slots = parent.compound_slots;
    }

    pub fn select(&self) -> Selection<'_> {
        Selection {
            recipe: self,
            config: self.config.clone(),
            props: Props::new(),
            slot: None,
            slot_props: Props::new(),
            extra: String::new(),
        }
    }
}

pub fn base_slot(classes: String) -> ClassesBySlot {
    [(String::from("base"), classes)].into()
}

#[derive(Clone)]
pub struct Selection<'a> {
    recipe: &'a Recipe,
    config: Config,
    props: Props,
    slot: Option<String>,
    slot_props: Props,
    extra: String,
}

/// Each class contribution and the output of the configured merger.
#[derive(Debug, PartialEq, Eq)]
pub struct Explanation {
    pub props: Props,
    pub contributions: Vec<(String, String)>,
    pub removed: Vec<String>,
    pub result: String,
}

impl Selection<'_> {
    pub fn with_config(mut self, config: Config) -> Self {
        self.config = config;
        self
    }
    pub fn class(mut self, classes: impl Into<ClassValue>) -> Self {
        append(&mut self.extra, &cx(classes));
        self
    }
    /// Set a runtime axis. None is an explicit null, distinct from omission.
    pub fn set(mut self, axis: &str, value: Option<&str>) -> Self {
        let props = if self.slot.is_some() {
            &mut self.slot_props
        } else {
            &mut self.props
        };
        props.insert(axis.to_owned(), value.map(str::to_owned));
        self
    }
    pub fn slot(&self, name: &str) -> Option<Self> {
        let slots = self.recipe.slots.as_ref()?;
        (name == "base" || slots.contains_key(name)).then(|| Self {
            slot: Some(name.into()),
            slot_props: Props::new(),
            extra: String::new(),
            ..self.clone()
        })
    }
    fn prop(&self, axis: &str, compound: bool) -> Option<&str> {
        let local = self.slot_props.get(axis).filter(|v| compound || v.is_some());
        match local.or_else(|| self.props.get(axis)) {
            Some(value) => value.as_deref(),
            None => self.recipe.defaults.get(axis).map(String::as_str).or(Some("false")),
        }
    }
    fn matches(&self, rule: &Compound) -> bool {
        rule.when.iter().all(|(axis, options)| {
            let actual = self.prop(axis, true).filter(|v| !v.is_empty()).unwrap_or("false");
            options
                .iter()
                .any(|expected| expected == actual || expected.is_empty() && actual == "false")
        })
    }
    fn resolve(&self, mut record: impl FnMut(&str, &str)) -> String {
        let recipe = self.recipe;
        let slot = self.slot.as_deref().unwrap_or("base");
        let mut core = String::new();
        let mut add = |source: &str, classes: Option<&String>| {
            if let Some(s) = classes.filter(|s| !s.is_empty()) {
                append(&mut core, s);
                record(source, s);
            }
        };
        add(
            "base",
            match &recipe.slots {
                Some(slots) => slots.get(slot).or_else(|| (slot == "base").then_some(&recipe.base)),
                None => Some(&recipe.base),
            },
        );
        for (axis, options) in &recipe.variants {
            if let Some(value) = self.prop(axis, false) {
                let key = if value.is_empty() { "false" } else { value };
                add(axis, options.get(key).and_then(|c| c.for_slot(slot)));
            }
        }
        if !recipe.variants.is_empty() || recipe.slots.is_some() {
            for rule in &recipe.compound_variants {
                if self.matches(rule) {
                    add("compound_variant", rule.classes.get(slot));
                }
            }
        }
        if recipe.slots.is_some() {
            for rule in &recipe.compound_slots {
                if self.matches(rule) {
                    add("compound_slot", rule.classes.get(slot));
                }
            }
        }
        let mut result = if core.is_empty() {
            core
        } else {
            self.config.merge(&core)
        };
        if !self.extra.is_empty() && (recipe.slots.is_none() || self.slot.is_some()) {
            record("class", &self.extra);
            append(&mut result, &self.extra);
            result = self.config.merge(&result);
        }
        result
    }
    pub fn classes(&self) -> String {
        self.resolve(|_, _| {})
    }
    pub fn explain(&self) -> Explanation {
        let mut contributions = Vec::new();
        let result = self.resolve(|source, classes| contributions.push((source.to_owned(), classes.to_owned())));
        let mut props: Props = self
            .recipe
            .defaults
            .iter()
            .map(|(k, v)| (k.clone(), Some(v.clone())))
            .collect();
        props.extend(self.props.clone());
        props.extend(self.slot_props.clone());
        let kept: std::collections::HashSet<_> = result.split_whitespace().collect();
        let mut removed = indexmap::IndexSet::new();
        for (_, classes) in &contributions {
            removed.extend(
                classes
                    .split_whitespace()
                    .filter(|s| !kept.contains(s))
                    .map(str::to_owned),
            );
        }
        Explanation {
            props,
            contributions,
            removed: removed.into_iter().collect(),
            result,
        }
    }
}
