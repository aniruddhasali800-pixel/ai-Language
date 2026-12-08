use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
pub enum OneError {
    #[error("Failed to read source file '{path}': {message}")]
    IoError { path: String, message: String },

    #[error("Syntax error in One source")]
    #[diagnostic(code(one::syntax))]
    SyntaxError {
        #[source_code]
        src: NamedSource<String>,
        #[label("{message}")]
        span: SourceSpan,
        message: String,
    },

    #[error("Mismatched closing tag: expected '</{expected}>', found '</{found}>'")]
    #[diagnostic(
        code(one::mismatched_tag),
        help("Change '</{found}>' to '</{expected}>' to match the opening tag.")
    )]
    MismatchedClosingTag {
        #[source_code]
        src: NamedSource<String>,
        #[label("opening '<{expected}>' starts here")]
        open_span: SourceSpan,
        #[label("found '</{found}>' here")]
        close_span: SourceSpan,
        expected: String,
        found: String,
    },

    #[error("Unresolved import '{import_path}'")]
    #[diagnostic(
        code(one::unresolved_import),
        help("Make sure the imported '.one' file exists relative to the importing file.")
    )]
    UnresolvedImport {
        #[source_code]
        src: NamedSource<String>,
        #[label("cannot find '{resolved_path}'")]
        span: SourceSpan,
        import_path: String,
        resolved_path: String,
    },

    #[error("Circular import detected for '{path}'")]
    #[diagnostic(code(one::circular_import))]
    CircularImport {
        #[source_code]
        src: NamedSource<String>,
        #[label("import cycle encountered here")]
        span: SourceSpan,
        path: String,
    },

    #[error("Imported file '{path}' does not declare component '{component_name}'")]
    #[diagnostic(code(one::missing_imported_component))]
    MissingImportedComponent {
        #[source_code]
        src: NamedSource<String>,
        #[label("'{component_name}' is not exported by '{path}'")]
        span: SourceSpan,
        component_name: String,
        path: String,
    },

    #[error("Duplicate {kind} '{name}'")]
    #[diagnostic(code(one::duplicate_declaration))]
    DuplicateDeclaration {
        #[source_code]
        src: NamedSource<String>,
        #[label("'{name}' is declared more than once")]
        span: SourceSpan,
        kind: &'static str,
        name: String,
    },

    #[error("Unknown type '{name}'")]
    #[diagnostic(
        code(one::unknown_type),
        help("Supported types are: Text, Color, Length, Number, Bool, Json.")
    )]
    UnknownType {
        #[source_code]
        src: NamedSource<String>,
        #[label("not a recognized type")]
        span: SourceSpan,
        name: String,
    },

    #[error("Unknown tag '<{tag}>'")]
    #[diagnostic(
        code(one::unknown_tag),
        help("Use a built-in tag (Box, Heading, Text, Button) or import a component.")
    )]
    UnknownTag {
        #[source_code]
        src: NamedSource<String>,
        #[label("'{tag}' is neither a built-in tag nor an imported component")]
        span: SourceSpan,
        tag: String,
    },

    #[error("Invalid property '{prop}' on '<{tag}>'")]
    #[diagnostic(code(one::invalid_property), help("{hint}"))]
    InvalidProperty {
        #[source_code]
        src: NamedSource<String>,
        #[label("unexpected property '{prop}'")]
        span: SourceSpan,
        tag: String,
        prop: String,
        hint: String,
    },

    #[error("Missing required property '{prop}' on '<{tag}>'")]
    #[diagnostic(code(one::missing_property))]
    MissingRequiredProperty {
        #[source_code]
        src: NamedSource<String>,
        #[label("provide '{prop}=...' on '<{tag}>'")]
        span: SourceSpan,
        tag: String,
        prop: String,
    },

    #[error("Undefined identifier '{name}'")]
    #[diagnostic(code(one::undefined_identifier))]
    UndefinedIdentifier {
        #[source_code]
        src: NamedSource<String>,
        #[label("'{name}' is not defined in this scope")]
        span: SourceSpan,
        name: String,
    },

    #[error("Undefined function '{name}'")]
    #[diagnostic(code(one::undefined_function))]
    UndefinedFunction {
        #[source_code]
        src: NamedSource<String>,
        #[label("no function named '{name}'")]
        span: SourceSpan,
        name: String,
    },

    #[error("Wrong number of arguments for '{name}': expected {expected}, got {found}")]
    #[diagnostic(code(one::arity_mismatch))]
    ArityMismatch {
        #[source_code]
        src: NamedSource<String>,
        #[label("expected {expected} argument(s), found {found}")]
        span: SourceSpan,
        name: String,
        expected: usize,
        found: usize,
    },

    #[error("Type mismatch: expected {expected}, found {found}")]
    #[diagnostic(code(one::type_mismatch))]
    TypeMismatch {
        #[source_code]
        src: NamedSource<String>,
        #[label("expected {expected}, got {found}")]
        span: SourceSpan,
        expected: String,
        found: String,
    },

    #[error("Invalid API route path '{path}'")]
    #[diagnostic(
        code(one::invalid_api_path),
        help("API paths must start with '/' (for example, \"/api/greeting\").")
    )]
    InvalidApiPath {
        #[source_code]
        src: NamedSource<String>,
        #[label("invalid route path")]
        span: SourceSpan,
        path: String,
    },

    #[error("Invalid reload target '{target}'")]
    #[diagnostic(
        code(one::invalid_reload),
        help("Declare a data binding first with: load {target} from \"/api/...\"")
    )]
    InvalidReload {
        #[source_code]
        src: NamedSource<String>,
        #[label("'{target}' is not a declared 'load' binding")]
        span: SourceSpan,
        target: String,
    },

    #[error("'{name}' is only valid inside a component body")]
    #[diagnostic(code(one::invalid_children_usage))]
    InvalidChildrenUsage {
        #[source_code]
        src: NamedSource<String>,
        #[label("'children' cannot be used here")]
        span: SourceSpan,
        name: String,
    },
}

pub fn make_named_source(file_name: &str, source: &str) -> NamedSource<String> {
    NamedSource::new(file_name, source.to_string())
}
