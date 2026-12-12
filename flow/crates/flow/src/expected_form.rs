//! The refusal of an invalid Flow Input, with the Ethos form expected at the
//! place the codec refused it. The codec's error names a place, a path of child
//! indices from the root with a variant's body at index 1, and never a type;
//! the declarations are `signal_flow::ETHOS` and `flow_ethos::ETHOS`. The path
//! is walked along the input text and the declarations together, and the
//! declaration reached is printed as Ethos text. Read only when a refusal is
//! made, with the Protos reader this crate already holds.

use datom_codec::{Error, ErrorLayer, Integer, ProtosExtenting};
use protos::{BoundedProtosizable, Enclosure, Protos, ReaderBudget, Textualizable};
use std::collections::HashMap;

/// A type as an Ethos declaration or reference states it.
struct Shape {
    /// The declaration as Ethos text, where this shape is one.
    text: Option<String>,
    form: Form,
}

enum Form {
    /// A reference by name, with the types it is given: `Option<Target>`.
    Named(String, Vec<Shape>),
    Vector(Box<Shape>),
    Struct(Vec<Shape>),
    Enum(Vec<Variant>),
    Opaque,
}

struct Variant {
    name: String,
    body: Option<Shape>,
}

/// A node of an enclosure with the angled enclosures that follow it: one
/// element of a declaration.
struct Group<'a> {
    node: &'a Protos,
    angled: Vec<&'a Protos>,
}

trait Grouping {
    fn groups(&self) -> Vec<Group<'_>>;
}

impl Grouping for [Protos] {
    fn groups(&self) -> Vec<Group<'_>> {
        let mut groups: Vec<Group<'_>> = Vec::new();
        for child in self {
            let angled = matches!(
                child,
                Protos::Enclosed {
                    enclosure: Enclosure::Angled,
                    ..
                }
            );
            match groups.last_mut() {
                Some(group) if angled => group.angled.push(child),
                _ => groups.push(Group {
                    node: child,
                    angled: Vec::new(),
                }),
            }
        }
        groups
    }
}

trait Children {
    fn children(&self) -> &[Protos];
}

impl Children for Protos {
    fn children(&self) -> &[Protos] {
        match self {
            Protos::Enclosed { children, .. } => children,
            _ => &[],
        }
    }
}

trait ShapesDeclaration {
    fn text(&self) -> String;
    /// The shape of what is written here, as a position or a reference.
    fn shape(&self) -> Shape;
    fn variant(&self) -> Variant;
}

impl ShapesDeclaration for Group<'_> {
    fn text(&self) -> String {
        let mut text = self.node.textualize();
        for angled in &self.angled {
            text.push_str(&angled.textualize());
        }
        text
    }

    fn shape(&self) -> Shape {
        let form = match self.node {
            Protos::Bare { text, .. } => Form::Named(
                text.clone(),
                self.angled
                    .iter()
                    .flat_map(|angled| angled.children().groups())
                    .map(|group| group.shape())
                    .collect(),
            ),
            Protos::Enclosed {
                enclosure: Enclosure::WhiteBracketed,
                children,
                ..
            } => match children.groups().as_slice() {
                [element] => Form::Vector(Box::new(element.shape())),
                _ => Form::Opaque,
            },
            Protos::Enclosed {
                enclosure: Enclosure::Braced,
                children,
                ..
            } => Form::Struct(children.groups().iter().map(Group::shape).collect()),
            Protos::Enclosed {
                enclosure: Enclosure::Bracketed,
                children,
                ..
            } => Form::Enum(children.groups().iter().map(Group::variant).collect()),
            Protos::Headed { body, .. } => {
                return Shape {
                    text: Some(self.text()),
                    form: Group {
                        node: body,
                        angled: self.angled.clone(),
                    }
                    .shape()
                    .form,
                };
            }
            _ => Form::Opaque,
        };
        Shape { text: None, form }
    }

    fn variant(&self) -> Variant {
        match self.node {
            Protos::Headed { head, body, .. } => {
                let body = Group {
                    node: body,
                    angled: self.angled.clone(),
                }
                .shape();
                let inline = matches!(body.form, Form::Struct(_) | Form::Enum(_));
                Variant {
                    name: head.0.clone(),
                    body: Some(Shape {
                        text: inline.then(|| self.text()),
                        form: body.form,
                    }),
                }
            }
            Protos::Bare { text, .. } => Variant {
                name: text.clone(),
                body: None,
            },
            _ => Variant {
                name: String::new(),
                body: None,
            },
        }
    }
}

/// The types Flow Input is declared from, and the `Input` enum they start at.
pub struct Declarations {
    input: Shape,
    table: HashMap<String, Shape>,
}

pub trait ReadsFlowDeclarations: Sized {
    /// The declarations of signal-flow and the library it imports from.
    fn of_flow() -> Option<Self>;
    /// The declaration of the type expected at the place the error names, the
    /// deepest one the walk reached where a step does not resolve.
    fn expected(&self, text: &str, error: &Error) -> Option<String>;
}

trait WalksFlowDeclarations {
    /// The sections of a file, after its head, read as the children of one brace.
    fn sections(source: &str) -> Option<Vec<Protos>>;
    fn reach(&self, shape: &Shape, node: &Protos, path: &[Integer], deepest: &str) -> String;
}

impl ReadsFlowDeclarations for Declarations {
    fn of_flow() -> Option<Self> {
        let signal = Self::sections(signal_flow::ETHOS)?;
        let library = Self::sections(flow_ethos::ETHOS)?;
        let (inputs, types) = (signal.get(2)?, signal.get(4)?);
        let name = std::any::type_name::<signal_flow::Input>()
            .rsplit("::")
            .next()?;
        let input = Shape {
            text: Some(format!("{name}.{}", inputs.textualize())),
            form: Form::Enum(
                inputs
                    .children()
                    .groups()
                    .iter()
                    .map(Group::variant)
                    .collect(),
            ),
        };
        let mut table = HashMap::new();
        for section in [types, library.get(2)?] {
            for group in section.children().groups() {
                if let Protos::Headed { head, .. } = group.node {
                    table.entry(head.0.clone()).or_insert_with(|| group.shape());
                }
            }
        }
        Some(Self { input, table })
    }

    fn expected(&self, text: &str, error: &Error) -> Option<String> {
        if error.layer == ErrorLayer::Protos {
            return None;
        }
        let mut budget = ReaderBudget::try_from(65_536).ok()?;
        let input = text.protosize_with(&mut budget).ok()?;
        let root = self.input.text.as_deref()?;
        Some(
            self.reach(&self.input, &input, &error.path, root)
                .trim()
                .to_owned(),
        )
    }
}

impl WalksFlowDeclarations for Declarations {
    fn sections(source: &str) -> Option<Vec<Protos>> {
        let mut budget = ReaderBudget::try_from(1_048_576).ok()?;
        let whole = format!("{{ {source}\n}}")
            .protosize_with(&mut budget)
            .ok()?;
        Some(whole.children().to_vec())
    }

    fn reach(&self, shape: &Shape, node: &Protos, path: &[Integer], deepest: &str) -> String {
        if let Form::Named(name, _) = &shape.form
            && let Some(declared) = self.table.get(name)
        {
            return self.reach(declared, node, path, deepest);
        }
        let deepest = shape.text.as_deref().unwrap_or(deepest);
        let Some((&index, rest)) = path.split_first() else {
            return deepest.to_owned();
        };
        let Some(child) = node.at(&[index]) else {
            return deepest.to_owned();
        };
        let Ok(position) = usize::try_from(index) else {
            return deepest.to_owned();
        };
        let next = match &shape.form {
            // A generic with one argument, `Option<Target>`: its body, or each element.
            Form::Named(_, arguments) => match arguments.as_slice() {
                [argument] => Some(argument),
                _ => None,
            },
            Form::Vector(element) => Some(element.as_ref()),
            Form::Struct(positions) => positions.get(position),
            Form::Enum(variants) => match node {
                Protos::Headed { head, .. } => variants
                    .iter()
                    .find(|variant| variant.name == head.0)
                    .and_then(|variant| variant.body.as_ref()),
                _ => None,
            },
            Form::Opaque => None,
        };
        match next {
            Some(next) => self.reach(next, child, rest, deepest),
            None => deepest.to_owned(),
        }
    }
}

/// An error of the codec made into the refusal the CLI prints.
pub trait Refusable {
    fn refusal(&self, text: &str) -> String;
}

impl Refusable for Error {
    fn refusal(&self, text: &str) -> String {
        let expected = Declarations::of_flow()
            .and_then(|declarations| declarations.expected(text, self))
            .map(|form| format!("\nexpected {form}"))
            .unwrap_or_default();
        format!("invalid Flow Input: {self:?}{expected}")
    }
}
