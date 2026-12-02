use serde_json::Value;
use tailwind_variants::{Config, Selection, tv};

tv! {
    flat {
        base: "inline-flex px-4",
        variants: {
            tone: { Primary => "bg-blue-500", Outline => "border" },
            gap: { 0 => "gap-0", 2 => "gap-2" },
            busy: { true => "wait", false => "ready" },
        },
        defaults: { tone: Primary, gap: 2 },
        compound_variants: [
            { tone: [Primary, Outline], gap: 0 } => "compact",
            { busy: false } => "interactive",
        ],
    }
}

mod design {
    use tailwind_variants::tv;
    tv! {
        pub parts {
            base: "ignored",
            slots: { base: "flex", title: "text-sm", icon: "size-4" },
            variants: {
                tone: { Primary => { title: "text-blue-500" }, Outline => ["border", "px-1"] },
                busy: { true => { icon: "spin" }, false => { title: "ready" } },
            },
            defaults: { tone: Primary, busy: true },
            compound_variants: [{ busy: false } => { title: "interactive" }],
            compound_slots: [{ tone: [Primary, Outline] } => [title, icon]: "shared"],
        }
    }
}

tv! {
    composed {
        extend: [flat, design::parts],
        base: "rounded-lg",
        variants: { tone: { Outline => { title: "font-bold" } }, loud: { true => "uppercase" } },
        defaults: { tone: Outline },
    }
}
tv! { final_card { extend: composed, variants: { tone: { Quiet = "muted" => { title: "quiet" } } } } }

fn props<'a>(mut builder: Selection<'a>, values: &Value) -> Selection<'a> {
    for (key, value) in values.as_object().unwrap() {
        if key == "class" || key == "className" {
            builder = builder.class(value.as_str().unwrap());
        } else if value.is_null() {
            builder = builder.set(key, None);
        } else if let Some(s) = value.as_str() {
            builder = builder.set(key, Some(s));
        } else {
            builder = builder.set(key, Some(&value.to_string()));
        }
    }
    builder
}

#[test]
fn pinned_recipe_outputs() {
    for line in include_str!("fixtures/recipes.jsonl").lines() {
        let row: Value = serde_json::from_str(line).unwrap();
        let merge = row["merge"].as_bool().unwrap();
        if merge && !cfg!(feature = "merge") {
            continue;
        }
        let recipe = match row["name"].as_str().unwrap() {
            "flat" => flat::recipe(),
            "parts" => design::parts::recipe(),
            "composed" => composed::recipe(),
            _ => unreachable!(),
        };
        let config = if merge { Config::Default } else { Config::Join };
        let mut builder = props(recipe.select().with_config(config), &row["props"]);
        if let Some(slot) = row["slot"].as_str() {
            builder = props(builder.slot(slot).unwrap(), &row["local"]);
        }
        assert_eq!(builder.classes(), row["result"].as_str().unwrap(), "{line}");
    }
}

#[cfg(feature = "merge")]
#[test]
fn pinned_merge_outputs() {
    for (input, expected) in include_str!("fixtures/merge.tsv")
        .lines()
        .map(|l| l.split_once('\t').unwrap())
    {
        assert_eq!(tailwind_variants::tw_merge(input), expected, "{input}");
    }
}

#[test]
fn typed_builders_and_independent_slots() {
    use final_card::{Gap, Tone};
    assert_eq!("muted".parse(), Ok(Tone::Quiet));
    assert!("unknown".parse::<Tone>().is_err());
    assert_eq!(Gap::N0.as_str(), "0");
    let card = final_card().tone(Tone::Quiet).busy(false).gap(Gap::N0).loud(true);
    assert!(card.title().classes().contains("quiet"));
    assert!(card.title().tone(Tone::Primary).classes().contains("text-blue-500"));
    assert!(card.title().classes().contains("quiet"));
    assert!(card.base().classes().contains("uppercase"));
    assert!(card.tone(None).title().explain().props["tone"].is_none());
}

#[test]
fn nested_conditional_classes_and_custom_merger() {
    use tailwind_variants::{ClassValue, clsx, cn, cx, tw_join};
    let enabled = ClassValue::conditional([("a", true), ("b", false)]);
    assert_eq!(cx!([0, 1], enabled, None::<String>, "  c   d "), "0 1 a c d");
    assert_eq!(cn!(0), "0");
    assert_eq!(cn!("a", 0), if cfg!(feature = "merge") { "a" } else { "a 0" });
    assert_eq!(clsx([1, 0, 2]), "1 2");
    assert_eq!(tw_join([1, 0, 2]), "");
    assert_eq!(cx!(), "");
    assert_eq!(
        flat()
            .with_config(Config::custom(str::to_uppercase))
            .tone(flat::Tone::Outline)
            .class("x")
            .classes(),
        "INLINE-FLEX PX-4 BORDER GAP-2 READY INTERACTIVE X"
    );
}

#[cfg(feature = "merge")]
#[test]
fn custom_configuration_is_instance_local() {
    use tailwind_variants::merge::{MergeConfig, Merger, Rule, validators};
    let mut config = MergeConfig {
        prefix: "tw".into(),
        cache_size: 1,
        ..MergeConfig::default()
    };
    config.theme["spacing"].push("unit".into());
    config
        .class_groups
        .insert("widget".into(), vec![Rule::validator("widget", validators::integer)]);
    config.conflicts.insert("widget".into(), vec!["px".into()]);
    let merge = Merger::new(config).unwrap();
    assert_eq!(merge.merge("tw:px-unit tw:widget-2 px-2 px-4"), "tw:widget-2 px-2 px-4");
    assert_eq!(merge.merge("tw:widget-2 tw:px-unit"), "tw:widget-2 tw:px-unit");
    assert_eq!(tailwind_variants::tw_merge("widget-1 widget-2"), "widget-1 widget-2");
    let mut cfg = MergeConfig::empty();
    cfg.class_groups
        .insert("custom".into(), vec![Rule::from_theme("foo", "a")]);
    cfg.theme.insert("a".into(), vec![Rule::from_theme("", "a")]);
    assert!(Merger::new(cfg).is_err());
}
