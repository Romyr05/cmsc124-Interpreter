use crate::ast::{Expr, Value};
use crate::code_generator::generate;
use crate::errors::RuntimeError;
use crate::evaluator::{is_truthy, stringify};
use crate::parser::TopLevel;
use crate::render;
use crate::token_types::TokenType;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

// A scope shared by everyone who can still reach it: the code running in it
// and its child scopes.
type ScopeRef = Rc<RefCell<Scope>>;

// One scope: the bindings declared in this block, plus the scope around it.
// None as a value means the name was declared with `let x` but has not been
// assigned yet. parent is None only for the global scope.
#[derive(Default)]
pub struct Scope {
    values: HashMap<String, Option<Value>>,
    parent: Option<ScopeRef>,
}

impl Scope {
    fn child_of(parent: &ScopeRef) -> ScopeRef {
        Rc::new(RefCell::new(Scope {
            values: HashMap::new(),
            parent: Some(Rc::clone(parent)),
        }))
    }
}

// Whether execution should keep going or stop. render() will return Stop after
// writing its file; every other statement currently returns Continue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Stop,
}

// The interpreter's state. Scopes form a parent chain: each scope points to
// the one around it, ending at the global scope. `current` is the scope code
// is running in right now. A scope is freed when nothing points to it any
// more. Unlike a stack, this lets a scope outlive its block, which closures
// will need.
pub struct Environment {
    current: ScopeRef,
    // Source file being run. render() uses it to choose the sibling .html
    // output path; the REPL has no source file, so this stays None there.
    source_path: Option<PathBuf>,
}

impl Default for Environment {
    fn default() -> Self {
        Environment {
            current: Rc::new(RefCell::new(Scope::default())),
            source_path: None,
        }
    }
}

impl Environment {
    // File mode keeps the source path so generated output can be written next to
    // the program. Errors still do not depend on it.
    pub fn for_source(path: impl Into<PathBuf>) -> Self {
        Environment {
            source_path: Some(path.into()),
            ..Environment::default()
        }
    }

    // Render needs the source path to choose its sibling .html file, but file
    // writing itself lives in render.rs.
    pub(crate) fn source_path(&self) -> Option<&Path> {
        self.source_path.as_deref()
    }

    // Run `work` with `scope` as the current scope, then switch back to the
    // previous one, whether `work` succeeds or fails.
    fn in_scope<T>(
        &mut self,
        scope: ScopeRef,
        work: impl FnOnce(&mut Environment) -> Result<T, RuntimeError>,
    ) -> Result<T, RuntimeError> {
        let outer = std::mem::replace(&mut self.current, scope);
        let result = work(self);
        self.current = outer;
        result
    }

    // Run `work` in a new scope nested in the current one (a block: element
    // body, if branch, while iteration). The outer scope is restored after.
    pub fn in_new_scope<T>(
        &mut self,
        work: impl FnOnce(&mut Environment) -> Result<T, RuntimeError>,
    ) -> Result<T, RuntimeError> {
        let scope = Scope::child_of(&self.current);
        self.in_scope(scope, work)
    }

    // The nearest scope, from current outward, that has `name`.
    fn find_scope(&self, name: &str) -> Option<ScopeRef> {
        let mut scope = Rc::clone(&self.current);
        loop {
            if scope.borrow().values.contains_key(name) {
                return Some(scope);
            }
            let parent = scope.borrow().parent.clone();
            scope = parent?;
        }
    }

    // Search from the innermost scope outward. The innermost match wins:
    // outer None = no scope has the name; inner None = declared but no value yet.
    pub(crate) fn lookup(&self, name: &str) -> Option<Option<Value>> {
        let scope = self.find_scope(name)?;
        scope.borrow().values.get(name).cloned()
    }

    // run one statement. Shared by the runner (top level), element bodies, and
    // control-flow bodies, so each statement's rule is written once.
    // print_values: print a bare expression's value (--eval, REPL) or discard it (plain ./run)
    //
    // Flow::Stop is how render() ends interpretation once it has written its
    // file: bodies propagate it and the runner stops iterating.
    pub fn execute(&mut self, stmt: &TopLevel, print_values: bool) -> Result<Flow, RuntimeError> {
        match stmt {
            // always evaluated (so errors still surface); the value is printed only if asked
            TopLevel::Expr(expr) => {
                let value = self.evaluate(expr)?;

                // If false needs to have a print otherwise no need na
                if print_values {
                    println!("{}", stringify(&value));
                }
            }
            // a top-level element: its HTML is printed once the whole element is built
            TopLevel::Element(element) => println!("{}", generate(element, self)?),
            // print writes the value to the terminal
            // If it catches this it just prints tha value to the terminal and no replacing it as html
            // Makes it the appropriate value to be shown
            TopLevel::Print(expr) => println!("{}", stringify(&self.evaluate(expr)?)),
            // render builds one document, writes it beside the source file, and
            // ends interpretation by returning Flow::Stop.
            TopLevel::Render {
                component,
                options,
                line,
            } => {
                render::render_element(component, options, self, *line)?;
                return Ok(Flow::Stop);
            }
            // a declaration prints nothing; on error the table is left as it was
            TopLevel::Let {
                name,
                initializer,
                line,
            } => {
                let value = match initializer {
                    Some(expr) => Some(self.evaluate(expr)?),
                    None => None,
                };
                self.define(name, value, *line)?;
            }
            // an assignment prints nothing, like a declaration
            TopLevel::Assign { name, value, line } => self.assign(name, value, *line)?,
            // only the chosen branch runs; with no else, a falsey condition does nothing
            TopLevel::If {
                condition,
                then_branch,
                else_branch,
            } => {
                if is_truthy(&self.evaluate(condition)?) {
                    return self.execute_block(then_branch, print_values);
                }
                if let Some(branch) = else_branch {
                    return self.execute_block(branch, print_values);
                }
            }
            // check, run the body, check again; a falsey first check runs it zero times.
            // execute_block makes a fresh scope on every iteration
            TopLevel::While { condition, body } => {
                while is_truthy(&self.evaluate(condition)?) {
                    if let Flow::Stop = self.execute_block(body, print_values)? {
                        return Ok(Flow::Stop);
                    }
                }
            }
        }
        Ok(Flow::Continue)
    }

    // run a control-flow body in its own scope (restored even if a statement fails)
    fn execute_block(
        &mut self,
        stmts: &[TopLevel],
        print_values: bool,
    ) -> Result<Flow, RuntimeError> {
        self.in_new_scope(|env| {
            for stmt in stmts {
                if let Flow::Stop = env.execute(stmt, print_values)? {
                    return Ok(Flow::Stop);
                }
            }
            Ok(Flow::Continue)
        })
    }

    // Bind `name` in the current scope only. It doesn't check the outer scopes,
    // so an inner `let x` may shadow an outer x. The value is evaluated by the
    // caller first, so a failed initializer creates nothing.
    fn define(
        &mut self,
        name: &str,
        value: Option<Value>,
        line: usize,
    ) -> Result<(), RuntimeError> {
        let mut scope = self.current.borrow_mut();
        if scope.values.contains_key(name) {
            return Err(RuntimeError::new(
                line,
                format!("Variable '{}' already declared.", name),
            ));
        }
        scope.values.insert(name.to_string(), value);
        Ok(())
    }

    // name = value: evaluate first (an error leaves every scope untouched), then
    // update the nearest scope, innermost outward, that already has the name.
    // Never creates a binding; the new value may be a different type.
    pub fn assign(&mut self, name: &str, value: &Expr, line: usize) -> Result<(), RuntimeError> {
        if let Some(result) = self.try_append_in_place(name, value) {
            return result;
        }
        // Evaluates right hand side first. No scope is borrowed while it runs,
        // because evaluating an element literal can assign too.
        let value = self.evaluate(value)?;
        match self.find_scope(name) {
            Some(scope) => {
                scope
                    .borrow_mut()
                    .values
                    .insert(name.to_string(), Some(value));
                Ok(())
            }
            // searched every scope: assignment must not create the name
            None => Err(RuntimeError::new(
                line,
                format!("Undefined variable '{}'.", name),
            )),
        }
    }

    // Fast path for `x = x + expr` when x holds a string: append to x's own
    // String instead of copying x, building a new string, and replacing the old
    // one. Copying makes a loop of appends quadratic; appending in place is
    // linear, because String grows its capacity by doubling.
    //
    // Returns None when the statement is not that shape or x is not a string,
    // so the normal path runs and reports its usual errors. When it does run, results and errors match the normal
    // path: x is read first, the right side is evaluated once, and a non-string
    // right side is the same `+` error.
    fn try_append_in_place(
        &mut self,
        name: &str,
        value: &Expr,
    ) -> Option<Result<(), RuntimeError>> {
        let Expr::Binary {
            left,
            operator,
            right,
        } = value
        else {
            return None;
        };
        if operator.token_type != TokenType::Plus
            || !matches!(left.as_ref(), Expr::Variable { name: left_name, .. } if left_name == name)
        {
            return None;
        }
        let scope = self.find_scope(name)?;
        if !matches!(scope.borrow().values.get(name), Some(Some(Value::Str(_)))) {
            return None;
        }

        let right = match self.evaluate(right) {
            Ok(value) => value,
            Err(error) => return Some(Err(error)),
        };
        let Value::Str(right) = right else {
            return Some(Err(RuntimeError::new(
                operator.line,
                "Operands must be two numbers or two strings.",
            )));
        };

        // Evaluating a right side that produced a string cannot have changed x:
        // only element literals run statements inside an expression, and an
        // element plus anything is an error. So x still holds the string
        // checked above.
        if let Some(Some(Value::Str(text))) = scope.borrow_mut().values.get_mut(name) {
            text.push_str(&right);
        }
        Some(Ok(()))
    }
}
