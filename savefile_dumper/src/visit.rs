use crate::SaveString;
use anyhow::{Context, Result, bail};
use std::fmt;

/// A leaf value as stored on disk (no stat bias or template defaults applied).
#[derive(Debug, Clone, PartialEq)]
pub enum Primitive {
    Bool(bool),
    I8(i8),
    I32(i32),
    F32(f32),
    Str(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Bool,
    I8,
    I32,
    F32,
    Str,
    Struct,
    /// Fixed-length array; its length is not stored on disk.
    Array,
    /// Length-prefixed list. Visitor edits never change its length.
    Vec,
}

/// One step of a field path such as `heroes[3].equipments[2].stat_modifiers[5]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathSegment<'a> {
    Field(&'a str),
    Index(usize),
}

impl fmt::Display for PathSegment<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PathSegment::Field(name) => write!(f, ".{name}"),
            PathSegment::Index(index) => write!(f, "[{index}]"),
        }
    }
}

/// Parses `a.b[1][2].c`; a leading `.` is allowed.
pub fn parse_path(path: &str) -> Result<Vec<PathSegment<'_>>> {
    let mut segments = Vec::new();
    let mut rest = path.strip_prefix('.').unwrap_or(path);
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('[') {
            let end = after
                .find(']')
                .with_context(|| format!("unclosed '[' in path {path:?}"))?;
            let index = after[..end]
                .parse()
                .with_context(|| format!("invalid index {:?} in path {path:?}", &after[..end]))?;
            segments.push(PathSegment::Index(index));
            rest = &after[end + 1..];
        } else {
            let field = rest.strip_prefix('.').unwrap_or(rest);
            let end = field.find(['.', '[']).unwrap_or(field.len());
            if end == 0 {
                bail!("empty field name in path {path:?}");
            }
            segments.push(PathSegment::Field(&field[..end]));
            rest = &field[end..];
        }
    }
    if segments.is_empty() {
        bail!("empty field path");
    }
    Ok(segments)
}

/// Generic, path-addressed access to every field of a save, for raw editing.
/// Derived with `#[derive(SaveFileVisit)]` for structs.
pub trait SaveFileVisit {
    fn kind(&self) -> FieldKind;

    /// The leaf value, or `None` for structs, arrays and lists.
    fn primitive(&self) -> Option<Primitive> {
        None
    }

    fn set_primitive(&mut self, value: Primitive) -> Result<()> {
        bail!("cannot assign {value:?} to a {:?}", self.kind())
    }

    fn child(&self, _segment: PathSegment<'_>) -> Option<&dyn SaveFileVisit> {
        None
    }

    fn child_mut(&mut self, _segment: PathSegment<'_>) -> Option<&mut dyn SaveFileVisit> {
        None
    }

    /// Direct children in on-disk order.
    fn children(&self) -> Vec<(PathSegment<'static>, &dyn SaveFileVisit)> {
        Vec::new()
    }

    fn at(&self, path: &str) -> Result<&dyn SaveFileVisit> {
        let segments = parse_path(path)?;
        let missing = |segment: &PathSegment| format!("no field {segment} in path {path:?}");
        let mut node = self
            .child(segments[0])
            .with_context(|| missing(&segments[0]))?;
        for segment in &segments[1..] {
            node = node.child(*segment).with_context(|| missing(segment))?;
        }
        Ok(node)
    }

    fn at_mut(&mut self, path: &str) -> Result<&mut dyn SaveFileVisit> {
        let segments = parse_path(path)?;
        let missing = |segment: &PathSegment| format!("no field {segment} in path {path:?}");
        let mut node = self
            .child_mut(segments[0])
            .with_context(|| missing(&segments[0]))?;
        for segment in &segments[1..] {
            node = node.child_mut(*segment).with_context(|| missing(segment))?;
        }
        Ok(node)
    }

    fn get(&self, path: &str) -> Result<Primitive> {
        let node = self.at(path)?;
        node.primitive()
            .with_context(|| format!("{path:?} is a {:?}, not a value", node.kind()))
    }

    /// Changes one leaf; every other field, including original string bytes,
    /// is left untouched.
    fn set(&mut self, path: &str, value: Primitive) -> Result<()> {
        self.at_mut(path)?
            .set_primitive(value)
            .with_context(|| format!("failed to set {path:?}"))
    }

    /// Calls `f` with the path and node of every descendant, depth first in
    /// on-disk order. Paths are relative to `self` and accepted by [`Self::get`].
    fn walk(&self, f: &mut dyn FnMut(&str, &dyn SaveFileVisit)) {
        fn recurse(
            children: Vec<(PathSegment<'static>, &dyn SaveFileVisit)>,
            prefix: &mut String,
            f: &mut dyn FnMut(&str, &dyn SaveFileVisit),
        ) {
            for (segment, child) in children {
                let len = prefix.len();
                match segment {
                    PathSegment::Field(name) if prefix.is_empty() => prefix.push_str(name),
                    _ => prefix.push_str(&segment.to_string()),
                }
                f(prefix, child);
                recurse(child.children(), prefix, f);
                prefix.truncate(len);
            }
        }
        recurse(self.children(), &mut String::new(), f);
    }
}

macro_rules! impl_visit_primitive {
    ($($ty:ty => $variant:ident),*) => {$(
        impl SaveFileVisit for $ty {
            fn kind(&self) -> FieldKind {
                FieldKind::$variant
            }

            fn primitive(&self) -> Option<Primitive> {
                Some(Primitive::$variant(*self))
            }

            fn set_primitive(&mut self, value: Primitive) -> Result<()> {
                match value {
                    Primitive::$variant(v) => {
                        *self = v;
                        Ok(())
                    }
                    other => bail!("expected {:?}, got {other:?}", FieldKind::$variant),
                }
            }
        }
    )*};
}

impl_visit_primitive!(bool => Bool, i8 => I8, i32 => I32, f32 => F32);

impl SaveFileVisit for SaveString {
    fn kind(&self) -> FieldKind {
        FieldKind::Str
    }

    fn primitive(&self) -> Option<Primitive> {
        Some(Primitive::Str(self.as_str().to_owned()))
    }

    fn set_primitive(&mut self, value: Primitive) -> Result<()> {
        match value {
            Primitive::Str(text) => self.set(text),
            other => bail!("expected {:?}, got {other:?}", FieldKind::Str),
        }
    }
}

fn list_children<T: SaveFileVisit>(items: &[T]) -> Vec<(PathSegment<'static>, &dyn SaveFileVisit)> {
    items
        .iter()
        .enumerate()
        .map(|(i, item)| (PathSegment::Index(i), item as &dyn SaveFileVisit))
        .collect()
}

macro_rules! impl_visit_list {
    ($kind:ident, [$($generics:tt)*], $ty:ty) => {
        impl<$($generics)*> SaveFileVisit for $ty {
            fn kind(&self) -> FieldKind {
                FieldKind::$kind
            }

            fn child(&self, segment: PathSegment<'_>) -> Option<&dyn SaveFileVisit> {
                match segment {
                    PathSegment::Index(i) => self.as_slice().get(i).map(|item| item as &dyn SaveFileVisit),
                    PathSegment::Field(_) => None,
                }
            }

            fn child_mut(&mut self, segment: PathSegment<'_>) -> Option<&mut dyn SaveFileVisit> {
                match segment {
                    PathSegment::Index(i) => {
                        self.as_mut_slice().get_mut(i).map(|item| item as &mut dyn SaveFileVisit)
                    }
                    PathSegment::Field(_) => None,
                }
            }

            fn children(&self) -> Vec<(PathSegment<'static>, &dyn SaveFileVisit)> {
                list_children(self)
            }
        }
    };
}

impl_visit_list!(Array, [T: SaveFileVisit, const N: usize], [T; N]);
impl_visit_list!(Vec, [T: SaveFileVisit], Vec<T>);
