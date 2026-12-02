use heck::{ToKebabCase, ToUpperCamelCase};
use proc_macro2::Span;
use quote::format_ident;
use std::collections::HashSet;
use syn::{
    Expr, Ident, LitBool, LitInt, LitStr, Path, Result, Token, Visibility, braced, bracketed,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

pub fn comma_list<T>(input: ParseStream, mut item: impl FnMut(ParseStream) -> Result<T>) -> Result<Vec<T>> {
    let mut items = Vec::new();
    while !input.is_empty() {
        items.push(item(input)?);
        if input.is_empty() {
            break;
        }
        input.parse::<Token![,]>()?;
    }
    Ok(items)
}
fn fields<T>(input: ParseStream, mut value: impl FnMut(Ident, ParseStream) -> Result<T>) -> Result<Vec<T>> {
    let body;
    braced!(body in input);
    let mut keys = HashSet::new();
    comma_list(&body, |i| {
        let key: Ident = i.parse()?;
        if !keys.insert(key.to_string()) {
            return Err(syn::Error::new(key.span(), "duplicate field"));
        }
        i.parse::<Token![:]>()?;
        value(key, i)
    })
}

#[derive(Clone)]
pub struct Key {
    pub ident: Ident,
    pub wire: String,
    pub boolean: bool,
}
impl Key {
    fn named(ident: Ident, wire: String) -> Self {
        Self {
            ident,
            wire,
            boolean: false,
        }
    }
    pub fn read(input: ParseStream) -> Result<Self> {
        if input.peek(LitBool) {
            let b: LitBool = input.parse()?;
            let wire = b.value.to_string();
            Ok(Self {
                ident: Ident::new(&wire.to_upper_camel_case(), b.span()),
                wire,
                boolean: true,
            })
        } else if input.peek(LitInt) || input.peek(Token![-]) {
            let negative = input.parse::<Option<Token![-]>>()?.is_some();
            let n: LitInt = input.parse()?;
            let value = n.base10_digits();
            let prefix = if negative { "Neg" } else { "N" };
            Ok(Self::named(
                format_ident!("{prefix}{value}", span = n.span()),
                if negative { format!("-{value}") } else { value.into() },
            ))
        } else {
            let ident: Ident = input.parse()?;
            let wire = ident.to_string().to_kebab_case();
            Ok(Self::named(ident, wire))
        }
    }
}
pub enum Classes {
    Base(Expr),
    Slots(Vec<(Ident, Expr)>),
}
impl Parse for Classes {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(syn::token::Brace) {
            Ok(Self::Slots(fields(input, |k, i| Ok((k, i.parse()?)))?))
        } else {
            Ok(Self::Base(input.parse()?))
        }
    }
}

pub struct Axis {
    pub name: Ident,
    pub values: Vec<(Key, Classes)>,
}
pub struct Rule {
    pub when: Vec<(Ident, Vec<Key>)>,
    pub slots: Option<Vec<Ident>>,
    pub classes: Classes,
}
fn conditions(input: ParseStream) -> Result<Vec<(Ident, Vec<Key>)>> {
    fields(input, |key, i| {
        let choices = if i.peek(syn::token::Bracket) {
            let values;
            bracketed!(values in i);
            comma_list(&values, Key::read)?
        } else {
            vec![Key::read(i)?]
        };
        Ok((key, choices))
    })
}
#[derive(Default)]
pub struct Body {
    pub base: Option<Expr>,
    pub config: Option<Expr>,
    pub slots: Option<Vec<(Ident, Expr)>>,
    pub axes: Vec<Axis>,
    pub defaults: Vec<(Ident, Key)>,
    pub parents: Vec<Path>,
    pub compounds: Vec<Rule>,
    pub compound_slots: Vec<Rule>,
}
impl Parse for Body {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut body = Body::default();
        fields(input, |field, i| {
            match field.to_string().as_str() {
                "base" => body.base = Some(i.parse()?),
                "config" => body.config = Some(i.parse()?),
                "slots" => body.slots = Some(fields(i, |k, i| Ok((k, i.parse()?)))?),
                "variants" => {
                    body.axes = fields(i, |name, i| {
                        let choices;
                        braced!(choices in i);
                        let mut names = HashSet::new();
                        let mut wires = HashSet::new();
                        let values = comma_list(&choices, |i| {
                            let mut key = Key::read(i)?;
                            if i.peek(Token![=]) && !i.peek(Token![=>]) {
                                if key.boolean {
                                    return Err(i.error("boolean choices use the keys true and false"));
                                }
                                i.parse::<Token![=]>()?;
                                key.wire = i.parse::<LitStr>()?.value();
                            }
                            if !names.insert(key.ident.to_string()) || !wires.insert(key.wire.clone()) {
                                return Err(syn::Error::new(key.ident.span(), "duplicate variant choice"));
                            }
                            i.parse::<Token![=>]>()?;
                            Ok((key, i.parse()?))
                        })?;
                        Ok(Axis { name, values })
                    })?
                }
                "defaults" => body.defaults = fields(i, |k, i| Ok((k, Key::read(i)?)))?,
                "extend" => {
                    if i.peek(syn::token::Bracket) {
                        let paths;
                        bracketed!(paths in i);
                        body.parents = Punctuated::<Path, Token![,]>::parse_terminated(&paths)?
                            .into_iter()
                            .collect();
                    } else {
                        body.parents.push(i.parse()?);
                    }
                    if body.parents.is_empty() {
                        return Err(i.error("expected a parent recipe"));
                    }
                }
                "compound_variants" | "compound_slots" => {
                    let is_slots = field == "compound_slots";
                    let list;
                    bracketed!(list in i);
                    let rules = comma_list(&list, |i| {
                        let when = conditions(i)?;
                        i.parse::<Token![=>]>()?;
                        let slots = if is_slots {
                            let targets;
                            bracketed!(targets in i);
                            let slots = comma_list(&targets, |t| t.parse())?;
                            i.parse::<Token![:]>()?;
                            Some(slots)
                        } else {
                            None
                        };
                        Ok(Rule {
                            when,
                            slots,
                            classes: i.parse()?,
                        })
                    })?;
                    if is_slots {
                        body.compound_slots = rules;
                    } else {
                        body.compounds = rules;
                    }
                }
                _ => return Err(syn::Error::new(field.span(), "unknown recipe field")),
            }
            Ok(())
        })?;
        Ok(body)
    }
}

pub struct Declaration {
    pub vis: Visibility,
    pub name: Ident,
    pub body: Body,
}
impl Parse for Declaration {
    fn parse(i: ParseStream) -> Result<Self> {
        Ok(Self {
            vis: i.parse()?,
            name: i.parse()?,
            body: i.parse()?,
        })
    }
}
pub fn type_name(name: &Ident) -> Result<Ident> {
    let text = name.to_string().to_upper_camel_case();
    syn::parse_str::<Ident>(&text)
        .map(|_| Ident::new(&text, name.span()))
        .map_err(|_| syn::Error::new(name.span(), "invalid Rust type name for axis"))
}
pub fn literal(s: &str, span: Span) -> LitStr {
    LitStr::new(s, span)
}
