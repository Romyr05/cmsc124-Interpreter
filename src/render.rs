// Render pipeline: turn render(component, title = ..., lang = ...) into a
// sibling .html file. HTML construction lives in code_generator; this module
// owns the file target, filesystem errors, and the success message.
use crate::ast::{Expr, RenderOption, RenderOptionKind};
use crate::code_generator::{DocumentOptions, wrap_document};
use crate::environment::Environment;
use crate::errors::{RuntimeError, RuntimeErrorKind};
use crate::evaluator::stringify;
use std::fs;
use std::path::{Path, PathBuf};

fn output_path(source: &Path) -> PathBuf {
    source.with_extension("html")
}

fn write_document(html: &str, source: &Path, line: usize) -> Result<PathBuf, RuntimeError> {
    let path = output_path(source);
    fs::write(&path, html).map_err(|error| {
        RuntimeError::new(
            line,
            RuntimeErrorKind::RenderWriteFailed {
                path: path.display().to_string(),
                reason: error.to_string(),
            },
        )
    })?;
    eprintln!("Rendered {}", path.display());
    Ok(path)
}

// Evaluate title/lang in the enclosing scope before the element body runs.
// Options are parsed at most once each, so plain assignment is unambiguous.
// `line` is the render statement, used only if an option expression has no line.
fn evaluate_options(
    options: &[RenderOption<'static>],
    env: &mut Environment,
    line: usize,
) -> Result<DocumentOptions, RuntimeError> {
    let mut document = DocumentOptions::default();
    for option in options {
        let value = env.evaluate(&option.value)?;
        // title and lang are document text, not markup: accepting a component
        // would put escaped tags inside <title> or the lang attribute.
        if value.is_markup() {
            return Err(RuntimeError::new(
                option.value.line().unwrap_or(line),
                RuntimeErrorKind::RenderOptionNotText(option.kind.name()),
            ));
        }
        let value = stringify(&value);
        match option.kind {
            RenderOptionKind::Title => document.title = Some(value),
            RenderOptionKind::Lang => document.lang = value,
        }
    }
    Ok(document)
}

// Evaluate the root component with the current environment and write the
// document next to the source file. The source path is checked before options
// or the component body run, so a REPL render fails without evaluating
// anything. Options still run before the root expression, preserving the old
// rule that title/lang cannot read bindings from the rendered element body.
pub fn render_element(
    component: &Expr<'static>,
    options: &[RenderOption<'static>],
    env: &mut Environment,
    line: usize,
) -> Result<(), RuntimeError> {
    // the playground keeps the page in memory, so it needs no source file
    let source = if env.is_capturing() {
        None
    } else {
        let path = env
            .source_path()
            .map(Path::to_path_buf)
            .ok_or_else(|| RuntimeError::new(line, RuntimeErrorKind::RenderNeedsSourceFile))?;
        Some(path)
    };

    let document = evaluate_options(options, env, line)?;
    let value = env.evaluate(component)?;
    let Ok(markup) = value.into_markup() else {
        return Err(RuntimeError::new(
            line,
            RuntimeErrorKind::RenderExpectsComponent,
        ));
    };
    let html = wrap_document(&markup, &document);
    match source {
        Some(source) => {
            write_document(&html, &source, line)?;
        }
        None => env.set_rendered_html(html),
    }
    Ok(())
}
