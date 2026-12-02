# Tailwind Variants for Rust

Declare a component's styles once. Get a typed builder for selecting variants and resolving Tailwind classes in native Rust or WebAssembly.

Run `cargo run -p tailwind-variants --example button` from this workspace to see how a button's classes are chosen and which padding utility the caller overrides.

```rust
use tailwind_variants::tv;

tv! {
    pub button {
        base: "inline-flex items-center rounded-md",
        variants: {
            tone: {
                Primary => "bg-primary text-primary-foreground",
                Outline => "border border-input bg-background",
            },
            size: { Small => "h-8 px-3", Medium => "h-9 px-4" },
        },
        defaults: { tone: Primary, size: Medium },
    }
}

let classes = button().tone(button::Tone::Outline)
    .size(button::Size::Small).class("px-6").classes();
#[cfg(feature = "merge")]
assert_eq!(classes, "inline-flex items-center rounded-md border border-input bg-background h-8 px-6");
```

## What the macro generates

`tv!` expands into a function and a module with the recipe's name. Rust keeps functions and modules in separate namespaces. Calling `button()` starts a builder. The module contains an enum per named axis, the builder type `button::Props`, and the reusable definition at `button::recipe()`. The recipe is initialized once. Each builder owns its selections, so it can be cloned and changed independently. Calling `.classes()` returns an owned `String`.

A named choice gets a kebab-case wire value, so `ExtraSmall` can be parsed from `"extra-small"`. Write `ExtraSmall = "xs" => "h-6"` to supply another spelling. Generated enums implement `FromStr` and `as_str()`. A boolean axis accepts `bool`. Numeric choices such as `0 => "gap-0"` and `-1 => "-m-1"` generate enum cases `N0` and `Neg1`. Omit a setter to inherit the default. Pass `None` to provide an explicit null selection.

## Slots, compounds, and extension

```rust
use tailwind_variants::tv;

tv! {
    pub notice {
        slots: { base: "flex gap-2", title: "font-semibold", icon: "size-4" },
        variants: {
            tone: {
                Info => { base: "bg-blue-50", icon: "text-blue-700" },
                Danger => { base: "bg-red-50", icon: "text-red-700" },
            },
            compact: { true => { base: "gap-1" }, false => "" },
        },
        defaults: { tone: Info },
        compound_variants: [
            { tone: Danger, compact: true } => { title: "underline" },
        ],
        compound_slots: [
            { tone: [Info, Danger] } => [title, icon]: "shrink-0",
        ],
    }
}
tv! {
    pub banner {
        extend: notice,
        slots: { base: "rounded-lg p-4" },
        defaults: { tone: Danger },
    }
}
let warning = banner().compact(true);
assert_eq!(warning.title().classes(), "font-semibold underline shrink-0");
assert_eq!(warning.icon().tone(banner::Tone::Info).class("ml-1").classes(),
           "size-4 text-blue-700 shrink-0 ml-1");
assert_eq!(warning.icon().classes(), "size-4 text-red-700 shrink-0");
```

A slot gets its own overrides. Use `.base().class(...)` for the outer element of a slotted recipe. A string or array on a slotted variant or compound targets the base slot. A map names the affected slots. An empty `slots: {}` enables the implicit base slot. Conditions in one rule must all match. A list of choices inside a condition matches any member. Unconditional rules use `{}`.

Use `extend: [first, second]` to compose several parents in order. Parent classes, slots and rules accumulate, later defaults take precedence, and the child may add choices to an inherited axis. A child exposes its whole selection type through its own module, including inherited axes and slots. `Recipe::extend` and `Recipe::select` also work with runtime definitions.

## Classes and configuration

```rust
use tailwind_variants::{cn, cx, ClassValue, Config};

let pending = true;
let classes = cx!("inline-flex", ["relative", "gap-1"],
                  ClassValue::conditional([("opacity-50", pending)]));
assert_eq!(classes, "inline-flex relative gap-1 opacity-50");
#[cfg(feature = "merge")]
assert_eq!(cn!("px-2", "px-4"), "px-4");
assert_eq!(Config::Join.cn(["px-2", "px-4"]), "px-2 px-4");
```

`cx!` joins nested and conditional values. `cn!` also resolves Tailwind conflicts. The functions `clsx`, `tw_join`, `tw_merge`, `cx`, and `cn` accept one value or a list. A builder's `.class(...)` accepts the same class inputs and can be repeated. Write complete responsive utilities such as `"px-2 md:px-4"` in files your Tailwind build scans.

Share a `Config` across recipes with the `config:` field, use `.with_config(config)` on a selection, or call `config.cn(...)` directly. Use `Config::Join` to keep conflicting utilities. Set `default-features = false` in the dependency declaration to omit the built-in tables and use joining by default. Both builds accept an injected `Config::custom(|classes| ...)`.

```rust
# #[cfg(feature = "merge")] {
use tailwind_variants::merge::{MergeConfig, Merger, Rule};

let mut config = MergeConfig::default();
config.theme.get_mut("animate").unwrap().push(Rule::from("wiggle"));
let merger = Merger::new(config).unwrap();
assert_eq!(merger.merge("animate-spin animate-wiggle"), "animate-wiggle");
let shared = merger.into_config();
# }
```

Use `MergeConfig::empty()` for a full custom grammar. Edit the default config's ordered maps to extend or replace class groups, validators, theme scales, directional conflicts, postfix rules, order-sensitive modifiers, prefix, and cache size. `Rule::validator` takes a Rust predicate, and `Rule::from_theme` references a scale. Each merger has its own bounded cache.

Call `.explain()` on a builder or slot to inspect effective props, class contributions, removed utilities, and the final string. It runs on demand and works without a browser console.

## Using the package locally

Add a path dependency to the consuming Cargo manifest, adjusting the path for that crate.

```toml
[dependencies]
tailwind-variants = { path = "crates/tailwind-variants" }
```

The Leptos button in this workspace is a live consumer. The library itself has no dependency on Leptos, JavaScript, a browser, or a CSS build tool.

## Compatibility checks

Run `cargo test -p tailwind-variants` and `cargo test -p tailwind-variants --no-default-features`. The tests use checked-in output from the JavaScript reference. To regenerate the data, extract the npm tarball for `tailwind-variants@4.1.0` and run the scripts in `tools/` with the extracted package directory as their argument. Node is only needed to regenerate the data.
