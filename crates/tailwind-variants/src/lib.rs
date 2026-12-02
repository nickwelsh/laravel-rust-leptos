#![doc = include_str!("../README.md")]

mod classes;
mod recipe;

#[cfg(feature = "merge")]
pub mod merge;

pub use classes::*;
pub use recipe::*;
#[doc(hidden)]
pub use tailwind_variants_macros::__compose;

/// Declare a named recipe and generate its typed selection and slot methods.
///
/// Unknown choices, slot names, and misspelled setters are compile errors.
///
/// ```compile_fail
/// use tailwind_variants::tv;
/// tv! { label { variants: { tone: { Blue => "text-blue-500" } }, defaults: { tone: Bleu } } }
/// ```
///
/// ```compile_fail
/// use tailwind_variants::tv;
/// tv! { label { slots: { icon: "" }, variants: { busy: { true => { icno: "animate-spin" } } } } }
/// ```
///
/// ```compile_fail
/// use tailwind_variants::tv;
/// tv! { label { variants: { tone: { Blue => "text-blue-500" } } } }
/// label().toen(label::Tone::Blue);
/// ```
#[macro_export]
macro_rules! tv {
    ($($recipe:tt)*) => {
        $crate::__compose! { ($crate) [] $($recipe)* }
    };
}
