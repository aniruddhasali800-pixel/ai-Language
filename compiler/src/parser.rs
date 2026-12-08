use crate::ast::*;
use crate::error::{make_named_source, OneError};
use miette::SourceSpan;
use pest::error::InputLocation;
use pest::iterators::Pair;
use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "one.pest"]
struct OnePestParser;

pub fn parse_program(file_name: &str, source: &str) -> Result<Program, OneError> {
    let mut pairs = OnePestParser::parse(Rule::file, source).map_err(|err| {
        let span: SourceSpan = match err.location {
            InputLocation::Pos(pos) => (pos, 1).into(),
            InputLocation::Span((start, end)) => (start, end.saturating_sub(start).max(1)).into(),
        };
        let message = format_pest_error(&err);
        OneError::SyntaxError {
            src: make_named_source(file_name, source),
            span,
            message,
        }
    })?;

    let file_pair = pairs.next().expect("file rule always produces a pair");
    let mut imports = Vec::new();
    let mut functions = Vec::new();
    let mut components = Vec::new();
    let mut pages = Vec::new();
    let mut apis = Vec::new();

    for inner in file_pair.into_inner() {
        if inner.as_rule() != Rule::top_decl {
            continue;
        }
        let decl = inner.into_inner().next().expect("top_decl has one child");
        match decl.as_rule() {
            Rule::import_decl => imports.push(build_import(decl, file_name, source)?),
            Rule::function_decl => functions.push(build_function(decl, file_name, source)?),
            Rule::component_decl => components.push(build_component(decl, file_name, source)?),
            Rule::page_decl => pages.push(build_page(decl, file_name, source)?),
            Rule::api_decl => apis.push(build_api(decl, file_name, source)?),
            Rule::element => pages.push(build_tag_page(decl, file_name, source)?),
            _ => {}
        }
    }

    Ok(Program {
        imports,
        functions,
        components,
        pages,
        apis,
    })
}

fn format_pest_error(err: &pest::error::Error<Rule>) -> String {
    match &err.variant {
        pest::error::ErrorVariant::ParsingError {
            positives,
            negatives: _,
        } => {
            if positives.is_empty() {
                "unexpected syntax".to_string()
            } else {
                let expected: Vec<String> = positives
                    .iter()
                    .take(4)
                    .map(|r| friendly_rule_name(*r).to_string())
                    .collect();
                format!("expected {}", expected.join(" or "))
            }
        }
        pest::error::ErrorVariant::CustomError { message } => message.clone(),
    }
}

fn friendly_rule_name(rule: Rule) -> &'static str {
    match rule {
        Rule::EOI => "end of file",
        Rule::top_decl => "a top-level declaration (import, function, component, page, or api)",
        Rule::ident | Rule::raw_ident => "an identifier",
        Rule::plain_string | Rule::string_lit => "a quoted string",
        Rule::type_name => "a type name",
        Rule::expr => "an expression",
        Rule::close_tag => "a closing tag like '</Box>'",
        Rule::open_tag => "an opening tag",
        Rule::ui_node => "a UI tag, expression, or text",
        Rule::stmt => "a statement (return or let)",
        Rule::object_lit => "a JSON object literal '{ ... }'",
        _ => "valid One syntax",
    }
}

fn pair_span(pair: &Pair<'_, Rule>) -> Span {
    let s = pair.as_span();
    Span::new(s.start(), s.end())
}

fn build_import(pair: Pair<'_, Rule>, _file: &str, _src: &str) -> Result<ImportDecl, OneError> {
    let span = pair_span(&pair);
    let mut inner = pair.into_inner();
    let name_pair = inner.next().unwrap();
    let path_pair = inner.next().unwrap();
    Ok(ImportDecl {
        name: name_pair.as_str().to_string(),
        name_span: pair_span(&name_pair),
        path: unquote_plain_string(path_pair.as_str()),
        path_span: pair_span(&path_pair),
        span,
    })
}

fn build_function(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<FunctionDecl, OneError> {
    let span = pair_span(&pair);
    let mut inner = pair.into_inner();
    let name_pair = inner.next().unwrap();
    let name = name_pair.as_str().to_string();
    let name_span = pair_span(&name_pair);

    let mut params = Vec::new();
    let mut return_type = None;
    let mut body = Vec::new();

    for part in inner {
        match part.as_rule() {
            Rule::param_list => params = build_param_list(part, file, src)?,
            Rule::type_name => {
                let ts = pair_span(&part);
                return_type = Some((TypeRef::from_name(part.as_str()), ts));
            }
            Rule::block => body = build_block(part, file, src)?,
            _ => {}
        }
    }

    Ok(FunctionDecl {
        name,
        name_span,
        params,
        return_type,
        body,
        span,
    })
}

fn build_component(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<ComponentDecl, OneError> {
    let span = pair_span(&pair);
    let mut inner = pair.into_inner();
    let name_pair = inner.next().unwrap();
    let name = name_pair.as_str().to_string();
    let name_span = pair_span(&name_pair);

    let mut params = Vec::new();
    let mut loads = Vec::new();
    let mut lets = Vec::new();
    let mut body = Vec::new();

    for part in inner {
        match part.as_rule() {
            Rule::param_list => params = build_param_list(part, file, src)?,
            Rule::view_item => {
                collect_view_item(part, &mut loads, &mut lets, &mut body, file, src)?
            }
            _ => {}
        }
    }

    Ok(ComponentDecl {
        name,
        name_span,
        params,
        loads,
        lets,
        body,
        span,
    })
}

fn build_page(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<PageDecl, OneError> {
    let span = pair_span(&pair);
    let mut inner = pair.into_inner();
    let name_pair = inner.next().unwrap();
    let name = name_pair.as_str().to_string();
    let name_span = pair_span(&name_pair);

    let mut loads = Vec::new();
    let mut lets = Vec::new();
    let mut body = Vec::new();

    for part in inner {
        if part.as_rule() == Rule::view_item {
            collect_view_item(part, &mut loads, &mut lets, &mut body, file, src)?;
        }
    }

    Ok(PageDecl {
        name,
        name_span,
        route: None,
        title: None,
        props: Vec::new(),
        loads,
        lets,
        body,
        span,
    })
}

fn build_tag_page(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<PageDecl, OneError> {
    let el = build_element(pair, file, src)?;
    if el.tag == "Page" {
        let mut title = None;
        let mut route = None;
        let mut props = Vec::new();
        for prop in el.props {
            if prop.name == "title" {
                title = Some(prop.value);
            } else if prop.name == "route" {
                if let Expr::String { parts, .. } = &prop.value {
                    if let [StringPart::Literal(s)] = parts.as_slice() {
                        route = Some(s.clone());
                    } else {
                        props.push(prop);
                    }
                } else {
                    props.push(prop);
                }
            } else {
                props.push(prop);
            }
        }
        let name = route
            .as_deref()
            .and_then(|r| {
                let seg = r.trim_matches('/');
                if seg.is_empty() {
                    None
                } else {
                    let mut chars = seg.chars();
                    chars.next().map(|c| {
                        let rest: String = chars
                            .map(|ch| if ch.is_alphanumeric() { ch } else { '_' })
                            .collect();
                        c.to_uppercase().collect::<String>() + &rest
                    })
                }
            })
            .unwrap_or_else(|| "Home".to_string());

        Ok(PageDecl {
            name,
            name_span: el.tag_span,
            route,
            title,
            props,
            loads: Vec::new(),
            lets: Vec::new(),
            body: el.children,
            span: el.span,
        })
    } else {
        let span = el.span;
        let tag_span = el.tag_span;
        Ok(PageDecl {
            name: "Home".to_string(),
            name_span: tag_span,
            route: None,
            title: None,
            props: Vec::new(),
            loads: Vec::new(),
            lets: Vec::new(),
            body: vec![UiNode::Element(el)],
            span,
        })
    }
}

fn collect_view_item(
    pair: Pair<'_, Rule>,
    loads: &mut Vec<LoadStmt>,
    lets: &mut Vec<LetStmt>,
    body: &mut Vec<UiNode>,
    file: &str,
    src: &str,
) -> Result<(), OneError> {
    let item = pair.into_inner().next().unwrap();
    match item.as_rule() {
        Rule::load_stmt => loads.push(build_load_stmt(item)),
        Rule::let_stmt => lets.push(build_let_stmt(item, file, src)?),
        Rule::ui_node => {
            if let Some(node) = build_ui_node(item, file, src)? {
                body.push(node);
            }
        }
        _ => {}
    }
    Ok(())
}

fn build_api(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<ApiDecl, OneError> {
    let span = pair_span(&pair);
    let mut inner = pair.into_inner();
    let method_pair = inner.next().unwrap();
    let method = match method_pair.as_str() {
        "GET" => HttpMethod::Get,
        "POST" => HttpMethod::Post,
        "PUT" => HttpMethod::Put,
        "DELETE" => HttpMethod::Delete,
        "PATCH" => HttpMethod::Patch,
        _ => unreachable!("grammar restricts http_method"),
    };
    let path_pair = inner.next().unwrap();
    let path = unquote_plain_string(path_pair.as_str());
    let path_span = pair_span(&path_pair);
    let block_pair = inner.next().unwrap();
    let body = build_block(block_pair, file, src)?;

    Ok(ApiDecl {
        method,
        path,
        path_span,
        body,
        span,
    })
}

fn build_param_list(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<Vec<Param>, OneError> {
    let mut params = Vec::new();
    for p in pair.into_inner() {
        if p.as_rule() == Rule::param {
            let span = pair_span(&p);
            let mut inner = p.into_inner();
            let name_pair = inner.next().unwrap();
            let type_pair = inner.next().unwrap();
            let default = match inner.next() {
                Some(expr_pair) => Some(build_expr(expr_pair, file, src)?),
                None => None,
            };
            params.push(Param {
                name: name_pair.as_str().to_string(),
                name_span: pair_span(&name_pair),
                ty: TypeRef::from_name(type_pair.as_str()),
                type_span: pair_span(&type_pair),
                default,
                span,
            });
        }
    }
    Ok(params)
}

fn build_block(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<Vec<Stmt>, OneError> {
    let mut stmts = Vec::new();
    for item in pair.into_inner() {
        if item.as_rule() != Rule::stmt {
            continue;
        }
        let s = item.into_inner().next().unwrap();
        let span = pair_span(&s);
        match s.as_rule() {
            Rule::return_json_stmt => {
                let obj = s.into_inner().next().unwrap();
                let mut fields = Vec::new();
                for f in obj.into_inner() {
                    if f.as_rule() == Rule::object_field {
                        let f_span = pair_span(&f);
                        let mut fi = f.into_inner();
                        let k = fi.next().unwrap();
                        let v = fi.next().unwrap();
                        fields.push(ObjectField {
                            key: k.as_str().to_string(),
                            key_span: pair_span(&k),
                            value: build_expr(v, file, src)?,
                            span: f_span,
                        });
                    }
                }
                stmts.push(Stmt::ReturnJson { fields, span });
            }
            Rule::return_stmt => {
                let expr_pair = s.into_inner().next().unwrap();
                stmts.push(Stmt::Return {
                    value: build_expr(expr_pair, file, src)?,
                    span,
                });
            }
            Rule::let_stmt => {
                stmts.push(Stmt::Let(build_let_stmt(s, file, src)?));
            }
            _ => {}
        }
    }
    Ok(stmts)
}

fn build_load_stmt(pair: Pair<'_, Rule>) -> LoadStmt {
    let span = pair_span(&pair);
    let mut inner = pair.into_inner();
    let name_pair = inner.next().unwrap();
    let path_pair = inner.next().unwrap();
    LoadStmt {
        name: name_pair.as_str().to_string(),
        name_span: pair_span(&name_pair),
        path: unquote_plain_string(path_pair.as_str()),
        path_span: pair_span(&path_pair),
        span,
    }
}

fn build_let_stmt(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<LetStmt, OneError> {
    let span = pair_span(&pair);
    let mut inner = pair.into_inner();
    let name_pair = inner.next().unwrap();
    let second = inner.next().unwrap();
    let (ty, value_pair) = if second.as_rule() == Rule::type_name {
        let ts = pair_span(&second);
        let t = (TypeRef::from_name(second.as_str()), ts);
        (Some(t), inner.next().unwrap())
    } else {
        (None, second)
    };
    Ok(LetStmt {
        name: name_pair.as_str().to_string(),
        name_span: pair_span(&name_pair),
        ty,
        value: build_expr(value_pair, file, src)?,
        span,
    })
}

fn build_ui_node(
    pair: Pair<'_, Rule>,
    file: &str,
    src: &str,
) -> Result<Option<UiNode>, OneError> {
    let inner = pair.into_inner().next().unwrap();
    match inner.as_rule() {
        Rule::element => Ok(Some(UiNode::Element(build_element(inner, file, src)?))),
        Rule::ui_expr => {
            let expr_pair = inner.into_inner().next().unwrap();
            Ok(Some(UiNode::Expr(build_expr(expr_pair, file, src)?)))
        }
        Rule::ui_text => {
            let span = pair_span(&inner);
            let normalized = normalize_ui_text(inner.as_str());
            if normalized.is_empty() {
                Ok(None)
            } else {
                Ok(Some(UiNode::Text {
                    value: normalized,
                    span,
                }))
            }
        }
        _ => Ok(None),
    }
}

fn normalize_ui_text(raw: &str) -> String {
    if raw.trim().is_empty() {
        // Pure whitespace around newlines is formatting indentation; discard it.
        if raw.contains('\n') || raw.contains('\r') {
            return String::new();
        }
        return raw.to_string();
    }

    // Collapse multiline indentation into single spaces while preserving inline spaces.
    let mut out = String::new();
    let lines: Vec<&str> = raw.split('\n').collect();
    if lines.len() == 1 {
        return raw.to_string();
    }

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = if idx == 0 {
            line.trim_end()
        } else if idx + 1 == lines.len() {
            line.trim_start()
        } else {
            line.trim()
        };
        if trimmed.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(trimmed);
    }
    out
}

fn build_element(
    pair: Pair<'_, Rule>,
    file: &str,
    src: &str,
) -> Result<ElementNode, OneError> {
    let span = pair_span(&pair);
    let mut inner = pair.into_inner();
    let first = inner.next().unwrap();

    match first.as_rule() {
        Rule::self_closing_tag => {
            let mut tag_inner = first.into_inner();
            let tag_pair = tag_inner.next().unwrap();
            let props = build_props(tag_inner, file, src)?;
            Ok(ElementNode {
                tag: tag_pair.as_str().to_string(),
                tag_span: pair_span(&tag_pair),
                props,
                children: Vec::new(),
                span,
            })
        }
        Rule::open_tag => {
            let open_span = pair_span(&first);
            let mut open_inner = first.into_inner();
            let open_name_pair = open_inner.next().unwrap();
            let tag = open_name_pair.as_str().to_string();
            let tag_span = pair_span(&open_name_pair);
            let props = build_props(open_inner, file, src)?;

            let mut children = Vec::new();
            let mut close_name = String::new();
            let mut close_span = open_span;

            for item in inner {
                match item.as_rule() {
                    Rule::ui_node => {
                        if let Some(child) = build_ui_node(item, file, src)? {
                            children.push(child);
                        }
                    }
                    Rule::close_tag => {
                        close_span = pair_span(&item);
                        let cn = item.into_inner().next().unwrap();
                        close_name = cn.as_str().to_string();
                    }
                    _ => {}
                }
            }

            if tag != close_name {
                return Err(OneError::MismatchedClosingTag {
                    src: make_named_source(file, src),
                    open_span: tag_span.to_source_span(),
                    close_span: close_span.to_source_span(),
                    expected: tag,
                    found: close_name,
                });
            }

            Ok(ElementNode {
                tag,
                tag_span,
                props,
                children,
                span,
            })
        }
        _ => unreachable!(),
    }
}

fn build_props<'a>(
    pairs: impl Iterator<Item = Pair<'a, Rule>>,
    file: &str,
    src: &str,
) -> Result<Vec<PropAttr>, OneError> {
    let mut props = Vec::new();
    for p in pairs {
        if p.as_rule() != Rule::prop {
            continue;
        }
        let span = pair_span(&p);
        let mut pi = p.into_inner();
        let name_pair = pi.next().unwrap();
        let val_pair = pi.next().unwrap();
        let inner_val = val_pair.into_inner().next().unwrap();
        let value = match inner_val.as_rule() {
            Rule::string_lit => build_string_expr(inner_val, file, src)?,
            Rule::expr => build_expr(inner_val, file, src)?,
            _ => unreachable!(),
        };
        props.push(PropAttr {
            name: name_pair.as_str().to_string(),
            name_span: pair_span(&name_pair),
            value,
            span,
        });
    }
    Ok(props)
}

fn build_expr(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<Expr, OneError> {
    let span = pair_span(&pair);
    match pair.as_rule() {
        Rule::expr => {
            let inner = pair.into_inner().next().unwrap();
            build_expr(inner, file, src)
        }
        Rule::reload_expr => {
            let target_pair = pair.into_inner().next().unwrap();
            Ok(Expr::Reload {
                target: target_pair.as_str().to_string(),
                target_span: pair_span(&target_pair),
                span,
            })
        }
        Rule::equality_expr => build_binary_chain(pair, file, src),
        Rule::additive_expr => build_binary_chain(pair, file, src),
        Rule::postfix_expr => {
            let mut inner = pair.into_inner();
            let primary = inner.next().unwrap();
            let mut current = build_expr(primary, file, src)?;

            for op in inner {
                let op_span = pair_span(&op);
                let kind = op.into_inner().next().unwrap();
                match kind.as_rule() {
                    Rule::call_args => {
                        let mut args = Vec::new();
                        for arg_pair in kind.into_inner() {
                            if arg_pair.as_rule() == Rule::expr {
                                args.push(build_expr(arg_pair, file, src)?);
                            }
                        }
                        match current {
                            Expr::Ident { name, span: id_span } => {
                                current = Expr::Call {
                                    callee: name,
                                    callee_span: id_span,
                                    args,
                                    span: Span::new(id_span.start, op_span.end),
                                };
                            }
                            other => {
                                return Err(OneError::SyntaxError {
                                    src: make_named_source(file, src),
                                    span: other.span().to_source_span(),
                                    message: "function calls must name a function identifier"
                                        .to_string(),
                                });
                            }
                        }
                    }
                    Rule::member_access => {
                        let field = kind.into_inner().next().unwrap().as_str().to_string();
                        let start = current.span().start;
                        current = Expr::Member {
                            object: Box::new(current),
                            field,
                            span: Span::new(start, op_span.end),
                        };
                    }
                    _ => {}
                }
            }
            Ok(current)
        }
        Rule::primary_expr => {
            let inner = pair.into_inner().next().unwrap();
            build_expr(inner, file, src)
        }
        Rule::string_lit => build_string_expr(pair, file, src),
        Rule::number_lit => Ok(Expr::Number {
            raw: pair.as_str().to_string(),
            span,
        }),
        Rule::bool_lit => Ok(Expr::Bool {
            value: pair.as_str() == "true",
            span,
        }),
        Rule::ident => Ok(Expr::Ident {
            name: pair.as_str().to_string(),
            span,
        }),
        _ => unreachable!("unexpected expr rule: {:?}", pair.as_rule()),
    }
}

fn build_binary_chain(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<Expr, OneError> {
    let mut inner = pair.into_inner();
    let first = inner.next().unwrap();
    let mut left = build_expr(first, file, src)?;
    while let Some(op_pair) = inner.next() {
        let right_pair = inner.next().unwrap();
        let right = build_expr(right_pair, file, src)?;
        let op = match op_pair.as_str() {
            "+" => BinOp::Add,
            "-" => BinOp::Sub,
            "==" => BinOp::Eq,
            "!=" => BinOp::Neq,
            _ => unreachable!(),
        };
        let span = Span::new(left.span().start, right.span().end);
        left = Expr::Binary {
            left: Box::new(left),
            op,
            right: Box::new(right),
            span,
        };
    }
    Ok(left)
}

fn build_string_expr(pair: Pair<'_, Rule>, file: &str, src: &str) -> Result<Expr, OneError> {
    let span = pair_span(&pair);
    let mut parts = Vec::new();
    for part in pair.into_inner() {
        if part.as_rule() != Rule::string_part {
            continue;
        }
        let inner = part.into_inner().next().unwrap();
        match inner.as_rule() {
            Rule::string_chars => {
                parts.push(StringPart::Literal(unescape_string(inner.as_str())));
            }
            Rule::string_interp => {
                let expr_pair = inner.into_inner().next().unwrap();
                parts.push(StringPart::Interp(build_expr(expr_pair, file, src)?));
            }
            _ => {}
        }
    }
    Ok(Expr::String { parts, span })
}

fn unquote_plain_string(raw: &str) -> String {
    let inner = &raw[1..raw.len().saturating_sub(1)];
    unescape_string(inner)
}

fn unescape_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('{') => out.push('{'),
                Some('}') => out.push('}'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}
