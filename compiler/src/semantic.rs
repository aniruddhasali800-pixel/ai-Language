use crate::ast::*;
use crate::error::{make_named_source, OneError};
use crate::parser::parse_program;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const BUILTIN_TAGS: &[&str] = &[
    "Box", "Heading", "Text", "Button", "Nav", "Link", "Shop", "BlogFeed",
];
const SHOP_PROPS: &[&str] = &[
    "productsApi",
    "cartApi",
    "checkoutApi",
    "accent",
    "initialCategory",
    "mode",
];
const BLOG_PROPS: &[&str] = &["api", "accent"];
const STYLE_PROPS: &[&str] = &[
    "border",
    "color",
    "background",
    "padding",
    "margin",
    "width",
    "height",
    "radius",
];

#[derive(Debug, Clone)]
pub struct LoadedModule {
    pub canonical_path: PathBuf,
    pub display_path: String,
    pub source: String,
    pub program: Program,
}

#[derive(Debug, Clone)]
pub struct CheckedProject {
    pub entry_path: PathBuf,
    /// Modules in topological order (imported dependencies before dependents).
    pub modules: Vec<LoadedModule>,
}

pub fn load_and_check(entry_file: &Path) -> Result<CheckedProject, OneError> {
    let canonical_entry = fs::canonicalize(entry_file).map_err(|e| OneError::IoError {
        path: entry_file.display().to_string(),
        message: e.to_string(),
    })?;

    let mut visited = HashMap::<PathBuf, LoadedModule>::new();
    let mut active_stack = Vec::<PathBuf>::new();
    let mut ordered = Vec::<PathBuf>::new();

    load_recursive(
        &canonical_entry,
        entry_file,
        &mut visited,
        &mut active_stack,
        &mut ordered,
    )?;

    // Check every module in topological order.
    for mod_path in &ordered {
        let module = visited.get(mod_path).expect("module exists");
        check_module(module, &visited)?;
    }

    let modules = ordered
        .into_iter()
        .map(|p| visited.remove(&p).expect("module exists"))
        .collect();

    Ok(CheckedProject {
        entry_path: canonical_entry,
        modules,
    })
}

fn load_recursive(
    canonical_path: &PathBuf,
    display_path: &Path,
    visited: &mut HashMap<PathBuf, LoadedModule>,
    active_stack: &mut Vec<PathBuf>,
    ordered: &mut Vec<PathBuf>,
) -> Result<(), OneError> {
    if visited.contains_key(canonical_path) {
        return Ok(());
    }
    active_stack.push(canonical_path.clone());

    let display_str = display_path.display().to_string();
    let source = fs::read_to_string(canonical_path).map_err(|e| OneError::IoError {
        path: display_str.clone(),
        message: e.to_string(),
    })?;

    let program = parse_program(&display_str, &source)?;
    let base_dir = canonical_path.parent().unwrap_or_else(|| Path::new("."));

    for imp in &program.imports {
        let target = resolve_import_path(base_dir, &imp.path);
        let canonical_target = fs::canonicalize(&target).map_err(|_| OneError::UnresolvedImport {
            src: make_named_source(&display_str, &source),
            span: imp.path_span.to_source_span(),
            import_path: imp.path.clone(),
            resolved_path: target.display().to_string(),
        })?;

        if active_stack.contains(&canonical_target) {
            return Err(OneError::CircularImport {
                src: make_named_source(&display_str, &source),
                span: imp.path_span.to_source_span(),
                path: imp.path.clone(),
            });
        }

        load_recursive(
            &canonical_target,
            &target,
            visited,
            active_stack,
            ordered,
        )?;

        let imported_mod = visited
            .get(&canonical_target)
            .expect("imported module loaded");
        if !imported_mod
            .program
            .components
            .iter()
            .any(|c| c.name == imp.name)
        {
            return Err(OneError::MissingImportedComponent {
                src: make_named_source(&display_str, &source),
                span: imp.name_span.to_source_span(),
                component_name: imp.name.clone(),
                path: imp.path.clone(),
            });
        }
    }

    active_stack.pop();
    visited.insert(
        canonical_path.clone(),
        LoadedModule {
            canonical_path: canonical_path.clone(),
            display_path: display_str,
            source,
            program,
        },
    );
    ordered.push(canonical_path.clone());
    Ok(())
}

pub fn resolve_import_path(base_dir: &Path, import_path: &str) -> PathBuf {
    let joined = base_dir.join(import_path);
    if joined.extension().is_none() {
        let one_path = joined.with_extension("one");
        if one_path.exists() {
            return one_path;
        }
        let si_path = joined.with_extension("si");
        if si_path.exists() {
            return si_path;
        }
        return one_path;
    }
    joined
}

fn check_module(
    module: &LoadedModule,
    all_modules: &HashMap<PathBuf, LoadedModule>,
) -> Result<(), OneError> {
    let file = &module.display_path;
    let src = &module.source;
    let prog = &module.program;
    let base_dir = module
        .canonical_path
        .parent()
        .unwrap_or_else(|| Path::new("."));

    // 1. Collect imported components & check duplicate import names.
    let mut imported_components = HashMap::<String, &ComponentDecl>::new();
    for imp in &prog.imports {
        if imported_components.contains_key(&imp.name) {
            return Err(OneError::DuplicateDeclaration {
                src: make_named_source(file, src),
                span: imp.name_span.to_source_span(),
                kind: "import",
                name: imp.name.clone(),
            });
        }
        let target = fs::canonicalize(resolve_import_path(base_dir, &imp.path)).unwrap();
        let target_mod = &all_modules[&target];
        let comp = target_mod
            .program
            .components
            .iter()
            .find(|c| c.name == imp.name)
            .expect("verified during loading");
        imported_components.insert(imp.name.clone(), comp);
    }

    // 2. Collect top-level functions and check duplicates + types.
    let mut functions = HashMap::<String, &FunctionDecl>::new();
    for func in &prog.functions {
        if functions.contains_key(&func.name) {
            return Err(OneError::DuplicateDeclaration {
                src: make_named_source(file, src),
                span: func.name_span.to_source_span(),
                kind: "function",
                name: func.name.clone(),
            });
        }
        validate_params(&func.params, file, src)?;
        if let Some((ret_ty, ret_span)) = &func.return_type {
            validate_type(ret_ty, *ret_span, file, src)?;
        }
        functions.insert(func.name.clone(), func);
    }

    // 3. Collect local components and check duplicates + params.
    let mut local_components = HashMap::<String, &ComponentDecl>::new();
    for comp in &prog.components {
        if local_components.contains_key(&comp.name) || imported_components.contains_key(&comp.name)
        {
            return Err(OneError::DuplicateDeclaration {
                src: make_named_source(file, src),
                span: comp.name_span.to_source_span(),
                kind: "component",
                name: comp.name.clone(),
            });
        }
        validate_params(&comp.params, file, src)?;
        local_components.insert(comp.name.clone(), comp);
    }

    // Build combined component lookup table, falling back to built-in Border for .si pages.
    let builtin_border = builtin_border_decl();
    let mut all_components = imported_components;
    all_components.extend(local_components);
    all_components
        .entry("Border".to_string())
        .or_insert(&builtin_border);

    // 4. Check pages and duplicates.
    let mut page_names = HashSet::new();
    for page in &prog.pages {
        if !page_names.insert(page.name.as_str()) {
            return Err(OneError::DuplicateDeclaration {
                src: make_named_source(file, src),
                span: page.name_span.to_source_span(),
                kind: "page",
                name: page.name.clone(),
            });
        }
    }

    // 5. Check API routes.
    let mut api_routes = HashSet::new();
    for api in &prog.apis {
        if !api.path.starts_with('/') {
            return Err(OneError::InvalidApiPath {
                src: make_named_source(file, src),
                span: api.path_span.to_source_span(),
                path: api.path.clone(),
            });
        }
        let key = (api.method, api.path.clone());
        if !api_routes.insert(key) {
            return Err(OneError::DuplicateDeclaration {
                src: make_named_source(file, src),
                span: api.path_span.to_source_span(),
                kind: "api route",
                name: format!("{} {}", api.method.as_str(), api.path),
            });
        }
    }

    // 6. Check function bodies.
    for func in &prog.functions {
        let mut scope = Scope::new(&functions, false);
        for p in &func.params {
            scope.vars.insert(p.name.clone(), p.ty.clone());
        }
        let expected_ret = func.return_type.as_ref().map(|(t, _)| t.clone());
        check_block(&func.body, expected_ret.as_ref(), &mut scope, file, src)?;
    }

    // 7. Check component bodies.
    for comp in &prog.components {
        let mut scope = Scope::new(&functions, true);
        let mut seen_locals = HashSet::new();
        for p in &comp.params {
            seen_locals.insert(p.name.clone());
            if let Some(def) = &p.default {
                let def_ty = check_expr(def, &scope, file, src)?;
                if !def_ty.is_compatible_with(&p.ty) {
                    return Err(OneError::TypeMismatch {
                        src: make_named_source(file, src),
                        span: def.span().to_source_span(),
                        expected: p.ty.display_name().to_string(),
                        found: def_ty.display_name().to_string(),
                    });
                }
            }
            scope.vars.insert(p.name.clone(), p.ty.clone());
        }
        check_loads_and_lets(&comp.loads, &comp.lets, &mut seen_locals, &mut scope, file, src)?;
        for node in &comp.body {
            check_ui_node(node, &all_components, &scope, file, src)?;
        }
    }

    // 8. Check page bodies.
    for page in &prog.pages {
        let mut scope = Scope::new(&functions, false);
        let mut seen_locals = HashSet::new();
        if let Some(title_expr) = &page.title {
            let title_ty = check_expr(title_expr, &scope, file, src)?;
            if !title_ty.is_string_like() {
                return Err(OneError::TypeMismatch {
                    src: make_named_source(file, src),
                    span: title_expr.span().to_source_span(),
                    expected: "Text".to_string(),
                    found: title_ty.display_name().to_string(),
                });
            }
        }
        for prop in &page.props {
            if !STYLE_PROPS.contains(&prop.name.as_str()) {
                return Err(OneError::InvalidProperty {
                    src: make_named_source(file, src),
                    span: prop.name_span.to_source_span(),
                    tag: "Page".to_string(),
                    prop: prop.name.clone(),
                    hint: format!(
                        "Supported properties on '<Page>' are: title, route, {}.",
                        STYLE_PROPS.join(", ")
                    ),
                });
            }
            let val_ty = check_expr(&prop.value, &scope, file, src)?;
            if !val_ty.is_string_like() {
                return Err(OneError::TypeMismatch {
                    src: make_named_source(file, src),
                    span: prop.value.span().to_source_span(),
                    expected: "Text, Color, or Length".to_string(),
                    found: val_ty.display_name().to_string(),
                });
            }
        }
        check_loads_and_lets(&page.loads, &page.lets, &mut seen_locals, &mut scope, file, src)?;
        for node in &page.body {
            check_ui_node(node, &all_components, &scope, file, src)?;
        }
    }

    // 9. Check API bodies.
    for api in &prog.apis {
        let mut scope = Scope::new(&functions, false);
        check_block(&api.body, None, &mut scope, file, src)?;
    }

    Ok(())
}

pub fn builtin_border_decl() -> ComponentDecl {
    let z = Span::new(0, 0);
    let make_param = |name: &str, ty: TypeRef, default_lit: &str| Param {
        name: name.to_string(),
        name_span: z,
        ty,
        type_span: z,
        default: Some(Expr::String {
            parts: vec![StringPart::Literal(default_lit.to_string())],
            span: z,
        }),
        span: z,
    };

    ComponentDecl {
        name: "Border".to_string(),
        name_span: z,
        params: vec![
            make_param("color", TypeRef::Color, "#334155"),
            make_param("size", TypeRef::Length, "1px"),
            make_param("radius", TypeRef::Length, "8px"),
            make_param("padding", TypeRef::Length, "16px"),
            make_param("background", TypeRef::Color, "transparent"),
            make_param("margin", TypeRef::Length, "0"),
            make_param("width", TypeRef::Length, "auto"),
            make_param("height", TypeRef::Length, "auto"),
        ],
        loads: Vec::new(),
        lets: Vec::new(),
        body: Vec::new(),
        span: z,
    }
}

struct Scope<'a> {
    functions: &'a HashMap<String, &'a FunctionDecl>,
    vars: HashMap<String, TypeRef>,
    loads: HashSet<String>,
    allow_children: bool,
}

impl<'a> Scope<'a> {
    fn new(functions: &'a HashMap<String, &'a FunctionDecl>, allow_children: bool) -> Self {
        Self {
            functions,
            vars: HashMap::new(),
            loads: HashSet::new(),
            allow_children,
        }
    }
}

fn validate_type(ty: &TypeRef, span: Span, file: &str, src: &str) -> Result<(), OneError> {
    if let TypeRef::Unknown(name) = ty {
        return Err(OneError::UnknownType {
            src: make_named_source(file, src),
            span: span.to_source_span(),
            name: name.clone(),
        });
    }
    Ok(())
}

fn validate_params(params: &[Param], file: &str, src: &str) -> Result<(), OneError> {
    let mut seen = HashSet::new();
    for p in params {
        if !seen.insert(p.name.as_str()) {
            return Err(OneError::DuplicateDeclaration {
                src: make_named_source(file, src),
                span: p.name_span.to_source_span(),
                kind: "parameter",
                name: p.name.clone(),
            });
        }
        validate_type(&p.ty, p.type_span, file, src)?;
    }
    Ok(())
}

fn check_loads_and_lets(
    loads: &[LoadStmt],
    lets: &[LetStmt],
    seen_locals: &mut HashSet<String>,
    scope: &mut Scope<'_>,
    file: &str,
    src: &str,
) -> Result<(), OneError> {
    for l in loads {
        if !seen_locals.insert(l.name.clone()) {
            return Err(OneError::DuplicateDeclaration {
                src: make_named_source(file, src),
                span: l.name_span.to_source_span(),
                kind: "binding",
                name: l.name.clone(),
            });
        }
        if !l.path.starts_with('/') {
            return Err(OneError::InvalidApiPath {
                src: make_named_source(file, src),
                span: l.path_span.to_source_span(),
                path: l.path.clone(),
            });
        }
        scope.loads.insert(l.name.clone());
        scope.vars.insert(l.name.clone(), TypeRef::Json);
    }

    for lt in lets {
        if !seen_locals.insert(lt.name.clone()) {
            return Err(OneError::DuplicateDeclaration {
                src: make_named_source(file, src),
                span: lt.name_span.to_source_span(),
                kind: "variable",
                name: lt.name.clone(),
            });
        }
        let val_ty = check_expr(&lt.value, scope, file, src)?;
        if let Some((ann_ty, ann_span)) = &lt.ty {
            validate_type(ann_ty, *ann_span, file, src)?;
            if !val_ty.is_compatible_with(ann_ty) {
                return Err(OneError::TypeMismatch {
                    src: make_named_source(file, src),
                    span: lt.value.span().to_source_span(),
                    expected: ann_ty.display_name().to_string(),
                    found: val_ty.display_name().to_string(),
                });
            }
            scope.vars.insert(lt.name.clone(), ann_ty.clone());
        } else {
            scope.vars.insert(lt.name.clone(), val_ty);
        }
    }
    Ok(())
}

fn check_block(
    stmts: &[Stmt],
    expected_return: Option<&TypeRef>,
    scope: &mut Scope<'_>,
    file: &str,
    src: &str,
) -> Result<(), OneError> {
    for stmt in stmts {
        match stmt {
            Stmt::Let(lt) => {
                if scope.vars.contains_key(&lt.name) {
                    return Err(OneError::DuplicateDeclaration {
                        src: make_named_source(file, src),
                        span: lt.name_span.to_source_span(),
                        kind: "variable",
                        name: lt.name.clone(),
                    });
                }
                let val_ty = check_expr(&lt.value, scope, file, src)?;
                if let Some((ann_ty, ann_span)) = &lt.ty {
                    validate_type(ann_ty, *ann_span, file, src)?;
                    if !val_ty.is_compatible_with(ann_ty) {
                        return Err(OneError::TypeMismatch {
                            src: make_named_source(file, src),
                            span: lt.value.span().to_source_span(),
                            expected: ann_ty.display_name().to_string(),
                            found: val_ty.display_name().to_string(),
                        });
                    }
                    scope.vars.insert(lt.name.clone(), ann_ty.clone());
                } else {
                    scope.vars.insert(lt.name.clone(), val_ty);
                }
            }
            Stmt::Return { value, .. } => {
                let val_ty = check_expr(value, scope, file, src)?;
                if let Some(exp) = expected_return {
                    if !val_ty.is_compatible_with(exp) {
                        return Err(OneError::TypeMismatch {
                            src: make_named_source(file, src),
                            span: value.span().to_source_span(),
                            expected: exp.display_name().to_string(),
                            found: val_ty.display_name().to_string(),
                        });
                    }
                }
            }
            Stmt::ReturnJson { fields, .. } => {
                for f in fields {
                    check_expr(&f.value, scope, file, src)?;
                }
            }
        }
    }
    Ok(())
}

fn check_ui_node(
    node: &UiNode,
    components: &HashMap<String, &ComponentDecl>,
    scope: &Scope<'_>,
    file: &str,
    src: &str,
) -> Result<(), OneError> {
    match node {
        UiNode::Text { .. } => Ok(()),
        UiNode::Expr(expr) => {
            check_expr(expr, scope, file, src)?;
            Ok(())
        }
        UiNode::Element(el) => {
            if BUILTIN_TAGS.contains(&el.tag.as_str()) {
                for prop in &el.props {
                    if prop.name == "onClick" && el.tag == "Button" {
                        match &prop.value {
                            Expr::Reload { target, target_span, .. } => {
                                if !scope.loads.contains(target) {
                                    return Err(OneError::InvalidReload {
                                        src: make_named_source(file, src),
                                        span: target_span.to_source_span(),
                                        target: target.clone(),
                                    });
                                }
                            }
                            other => {
                                return Err(OneError::TypeMismatch {
                                    src: make_named_source(file, src),
                                    span: other.span().to_source_span(),
                                    expected: "reload <binding>".to_string(),
                                    found: "expression".to_string(),
                                });
                            }
                        }
                        continue;
                    }
                    if prop.name == "href" && el.tag == "Link" {
                        let val_ty = check_expr(&prop.value, scope, file, src)?;
                        if !val_ty.is_string_like() {
                            return Err(OneError::TypeMismatch {
                                src: make_named_source(file, src),
                                span: prop.value.span().to_source_span(),
                                expected: "Text".to_string(),
                                found: val_ty.display_name().to_string(),
                            });
                        }
                        continue;
                    }
                    if el.tag == "Shop" && SHOP_PROPS.contains(&prop.name.as_str()) {
                        let val_ty = check_expr(&prop.value, scope, file, src)?;
                        if !val_ty.is_string_like() {
                            return Err(OneError::TypeMismatch {
                                src: make_named_source(file, src),
                                span: prop.value.span().to_source_span(),
                                expected: "Text or Color".to_string(),
                                found: val_ty.display_name().to_string(),
                            });
                        }
                        continue;
                    }
                    if el.tag == "BlogFeed" && BLOG_PROPS.contains(&prop.name.as_str()) {
                        let val_ty = check_expr(&prop.value, scope, file, src)?;
                        if !val_ty.is_string_like() {
                            return Err(OneError::TypeMismatch {
                                src: make_named_source(file, src),
                                span: prop.value.span().to_source_span(),
                                expected: "Text or Color".to_string(),
                                found: val_ty.display_name().to_string(),
                            });
                        }
                        continue;
                    }
                    if !STYLE_PROPS.contains(&prop.name.as_str()) {
                        let extra = match el.tag.as_str() {
                            "Button" => ", onClick",
                            "Link" => ", href",
                            "Shop" => ", productsApi, cartApi, checkoutApi, accent, initialCategory, mode",
                            "BlogFeed" => ", api, accent",
                            _ => "",
                        };
                        return Err(OneError::InvalidProperty {
                            src: make_named_source(file, src),
                            span: prop.name_span.to_source_span(),
                            tag: el.tag.clone(),
                            prop: prop.name.clone(),
                            hint: format!(
                                "Supported properties on '<{}>' are: {}{}.",
                                el.tag,
                                STYLE_PROPS.join(", "),
                                extra
                            ),
                        });
                    }
                    let val_ty = check_expr(&prop.value, scope, file, src)?;
                    if !val_ty.is_string_like() && val_ty != TypeRef::Json {
                        return Err(OneError::TypeMismatch {
                            src: make_named_source(file, src),
                            span: prop.value.span().to_source_span(),
                            expected: "Text, Color, or Length".to_string(),
                            found: val_ty.display_name().to_string(),
                        });
                    }
                }
            } else if let Some(comp) = components.get(&el.tag) {
                let mut seen_props = HashSet::new();
                for prop in &el.props {
                    if !seen_props.insert(prop.name.as_str()) {
                        return Err(OneError::DuplicateDeclaration {
                            src: make_named_source(file, src),
                            span: prop.name_span.to_source_span(),
                            kind: "property",
                            name: prop.name.clone(),
                        });
                    }
                    let Some(param) = comp.params.iter().find(|p| p.name == prop.name) else {
                        let available: Vec<&str> =
                            comp.params.iter().map(|p| p.name.as_str()).collect();
                        let hint = if available.is_empty() {
                            format!("Component '{}' accepts no properties.", comp.name)
                        } else {
                            format!(
                                "Component '{}' accepts: {}.",
                                comp.name,
                                available.join(", ")
                            )
                        };
                        return Err(OneError::InvalidProperty {
                            src: make_named_source(file, src),
                            span: prop.name_span.to_source_span(),
                            tag: el.tag.clone(),
                            prop: prop.name.clone(),
                            hint,
                        });
                    };
                    let val_ty = check_expr(&prop.value, scope, file, src)?;
                    if !val_ty.is_compatible_with(&param.ty) {
                        return Err(OneError::TypeMismatch {
                            src: make_named_source(file, src),
                            span: prop.value.span().to_source_span(),
                            expected: param.ty.display_name().to_string(),
                            found: val_ty.display_name().to_string(),
                        });
                    }
                }
                for param in &comp.params {
                    if param.default.is_none() && !seen_props.contains(param.name.as_str()) {
                        return Err(OneError::MissingRequiredProperty {
                            src: make_named_source(file, src),
                            span: el.tag_span.to_source_span(),
                            tag: el.tag.clone(),
                            prop: param.name.clone(),
                        });
                    }
                }
            } else {
                return Err(OneError::UnknownTag {
                    src: make_named_source(file, src),
                    span: el.tag_span.to_source_span(),
                    tag: el.tag.clone(),
                });
            }

            for child in &el.children {
                check_ui_node(child, components, scope, file, src)?;
            }
            Ok(())
        }
    }
}

fn check_expr(
    expr: &Expr,
    scope: &Scope<'_>,
    file: &str,
    src: &str,
) -> Result<TypeRef, OneError> {
    match expr {
        Expr::String { parts, .. } => {
            for part in parts {
                if let StringPart::Interp(inner) = part {
                    check_expr(inner, scope, file, src)?;
                }
            }
            Ok(TypeRef::Text)
        }
        Expr::Number { .. } => Ok(TypeRef::Number),
        Expr::Bool { .. } => Ok(TypeRef::Bool),
        Expr::Ident { name, span } => {
            if name == "children" {
                if scope.allow_children {
                    return Ok(TypeRef::Text);
                }
                return Err(OneError::InvalidChildrenUsage {
                    src: make_named_source(file, src),
                    span: span.to_source_span(),
                    name: name.clone(),
                });
            }
            scope
                .vars
                .get(name)
                .cloned()
                .ok_or_else(|| OneError::UndefinedIdentifier {
                    src: make_named_source(file, src),
                    span: span.to_source_span(),
                    name: name.clone(),
                })
        }
        Expr::Member { object, .. } => {
            let obj_ty = check_expr(object, scope, file, src)?;
            if obj_ty == TypeRef::Json {
                Ok(TypeRef::Text)
            } else {
                Ok(TypeRef::Text)
            }
        }
        Expr::Call {
            callee,
            callee_span,
            args,
            span,
        } => {
            let func = scope.functions.get(callee).ok_or_else(|| {
                OneError::UndefinedFunction {
                    src: make_named_source(file, src),
                    span: callee_span.to_source_span(),
                    name: callee.clone(),
                }
            })?;
            if args.len() != func.params.len() {
                return Err(OneError::ArityMismatch {
                    src: make_named_source(file, src),
                    span: span.to_source_span(),
                    name: callee.clone(),
                    expected: func.params.len(),
                    found: args.len(),
                });
            }
            for (arg, param) in args.iter().zip(func.params.iter()) {
                let arg_ty = check_expr(arg, scope, file, src)?;
                if !arg_ty.is_compatible_with(&param.ty) {
                    return Err(OneError::TypeMismatch {
                        src: make_named_source(file, src),
                        span: arg.span().to_source_span(),
                        expected: param.ty.display_name().to_string(),
                        found: arg_ty.display_name().to_string(),
                    });
                }
            }
            Ok(func
                .return_type
                .as_ref()
                .map(|(t, _)| t.clone())
                .unwrap_or(TypeRef::Text))
        }
        Expr::Reload {
            target,
            target_span,
            ..
        } => {
            if !scope.loads.contains(target) {
                return Err(OneError::InvalidReload {
                    src: make_named_source(file, src),
                    span: target_span.to_source_span(),
                    target: target.clone(),
                });
            }
            Ok(TypeRef::Json)
        }
        Expr::Binary {
            left, op, right, ..
        } => {
            let lt = check_expr(left, scope, file, src)?;
            let _rt = check_expr(right, scope, file, src)?;
            match op {
                BinOp::Eq | BinOp::Neq => Ok(TypeRef::Bool),
                BinOp::Add | BinOp::Sub => Ok(lt),
            }
        }
    }
}
