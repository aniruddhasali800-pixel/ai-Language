#![allow(dead_code)]

use miette::SourceSpan;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub fn to_source_span(self) -> SourceSpan {
        let len = self.end.saturating_sub(self.start).max(1);
        (self.start, len).into()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeRef {
    Text,
    Color,
    Length,
    Number,
    Bool,
    Json,
    Unknown(String),
}

impl TypeRef {
    pub fn from_name(name: &str) -> Self {
        match name {
            "Text" => Self::Text,
            "Color" => Self::Color,
            "Length" => Self::Length,
            "Number" => Self::Number,
            "Bool" => Self::Bool,
            "Json" => Self::Json,
            other => Self::Unknown(other.to_string()),
        }
    }

    pub fn display_name(&self) -> &str {
        match self {
            Self::Text => "Text",
            Self::Color => "Color",
            Self::Length => "Length",
            Self::Number => "Number",
            Self::Bool => "Bool",
            Self::Json => "Json",
            Self::Unknown(s) => s.as_str(),
        }
    }

    /// Color and Length are string-like value types compatible with Text interpolation.
    pub fn is_string_like(&self) -> bool {
        matches!(self, Self::Text | Self::Color | Self::Length)
    }

    pub fn is_compatible_with(&self, expected: &TypeRef) -> bool {
        if self == expected {
            return true;
        }
        // String literals are parsed as Text and may satisfy Color or Length.
        matches!(
            (self, expected),
            (Self::Text, Self::Color | Self::Length) | (Self::Color | Self::Length, Self::Text)
        )
    }
}

#[derive(Debug, Clone)]
pub struct Program {
    pub imports: Vec<ImportDecl>,
    pub functions: Vec<FunctionDecl>,
    pub components: Vec<ComponentDecl>,
    pub pages: Vec<PageDecl>,
    pub apis: Vec<ApiDecl>,
}

#[derive(Debug, Clone)]
pub struct ImportDecl {
    pub name: String,
    pub name_span: Span,
    pub path: String,
    pub path_span: Span,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub name_span: Span,
    pub ty: TypeRef,
    pub type_span: Span,
    pub default: Option<Expr>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct FunctionDecl {
    pub name: String,
    pub name_span: Span,
    pub params: Vec<Param>,
    pub return_type: Option<(TypeRef, Span)>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ComponentDecl {
    pub name: String,
    pub name_span: Span,
    pub params: Vec<Param>,
    pub loads: Vec<LoadStmt>,
    pub lets: Vec<LetStmt>,
    pub body: Vec<UiNode>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct PageDecl {
    pub name: String,
    pub name_span: Span,
    pub route: Option<String>,
    pub title: Option<Expr>,
    pub props: Vec<PropAttr>,
    pub loads: Vec<LoadStmt>,
    pub lets: Vec<LetStmt>,
    pub body: Vec<UiNode>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Patch,
}

impl HttpMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Patch => "PATCH",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ApiDecl {
    pub method: HttpMethod,
    pub path: String,
    pub path_span: Span,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct LoadStmt {
    pub name: String,
    pub name_span: Span,
    pub path: String,
    pub path_span: Span,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct LetStmt {
    pub name: String,
    pub name_span: Span,
    pub ty: Option<(TypeRef, Span)>,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let(LetStmt),
    Return { value: Expr, span: Span },
    ReturnJson { fields: Vec<ObjectField>, span: Span },
}

#[derive(Debug, Clone)]
pub struct ObjectField {
    pub key: String,
    pub key_span: Span,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum UiNode {
    Element(ElementNode),
    Expr(Expr),
    Text { value: String, span: Span },
}

#[derive(Debug, Clone)]
pub struct ElementNode {
    pub tag: String,
    pub tag_span: Span,
    pub props: Vec<PropAttr>,
    pub children: Vec<UiNode>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct PropAttr {
    pub name: String,
    pub name_span: Span,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum StringPart {
    Literal(String),
    Interp(Expr),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Eq,
    Neq,
}

#[derive(Debug, Clone)]
pub enum Expr {
    String {
        parts: Vec<StringPart>,
        span: Span,
    },
    Number {
        raw: String,
        span: Span,
    },
    Bool {
        value: bool,
        span: Span,
    },
    Ident {
        name: String,
        span: Span,
    },
    Member {
        object: Box<Expr>,
        field: String,
        span: Span,
    },
    Call {
        callee: String,
        callee_span: Span,
        args: Vec<Expr>,
        span: Span,
    },
    Reload {
        target: String,
        target_span: Span,
        span: Span,
    },
    Binary {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
        span: Span,
    },
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Self::String { span, .. }
            | Self::Number { span, .. }
            | Self::Bool { span, .. }
            | Self::Ident { span, .. }
            | Self::Member { span, .. }
            | Self::Call { span, .. }
            | Self::Reload { span, .. }
            | Self::Binary { span, .. } => *span,
        }
    }
}
