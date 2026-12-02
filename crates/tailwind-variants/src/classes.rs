use std::sync::Arc;

/// Nested class lists, conditional class dictionaries, and scalar values.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ClassValue {
    #[default]
    Empty,
    Text(String),
    Number(String),
    List(Vec<ClassValue>),
    Conditional(Vec<(String, bool)>),
}

impl From<String> for ClassValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}
impl From<&str> for ClassValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}
impl From<&String> for ClassValue {
    fn from(value: &String) -> Self {
        Self::Text(value.clone())
    }
}
impl<T: Clone + Into<ClassValue>> From<&[T]> for ClassValue {
    fn from(values: &[T]) -> Self {
        Self::List(values.iter().cloned().map(Into::into).collect())
    }
}
impl<T: Into<ClassValue>, const N: usize> From<[T; N]> for ClassValue {
    fn from(values: [T; N]) -> Self {
        Self::List(values.into_iter().map(Into::into).collect())
    }
}
impl<T: Into<ClassValue>> From<Vec<T>> for ClassValue {
    fn from(values: Vec<T>) -> Self {
        Self::List(values.into_iter().map(Into::into).collect())
    }
}
impl<T: Into<ClassValue>> From<Option<T>> for ClassValue {
    fn from(value: Option<T>) -> Self {
        value.map(Into::into).unwrap_or_default()
    }
}
impl From<bool> for ClassValue {
    fn from(_: bool) -> Self {
        Self::Empty
    }
}

macro_rules! numeric {
    ($($ty:ty),*) => {$(impl From<$ty> for ClassValue {
        fn from(value: $ty) -> Self { Self::Number(value.to_string()) }
    })*};
}
numeric!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
impl From<f64> for ClassValue {
    fn from(value: f64) -> Self {
        if value.is_nan() {
            Self::Empty
        } else if value == 0.0 {
            Self::Number("0".into())
        } else if value.is_infinite() {
            Self::Number(
                if value.is_sign_positive() {
                    "Infinity"
                } else {
                    "-Infinity"
                }
                .into(),
            )
        } else {
            Self::Number(value.to_string())
        }
    }
}
impl From<f32> for ClassValue {
    fn from(value: f32) -> Self {
        Self::from(f64::from(value))
    }
}

impl ClassValue {
    pub fn conditional<K: Into<String>>(pairs: impl IntoIterator<Item = (K, bool)>) -> Self {
        Self::Conditional(pairs.into_iter().map(|(name, on)| (name.into(), on)).collect())
    }

    fn collect<'a>(&'a self, parts: &mut Vec<&'a str>, zero: bool, dictionaries: bool) {
        match self {
            Self::Empty => {}
            Self::Text(s) if !s.is_empty() => parts.push(s),
            Self::Number(s) if dictionaries && (zero || s != "0") => parts.push(s),
            Self::List(xs) => xs.iter().for_each(|x| x.collect(parts, zero, dictionaries)),
            Self::Conditional(xs) if dictionaries => parts.extend(
                xs.iter()
                    .filter(|(_, on)| *on)
                    .map(|(s, _)| s.as_str())
                    .filter(|s| !s.is_empty()),
            ),
            _ => {}
        }
    }
}

pub(crate) fn normalize(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Join class inputs, normalize whitespace, and keep numeric zero.
pub fn cx(value: impl Into<ClassValue>) -> String {
    let value = value.into();
    let mut parts = Vec::new();
    value.collect(&mut parts, true, true);
    normalize(&parts.join(" "))
}

/// Join class inputs with clsx truthiness.
pub fn clsx(value: impl Into<ClassValue>) -> String {
    let value = value.into();
    let mut parts = Vec::new();
    value.collect(&mut parts, false, true);
    parts.join(" ")
}

/// Join strings and nested lists without conflict resolution.
pub fn tw_join(value: impl Into<ClassValue>) -> String {
    let value = value.into();
    let mut parts = Vec::new();
    value.collect(&mut parts, false, false);
    parts.join(" ")
}

/// Select the merge behavior of a recipe or a standalone class helper.
#[derive(Clone, Default)]
pub enum Config {
    #[default]
    Default,
    Join,
    Custom(Arc<dyn Fn(&str) -> String + Send + Sync>),
}
impl Config {
    pub fn custom(f: impl Fn(&str) -> String + Send + Sync + 'static) -> Self {
        Self::Custom(Arc::new(f))
    }

    pub fn merge(&self, classes: &str) -> String {
        match self {
            Self::Join => normalize(classes),
            Self::Custom(f) => {
                if classes.is_empty() || (!cfg!(feature = "merge") && !classes.contains(' ')) {
                    classes.to_owned()
                } else {
                    f(classes)
                }
            }
            #[cfg(feature = "merge")]
            Self::Default => crate::merge::default_merger().merge(classes),
            #[cfg(not(feature = "merge"))]
            Self::Default => normalize(classes),
        }
    }

    pub fn cn(&self, value: impl Into<ClassValue>) -> String {
        let value = value.into();
        if matches!(self, Self::Join) || (!cfg!(feature = "merge") && matches!(self, Self::Default)) {
            return cx(value);
        }
        if matches!(self, Self::Custom(_)) {
            return self.merge(&cx(value));
        }
        match value {
            ClassValue::Number(n) => self.merge(&n),
            _ => self.merge(&clsx(value)),
        }
    }
}
pub fn cn(value: impl Into<ClassValue>) -> String {
    Config::Default.cn(value)
}

pub fn tw_merge(value: impl Into<ClassValue>) -> String {
    Config::Default.merge(&tw_join(value))
}

/// Join a heterogeneous argument list with `cx` semantics.
#[macro_export]
macro_rules! cx {
    ($($value:expr),* $(,)?) => { $crate::cx($crate::ClassValue::List(vec![$($crate::ClassValue::from($value)),*])) };
}
/// Join and merge a heterogeneous argument list.
#[macro_export]
macro_rules! cn {
    ($single:expr $(,)?) => { $crate::cn($single) };
    ($($value:expr),* $(,)?) => { $crate::cn($crate::ClassValue::List(vec![$($crate::ClassValue::from($value)),*])) };
}
