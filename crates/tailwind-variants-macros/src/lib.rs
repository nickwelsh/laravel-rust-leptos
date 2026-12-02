use proc_macro::TokenStream;
use proc_macro2::{Ident, TokenStream as Tokens};
use quote::{format_ident, quote};
use std::{
    collections::HashSet,
    hash::{DefaultHasher, Hash, Hasher},
};
use syn::{
    Result, bracketed, parenthesized,
    parse::{Parse, ParseStream},
    parse_macro_input,
};
mod parse;
use parse::{Body, Classes, Declaration, Key, Rule, literal, type_name};

struct Invocation {
    runtime: Tokens,
    parents: Vec<Body>,
    declaration: Declaration,
    original: Tokens,
}
impl Parse for Invocation {
    fn parse(input: ParseStream) -> Result<Self> {
        let path;
        parenthesized!(path in input);
        let known;
        bracketed!(known in input);
        let mut parents = Vec::new();
        while !known.is_empty() {
            parents.push(known.parse()?);
        }
        let original = input.fork().parse()?;
        Ok(Self {
            runtime: path.parse()?,
            parents,
            original,
            declaration: input.parse()?,
        })
    }
}

#[proc_macro]
#[doc(hidden)]
pub fn __compose(input: TokenStream) -> TokenStream {
    let call = parse_macro_input!(input as Invocation);
    expand(call).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[derive(Default)]
struct Schema {
    axes: Vec<(Ident, Vec<Key>)>,
    slots: Vec<Ident>,
}
impl Schema {
    fn include(&mut self, body: &Body) -> Result<()> {
        for axis in &body.axes {
            if !self.axes.iter().any(|(k, _)| *k == axis.name) {
                self.axes.push((axis.name.clone(), vec![]));
            }
            let (_, choices) = self.axes.iter_mut().find(|(k, _)| *k == axis.name).unwrap();
            for (key, _) in &axis.values {
                if let Some(k) = choices.iter().find(|k| k.ident == key.ident || k.wire == key.wire) {
                    if k.ident != key.ident || k.wire != key.wire || k.boolean != key.boolean {
                        return Err(syn::Error::new(
                            key.ident.span(),
                            "incompatible choice names on an inherited axis",
                        ));
                    }
                } else {
                    choices.push(key.clone());
                }
            }
        }
        if let Some(slots) = &body.slots {
            for key in std::iter::once(&format_ident!("base")).chain(slots.iter().map(|(k, _)| k)) {
                if !self.slots.contains(key) {
                    self.slots.push(key.clone());
                }
            }
        }
        Ok(())
    }
    fn tokens(&self) -> Tokens {
        let axes = self.axes.iter().map(|(name, values)| {
            let choices = values.iter().map(|key| {
                let wire = &key.wire;
                if key.boolean {
                    let b = wire == "true";
                    quote!(#b => "")
                } else {
                    let id = &key.ident;
                    quote!(#id = #wire => "")
                }
            });
            quote!(#name: {#(#choices),*})
        });
        let slots = &self.slots;
        let slot_field = (!slots.is_empty()).then(|| quote!(slots: {#(#slots: ""),*},));
        quote!({ #slot_field variants:{#(#axes),*} })
    }
    fn wire(&self, axis: &Ident, key: &Key) -> Result<&str> {
        let (_, values) = self
            .axes
            .iter()
            .find(|(name, _)| name == axis)
            .ok_or_else(|| syn::Error::new(axis.span(), "unknown variant axis"))?;
        if key.boolean && !values.is_empty() && values.iter().all(|k| k.boolean) {
            return Ok(if key.wire == "true" { "true" } else { "false" });
        }
        values
            .iter()
            .find(|k| k.ident == key.ident)
            .map(|k| k.wire.as_str())
            .ok_or_else(|| syn::Error::new(key.ident.span(), "unknown choice for this axis"))
    }
    fn slot(&self, key: &Ident) -> Result<()> {
        if self.slots.contains(key) {
            Ok(())
        } else {
            Err(syn::Error::new(key.span(), "unknown slot"))
        }
    }
    fn classes(&self, rt: &Tokens, classes: &Classes) -> Result<Tokens> {
        match classes {
            Classes::Base(expr) => Ok(quote!(#rt::base_slot(#rt::cx(#expr)))),
            Classes::Slots(entries) => {
                let mut statements = Vec::new();
                for (id, expr) in entries {
                    self.slot(id)?;
                    statements.push(quote!(map.insert(stringify!(#id).into(),#rt::cx(#expr));));
                }
                Ok(quote!({ let mut map=#rt::ClassesBySlot::new(); #(#statements)* map }))
            }
        }
    }
    fn rule(&self, rt: &Tokens, rule: &Rule) -> Result<Tokens> {
        let mut conditions = vec![];
        for (axis, keys) in &rule.when {
            let wires = keys.iter().map(|k| self.wire(axis, k)).collect::<Result<Vec<_>>>()?;
            conditions.push(quote!(when.insert(stringify!(#axis).into(),vec![#(#wires.into()),*]);));
        }
        let classes = if let Some(slots) = &rule.slots {
            for slot in slots {
                self.slot(slot)?;
            }
            let Classes::Base(expr) = &rule.classes else {
                return Err(syn::Error::new(
                    proc_macro2::Span::call_site(),
                    "compound_slots requires a class value after its targets",
                ));
            };
            quote!({ let text=#rt::cx(#expr); let mut map=#rt::ClassesBySlot::new(); #(map.insert(stringify!(#slots).into(),text.clone());)* map })
        } else {
            self.classes(rt, &rule.classes)?
        };
        Ok(quote!({let mut when=#rt::Conditions::new(); #(#conditions)* #rt::Compound { when, classes:#classes } }))
    }
}

fn expand(call: Invocation) -> Result<Tokens> {
    let Invocation {
        runtime: rt,
        parents,
        declaration,
        original,
    } = call;
    let Declaration { vis, name, body } = declaration;
    if let Some(parent) = body.parents.get(parents.len()) {
        let known = parents
            .iter()
            .map(|b| {
                let mut s = Schema::default();
                s.include(b)?;
                Ok(s.tokens())
            })
            .collect::<Result<Vec<_>>>()?;
        return Ok(quote!(#parent::__schema! { (#rt) [#(#known)*] #original }));
    }
    let mut schema = Schema::default();
    for parent in &parents {
        schema.include(parent)?;
    }
    schema.include(&body)?;
    let mut fields = Vec::new();
    if let Some(expr) = body.base {
        fields.push(quote!(recipe.base=#rt::cx(#expr);));
    }
    if let Some(expr) = body.config {
        fields.push(quote!(recipe.config=#expr;));
    }
    if let Some(slots) = body.slots {
        let (names, values): (Vec<_>, Vec<_>) = slots.into_iter().unzip();
        fields.push(quote!({ let mut slots=#rt::ClassesBySlot::new(); #(slots.insert(stringify!(#names).into(),#rt::cx(#values));)* recipe.slots=Some(slots); }));
    }
    for axis in body.axes {
        let axis_name = axis.name;
        let mut values = vec![];
        for (key, classes) in axis.values {
            let wire = key.wire;
            let classes = match &classes {
                Classes::Base(expr) => quote!(#rt::VariantClasses::from_value(#expr)),
                Classes::Slots(_) => {
                    let slots = schema.classes(&rt, &classes)?;
                    quote!(#rt::VariantClasses::Slots(#slots))
                }
            };
            values.push(quote!(options.insert(#wire.into(),#classes);));
        }
        fields.push(
            quote!({ let options=recipe.variants.entry(stringify!(#axis_name).into()).or_default(); #(#values)* }),
        );
    }
    for (axis, key) in body.defaults {
        let wire = schema.wire(&axis, &key)?;
        fields.push(quote!(recipe.defaults.insert(stringify!(#axis).into(),#wire.into());));
    }
    for rule in &body.compounds {
        let code = schema.rule(&rt, rule)?;
        fields.push(quote!(recipe.compound_variants.push(#code);));
    }
    for rule in &body.compound_slots {
        let code = schema.rule(&rt, rule)?;
        fields.push(quote!(recipe.compound_slots.push(#code);));
    }
    let mut methods: HashSet<String> = ["classes", "class", "explain", "with_config", "recipe"]
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut types: HashSet<String> = ["Props", "Builder"].into_iter().map(str::to_string).collect();
    let mut enums = vec![];
    let mut setters = vec![];
    for (axis, values) in &schema.axes {
        if !methods.insert(axis.to_string()) {
            return Err(syn::Error::new(axis.span(), "axis conflicts with a builder method"));
        }
        let ty = type_name(axis)?;
        let boolean = !values.is_empty() && values.iter().all(|k| k.boolean);
        let (arg, wire) = if boolean {
            (quote!(bool), quote!(if value { "true" } else { "false" }))
        } else {
            if !types.insert(ty.to_string()) {
                return Err(syn::Error::new(axis.span(), "axis conflicts with a generated type"));
            }
            let ids: Vec<_> = values.iter().map(|k| &k.ident).collect();
            let names: Vec<_> = values.iter().map(|k| literal(&k.wire, k.ident.span())).collect();
            enums.push(quote! {
                #[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
                pub enum #ty { #(#ids),* }
                impl #ty {
                    pub fn as_str(self) -> &'static str {
                        match self { #(Self::#ids => #names),* }
                    }
                }
                impl ::core::str::FromStr for #ty {
                    type Err = #rt::UnknownChoice;
                    fn from_str(input: &str) -> ::core::result::Result<Self, #rt::UnknownChoice> {
                        match input {
                            #(#names => Ok(Self::#ids),)*
                            _ => Err(#rt::UnknownChoice::new(stringify!(#axis), input)),
                        }
                    }
                }
            });
            (quote!(#ty), quote!(value.as_str()))
        };
        setters.push(quote! {
            pub fn #axis(mut self, choice: impl ::core::convert::Into<::core::option::Option<#arg>>) -> Self {
                self.selection = self.selection.set(stringify!(#axis), choice.into().map(|value| #wire));
                self
            }
        });
    }
    let mut getters = vec![];
    for slot in &schema.slots {
        if !methods.insert(slot.to_string()) {
            return Err(syn::Error::new(
                slot.span(),
                "slot conflicts with a builder method or axis",
            ));
        }
        getters.push(quote!(pub fn #slot(&self) -> Props<true> {
            Props { selection: self.selection.slot(stringify!(#slot)).expect("declared slot") }
        }));
    }
    let paths = body.parents;
    let description = schema.tokens();
    // Export the schema through the module so a dependent crate can extend it.
    let mut hash = DefaultHasher::new();
    let span = name.span().unwrap();
    (
        span.file(),
        span.line(),
        span.column(),
        name.to_string(),
        original.to_string(),
    )
        .hash(&mut hash);
    let hidden = format_ident!("__tv_schema_{}_{:x}", name, hash.finish());
    Ok(quote! {
        #[doc(hidden)]
        #[macro_export]
        macro_rules! #hidden {
            (($($runtime:tt)*) [$($known:tt)*] $($definition:tt)*) => {
                $($runtime)*::__compose! { ($($runtime)*) [$($known)* #description] $($definition)* }
            };
        }
        #vis mod #name {
            #[doc(hidden)]
            pub use #hidden as __schema;
            #(#enums)*
            #[derive(Clone)]
            #[must_use]
            pub struct Props<const SLOT: bool = false> {
                pub(super) selection: #rt::Selection<'static>,
            }
            pub type Builder = Props<false>;
            pub fn recipe() -> &'static #rt::Recipe { Builder::recipe() }
            impl<const SLOT: bool> Props<SLOT> {
                #(#setters)*
                pub fn class(mut self, classes: impl ::core::convert::Into<#rt::ClassValue>) -> Self {
                    self.selection = self.selection.class(classes);
                    self
                }
                pub fn with_config(mut self, config: #rt::Config) -> Self {
                    self.selection = self.selection.with_config(config);
                    self
                }
                pub fn classes(&self) -> ::std::string::String { self.selection.classes() }
                pub fn explain(&self) -> #rt::Explanation { self.selection.explain() }
            }
            impl Props<false> { #(#getters)* }
        }
        impl #name::Builder {
            pub fn recipe() -> &'static #rt::Recipe {
                static RECIPE: ::std::sync::OnceLock<#rt::Recipe> = ::std::sync::OnceLock::new();
                RECIPE.get_or_init(|| {
                    let mut recipe = #rt::Recipe::default();
                    #(#fields)*
                    recipe.extend(&[#(#paths::recipe()),*])
                })
            }
        }
        #vis fn #name() -> #name::Builder { #name::Props { selection: #name::recipe().select() } }
    })
}
