mod declarations;
mod optimize;
mod types;
use crate::lexer::{lex, Token, TokenKind};
use std::collections::HashMap;
use types::Signature;
pub use types::Type;
#[derive(Debug, Clone)]
pub struct MatchArm {
    pub tag: Option<String>,
    pub binding: Option<(usize, Type)>,
    pub body: Vec<Instruction>,
}
#[derive(Debug, Clone)]
pub enum Instruction {
    Variant(String),
    Match(Vec<MatchArm>),
    Const(i64),
    Float(f64),
    Neg,
    Array(usize),
    Text(String),
    Bool(bool),
    Offset(usize),
    Breakpoint(usize, std::sync::Arc<[String]>),
    Load(usize),
    Store(usize),
    Reassign(usize),
    Check {
        expected: Type,
        parameter: Option<usize>,
        label: String,
    },
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Print,
    Pop,
    Submit(std::sync::Arc<Vec<Instruction>>),
    Attempt(Vec<Instruction>),
    Catch(usize, Vec<Instruction>),
    Closure(usize, usize, std::sync::Arc<Vec<Instruction>>),
    Invoke(usize, usize),
    Wait,
    Jump(usize),
    JumpIfFalse(usize),
    Call(String, usize),
    Return,
    DefineFunction(String, Vec<String>, Vec<Instruction>),
    Halt,
}
pub fn compile(source: &str) -> Result<Vec<Instruction>, String> {
    compile_mode(source, false, &[])
}
pub fn compile_strict(source: &str) -> Result<Vec<Instruction>, String> {
    compile_mode(source, true, &[])
}
pub fn compile_debug(source: &str, lines: &[usize]) -> Result<Vec<Instruction>, String> {
    compile_mode(source, false, lines)
}
fn compile_mode(source: &str, strict: bool, lines: &[usize]) -> Result<Vec<Instruction>, String> {
    let debug = if lines.is_empty() {
        None
    } else {
        let breaks: std::collections::BTreeSet<_> = lines.iter().copied().collect();
        let starts: Vec<_> = std::iter::once(0)
            .chain(
                source
                    .chars()
                    .enumerate()
                    .filter_map(|(i, c)| (c == '\n').then_some(i + 1)),
            )
            .collect();
        Some((starts, breaks))
    };
    Parser {
        debug,
        records: HashMap::new(),
        objects: HashMap::new(),
        modules: Default::default(),
        generics: Vec::new(),
        variables: Vec::new(),
        annotations: Vec::new(),
        result: Type::Any,
        has_types: false,
        enums: HashMap::new(),
        tokens: lex(source)?,
        pos: 0,
        locals: Vec::new(),
        scopes: Vec::new(),
        code: Vec::new(),
        loops: Vec::new(),
    }
    .program(strict)
}

struct Parser {
    debug: Option<(Vec<usize>, std::collections::BTreeSet<usize>)>,
    objects: HashMap<String, Vec<String>>,
    modules: std::collections::BTreeSet<String>,
    records: HashMap<String, Type>,
    generics: Vec<String>,
    variables: Vec<Type>,
    annotations: Vec<Type>,
    result: Type,
    has_types: bool,
    enums: HashMap<String, HashMap<String, Option<Type>>>,
    tokens: Vec<Token>,
    pos: usize,
    locals: Vec<String>,
    scopes: Vec<Vec<String>>,
    code: Vec<Instruction>,
    loops: Vec<Vec<usize>>,
}
impl Parser {
    fn kind(&self) -> &TokenKind {
        &self.tokens[self.pos].kind
    }
    fn take(&mut self) -> TokenKind {
        let kind = self.tokens[self.pos].kind.clone();
        self.pos += 1;
        kind
    }
    fn eat(&mut self, expected: TokenKind) -> Result<(), String> {
        let actual = self.take();
        if std::mem::discriminant(&actual) == std::mem::discriminant(&expected) {
            Ok(())
        } else {
            Err(format!("expected {expected:?}, got {actual:?}"))
        }
    }
    fn ident(&mut self) -> Result<String, String> {
        match self.take() {
            TokenKind::Ident(name) => Ok(name),
            other => Err(format!("expected identifier, got {other:?}")),
        }
    }
    fn lookup(&self, name: &str) -> Option<usize> {
        self.locals.iter().rposition(|local| local == name)
    }
    fn enter_scope(&mut self) {
        self.scopes.push(Vec::new());
    }
    fn leave_scope(&mut self) {
        if let Some(names) = self.scopes.pop() {
            for name in names.into_iter().rev() {
                if self.locals.last() == Some(&name) {
                    self.locals.pop();
                    self.annotations.pop();
                }
            }
        }
    }
    fn declare(&mut self, name: String) -> Result<usize, String> {
        let scope = self
            .scopes
            .last_mut()
            .ok_or("internal compiler error: missing scope")?;
        if scope.contains(&name) {
            return Err(format!("duplicate local '{name}' in the same scope"));
        }
        let slot = self.locals.len();
        scope.push(name.clone());
        self.locals.push(name);
        self.annotations.push(Type::Any);
        Ok(slot)
    }
    fn annotation(&mut self) -> Result<Type, String> {
        if *self.kind() != TokenKind::Colon {
            return Ok(Type::Any);
        }
        self.take();
        self.type_name()
    }
    fn type_parameters(&mut self) -> Result<(), String> {
        self.generics.clear();
        self.variables.clear();
        self.annotations.clear();
        if *self.kind() == TokenKind::Less {
            self.take();
            loop {
                let g = self.ident()?;
                if Type::named(&g).is_some()
                    || self.generics.contains(&g)
                    || self.records.contains_key(&g)
                {
                    return Err(format!("invalid or duplicate type parameter '{g}'"));
                }
                let i = self.generics.len();
                let var = if *self.kind() == TokenKind::Colon {
                    self.take();
                    let bound = self.ident()?;
                    match bound.as_str() {
                        "number" => Type::Numeric(i),
                        "scalar" => Type::Scalar(i),
                        _ => return Err(format!("unknown type bound '{bound}'")),
                    }
                } else {
                    Type::Var(i)
                };
                self.variables.push(var);
                self.generics.push(g);
                if *self.kind() != TokenKind::Comma {
                    break;
                }
                self.take();
            }
            self.eat(TokenKind::Greater)?;
        }

        Ok(())
    }
    fn check_generics(&self, name: &str) -> Result<(), String> {
        for (index, g) in self.generics.iter().enumerate() {
            if !self.annotations.iter().any(|t| t.uses(index)) {
                return Err(format!(
                    "cannot infer type parameter '{g}' in '{name}' from arguments"
                ));
            }
        }

        Ok(())
    }
    fn type_name(&mut self) -> Result<Type, String> {
        self.nested_type(0)
    }
    fn nested_type(&mut self, depth: usize) -> Result<Type, String> {
        if depth >= 32 {
            return Err("type nesting exceeds 32 levels".into());
        }
        self.has_types = true;
        let name = self.ident()?;
        let mut args = Vec::new();
        if *self.kind() == TokenKind::Less {
            self.take();
            loop {
                args.push(self.nested_type(depth + 1)?);
                if *self.kind() != TokenKind::Comma {
                    break;
                }
                self.take();
            }
            // In an annotation the closing angle may touch the assignment.
            if *self.kind() == TokenKind::GreaterEqual {
                self.tokens[self.pos].kind = TokenKind::Equal;
                self.tokens[self.pos].offset += 1;
            } else {
                self.eat(TokenKind::Greater)?;
            }
        }
        if let Some(record) = self.records.get(&name) {
            return record.instantiate(&args);
        }
        if name == "array" && args.len() == 1 {
            return Ok(Type::List(args.remove(0).into()));
        }
        if !args.is_empty() {
            return Err(format!("invalid type arguments for '{name}'"));
        }
        if let Some(tags) = self.objects.get(&name) {
            return Ok(Type::Object(name, tags.clone()));
        }
        Type::named(&name)
            .or_else(|| {
                self.generics
                    .iter()
                    .position(|s| *s == name)
                    .map(|i| self.variables[i].clone())
            })
            .ok_or_else(|| format!("unknown type '{name}'"))
    }
    fn guard(&mut self, expected: Type, parameter: Option<usize>, label: &str) {
        if expected != Type::Any {
            self.code.push(Instruction::Check {
                expected,
                parameter,
                label: label.into(),
            });
        }
    }
    fn program(mut self, strict: bool) -> Result<Vec<Instruction>, String> {
        self.declarations()?;
        let mut signatures = HashMap::new();
        let mut functions: HashMap<String, usize> = crate::stdlib::BUILTINS
            .iter()
            .map(|(name, n)| (name.to_string(), *n))
            .collect();
        functions.insert("@throw".into(), 1);
        let mut definitions = Vec::new();
        while *self.kind() != TokenKind::Eof {
            if matches!(self.kind(),TokenKind::Ident(s) if s=="enum") {
                self.take();
                let name = self.ident()?;
                self.eat(TokenKind::LBrace)?;
                self.generics.clear();
                self.variables.clear();
                let mut variants = HashMap::new();
                loop {
                    let variant = self.ident()?;
                    if variants.contains_key(&variant) {
                        return Err(format!("duplicate variant {variant}"));
                    }
                    let payload = if *self.kind() == TokenKind::LParen {
                        self.take();
                        let ty = self.type_name()?;
                        self.eat(TokenKind::RParen)?;
                        if matches!(ty, Type::Task | Type::Closure) {
                            return Err("enum payload must be serializable".into());
                        }
                        Some(ty)
                    } else {
                        None
                    };
                    variants.insert(variant, payload);
                    if *self.kind() != TokenKind::Comma {
                        break;
                    }
                    self.take();
                }
                self.eat(TokenKind::RBrace)?;
                if self.enums.insert(name.clone(), variants).is_some() {
                    return Err(format!("duplicate enum {name}"));
                }
                continue;
            }
            if *self.kind() == TokenKind::Struct {
                self.take();
                let name = self.ident()?;
                self.type_parameters()?;
                self.eat(TokenKind::LBrace)?;
                let mut fields = Vec::new();
                let mut body = vec![Instruction::Call("map".into(), 0)];
                while *self.kind() != TokenKind::RBrace {
                    let field = self.ident()?;
                    if fields.contains(&field) {
                        return Err(format!("duplicate field {field}"));
                    }
                    let ty = self.annotation()?;
                    if ty != Type::Any {
                        body.push(Instruction::Check {
                            expected: ty.clone(),
                            parameter: Some(fields.len()),
                            label: format!("{name}.{field}"),
                        });
                    }
                    self.annotations.push(ty);
                    body.extend([
                        Instruction::Text(field.clone()),
                        Instruction::Load(fields.len()),
                        Instruction::Call("put".into(), 3),
                    ]);
                    fields.push(field);
                    if *self.kind() != TokenKind::Comma {
                        break;
                    }
                    self.take();
                }
                self.eat(TokenKind::RBrace)?;
                if name == "main" || functions.insert(name.clone(), fields.len()).is_some() {
                    return Err(format!("invalid or duplicate struct {name}"));
                }
                self.check_generics(&name)?;
                if !self.generics.is_empty() || self.annotations.iter().any(|ty| *ty != Type::Any) {
                    if Type::named(&name).is_some() || self.generics.contains(&name) {
                        return Err(format!("invalid struct type '{name}'"));
                    }
                    let record = Type::record(&name, &self.variables, &fields, &self.annotations);
                    self.records.insert(name.clone(), record.clone());
                    signatures.insert(
                        name.clone(),
                        Signature {
                            params: self.annotations.clone(),
                            result: record,
                        },
                    );
                }
                body.push(Instruction::Return);
                definitions.push(Instruction::DefineFunction(name, fields, body));
                continue;
            }
            let asynchronous = self.word("async");
            self.eat(TokenKind::Fn)?;
            let name = self.ident()?;
            self.type_parameters()?;
            self.eat(TokenKind::LParen)?;
            let mut params = Vec::new();
            if *self.kind() != TokenKind::RParen {
                loop {
                    let param = self.ident()?;
                    if params.contains(&param) {
                        return Err(format!(
                            "duplicate parameter '{param}' in function '{name}'"
                        ));
                    }
                    let ty = self.annotation()?;
                    self.annotations.push(ty);
                    params.push(param);
                    if *self.kind() != TokenKind::Comma {
                        break;
                    }
                    self.take();
                }
            }
            self.eat(TokenKind::RParen)?;
            self.result = if *self.kind() == TokenKind::Minus {
                self.take();
                self.eat(TokenKind::Greater)?;
                self.type_name()?
            } else {
                Type::Any
            };
            self.check_generics(&name)?;
            signatures.insert(
                name.clone(),
                Signature {
                    params: self.annotations.clone(),
                    result: if asynchronous {
                        Type::Task
                    } else {
                        self.result.clone()
                    },
                },
            );
            self.eat(TokenKind::LBrace)?;
            if functions.insert(name.clone(), params.len()).is_some() {
                return Err(format!("duplicate function '{name}'"));
            }
            self.locals = params.clone();
            self.scopes = vec![params.clone()];
            self.code.clear();
            for (i, p) in params.iter().enumerate() {
                self.guard(self.annotations[i].clone(), Some(i), p);
            }
            self.loops.clear();
            while *self.kind() != TokenKind::RBrace && *self.kind() != TokenKind::Eof {
                self.statement()?;
            }
            self.eat(TokenKind::RBrace)?;
            self.code.push(Instruction::Const(0));
            self.guard(self.result.clone(), None, "implicit return");
            self.code.push(Instruction::Return);
            let body = std::mem::take(&mut self.code);
            if asynchronous {
                if name == "main" {
                    return Err("main cannot be async".into());
                }
                // Submit evaluated arguments once, using the existing native worker ABI.
                let inner = format!("$async_{name}");
                signatures.insert(
                    inner.clone(),
                    Signature {
                        params: self.annotations.clone(),
                        result: self.result.clone(),
                    },
                );
                functions.insert(inner.clone(), params.len());
                let mut task: Vec<_> = (0..params.len()).map(Instruction::Load).collect();
                task.push(Instruction::Call(inner.clone(), params.len()));
                task.push(Instruction::Halt);
                definitions.push(Instruction::DefineFunction(inner, params.clone(), body));
                definitions.push(Instruction::DefineFunction(
                    name,
                    params,
                    vec![Instruction::Submit(task.into()), Instruction::Return],
                ));
            } else {
                definitions.push(Instruction::DefineFunction(name, params, body));
            }
            self.locals.clear();
            self.scopes.clear();
        }
        if !functions.contains_key("main") {
            return Err("missing fn main()".into());
        }
        if functions["main"] != 0 {
            return Err("main function must not take parameters".into());
        }
        for definition in &definitions {
            if let Instruction::DefineFunction(name, _, body) = definition {
                Self::validate_calls(body, &functions, name)?;
            }
        }
        for def in &mut definitions {
            if let Instruction::DefineFunction(_, _, body) = def {
                optimize::optimize(body);
            }
        }
        if self.has_types || strict {
            types::check(&definitions, &mut signatures, strict)?;
        }
        // Preserve the original VM and JIT store pattern once lexical checks finish.
        for def in &mut definitions {
            if let Instruction::DefineFunction(_, _, body) = def {
                for op in body {
                    if let Instruction::Reassign(slot) = op {
                        *op = Instruction::Store(*slot);
                    }
                }
            }
        }
        Ok(definitions)
    }
    fn validate_calls(
        code: &[Instruction],
        functions: &HashMap<String, usize>,
        owner: &str,
    ) -> Result<(), String> {
        for instruction in code {
            match instruction {
                Instruction::Call(name, argc) => {
                    let expected = functions.get(name).ok_or_else(|| {
                        format!("function '{owner}' calls unknown function '{name}'")
                    })?;
                    if expected != argc {
                        return Err(format!(
                            "function '{name}' expects {expected} argument(s), got {argc}"
                        ));
                    }
                }
                Instruction::Match(arms) => {
                    for arm in arms {
                        Self::validate_calls(&arm.body, functions, owner)?;
                    }
                }
                Instruction::Submit(body) | Instruction::Closure(_, _, body) => {
                    Self::validate_calls(body, functions, owner)?
                }
                Instruction::Attempt(body) | Instruction::Catch(_, body) => {
                    Self::validate_calls(body, functions, owner)?
                }
                _ => {}
            }
        }
        Ok(())
    }
    fn block(&mut self) -> Result<(), String> {
        self.eat(TokenKind::LBrace)?;
        self.enter_scope();
        while *self.kind() != TokenKind::RBrace && *self.kind() != TokenKind::Eof {
            self.statement()?;
        }
        self.eat(TokenKind::RBrace)?;
        self.leave_scope();
        Ok(())
    }
    fn statement(&mut self) -> Result<(), String> {
        if let Some((starts, breaks)) = &self.debug {
            let line = starts.partition_point(|p| *p <= self.tokens[self.pos].offset);
            if breaks.contains(&line) {
                self.code
                    .push(Instruction::Breakpoint(line, self.locals.clone().into()));
            }
        }
        match self.take() {
            TokenKind::Let => {
                let name = self.ident()?;
                let ty = self.annotation()?;
                self.eat(TokenKind::Equal)?;
                self.expression(0)?;
                self.guard(ty.clone(), None, &name);
                let slot = self.declare(name)?;
                self.annotations[slot] = ty;
                self.code.push(Instruction::Store(slot));
                self.eat(TokenKind::Semicolon)
            }
            TokenKind::Ident(name) if name == "throw" && *self.kind() != TokenKind::Equal => {
                self.expression(0)?;
                self.eat(TokenKind::Semicolon)?;
                self.code.push(Instruction::Call("@throw".into(), 1));
                self.code.push(Instruction::Return);
                Ok(())
            }
            TokenKind::Ident(name) => {
                self.eat(TokenKind::Equal)?;
                let slot = self.lookup(&name).ok_or_else(|| {
                    format!(
                        "assignment to unknown variable '{name}' at offset {}",
                        self.tokens[self.pos - 2].offset
                    )
                })?;
                self.expression(0)?;
                self.guard(self.annotations[slot].clone(), None, &name);
                self.code.push(Instruction::Reassign(slot));
                self.eat(TokenKind::Semicolon)
            }
            TokenKind::Print => {
                self.eat(TokenKind::LParen)?;
                self.expression(0)?;
                self.eat(TokenKind::RParen)?;
                self.eat(TokenKind::Semicolon)?;
                self.code.push(Instruction::Print);
                Ok(())
            }
            TokenKind::If => self.if_statement(),
            TokenKind::While => self.while_statement(),
            TokenKind::Break => {
                self.eat(TokenKind::Semicolon)?;
                let jumps = self.loops.last_mut().ok_or("'break' used outside a loop")?;
                jumps.push(self.code.len());
                self.code.push(Instruction::Jump(usize::MAX));
                Ok(())
            }
            TokenKind::Continue => {
                self.eat(TokenKind::Semicolon)?;
                let jumps = self
                    .loops
                    .last_mut()
                    .ok_or("'continue' used outside a loop")?;
                jumps.push(usize::MAX - self.code.len());
                self.code.push(Instruction::Jump(usize::MAX));
                Ok(())
            }
            TokenKind::Return => {
                self.expression(0)?;
                self.eat(TokenKind::Semicolon)?;
                self.guard(self.result.clone(), None, "return");
                self.code.push(Instruction::Return);
                Ok(())
            }
            other => Err(format!("unsupported statement {other:?}")),
        }
    }
    fn if_statement(&mut self) -> Result<(), String> {
        self.eat(TokenKind::LParen)?;
        self.expression(0)?;
        self.eat(TokenKind::RParen)?;
        let branch = self.code.len();
        self.code.push(Instruction::JumpIfFalse(usize::MAX));
        self.block()?;
        if *self.kind() == TokenKind::Else {
            self.take();
            let end_jump = self.code.len();
            self.code.push(Instruction::Jump(usize::MAX));
            let else_start = self.code.len();
            self.code[branch] = Instruction::JumpIfFalse(else_start);
            if *self.kind() == TokenKind::If {
                self.take();
                self.if_statement()?;
            } else {
                self.block()?;
            }
            let end = self.code.len();
            self.code[end_jump] = Instruction::Jump(end);
        } else {
            let end = self.code.len();
            self.code[branch] = Instruction::JumpIfFalse(end);
        }
        Ok(())
    }
    fn while_statement(&mut self) -> Result<(), String> {
        let condition = self.code.len();
        self.eat(TokenKind::LParen)?;
        self.expression(0)?;
        self.eat(TokenKind::RParen)?;
        let exit = self.code.len();
        self.code.push(Instruction::JumpIfFalse(usize::MAX));
        self.loops.push(Vec::new());
        self.block()?;
        self.code.push(Instruction::Jump(condition));
        let end = self.code.len();
        self.code[exit] = Instruction::JumpIfFalse(end);
        for encoded in self.loops.pop().unwrap_or_default() {
            if encoded == usize::MAX {
                continue;
            }
            if encoded > usize::MAX / 2 {
                let at = usize::MAX - encoded;
                self.code[at] = Instruction::Jump(condition);
            } else {
                self.code[encoded] = Instruction::Jump(end);
            }
        }
        Ok(())
    }
    fn closure_type(&self, ty: &Type) -> Result<(), String> {
        if (0..self.variables.len()).any(|i| ty.uses(i)) {
            return Err("closure annotations require concrete types".into());
        }
        Ok(())
    }
    // Preserve calls to user-defined functions named match.
    fn starts_match(&self) -> bool {
        if matches!(self.kind(), TokenKind::Ident(_)) {
            return true;
        }
        if self.kind() != &TokenKind::LParen {
            return false;
        }
        let mut depth = 0;
        for (i, t) in self.tokens.iter().enumerate().skip(self.pos) {
            match t.kind {
                TokenKind::LParen => depth += 1,
                TokenKind::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        return self
                            .tokens
                            .get(i + 1)
                            .is_some_and(|t| t.kind == TokenKind::LBrace);
                    }
                }
                _ => {}
            }
        }
        false
    }
    fn match_expression(&mut self) -> Result<(), String> {
        self.expression(0)?;
        self.eat(TokenKind::LBrace)?;
        let mut arms = Vec::new();
        let mut owner = None;
        let mut used = std::collections::HashSet::new();
        let mut wildcard = false;
        while *self.kind() != TokenKind::RBrace {
            if wildcard {
                return Err("wildcard must be the last match arm".into());
            }
            let name = self.ident()?;
            self.enter_scope();
            let (tag, binding) = if name == "_" {
                wildcard = true;
                (None, None)
            } else {
                if owner.get_or_insert(name.clone()) != &name {
                    return Err("mixed enum types in match".into());
                }
                self.eat(TokenKind::Dot)?;
                let field = self.ident()?;
                let ty = self
                    .enums
                    .get(&name)
                    .and_then(|v| v.get(&field))
                    .cloned()
                    .ok_or_else(|| format!("unknown variant {name}.{field}"))?;
                if !used.insert(field.clone()) {
                    return Err(format!("duplicate arm {name}.{field}"));
                }
                let binding = if let Some(ty) = ty {
                    self.eat(TokenKind::LParen)?;
                    let local = self.ident()?;
                    self.eat(TokenKind::RParen)?;
                    Some((self.declare(local)?, ty))
                } else {
                    None
                };
                (Some(format!("{name}.{field}")), binding)
            };
            self.eat(TokenKind::Equal)?;
            self.eat(TokenKind::Greater)?;
            let outer = std::mem::take(&mut self.code);
            self.expression(0)?;
            self.code.push(Instruction::Halt);
            let body = std::mem::replace(&mut self.code, outer);
            self.leave_scope();
            arms.push(MatchArm { tag, binding, body });
            if *self.kind() != TokenKind::Comma {
                break;
            }
            self.take();
        }
        self.eat(TokenKind::RBrace)?;
        if !wildcard {
            let name = owner.ok_or("empty match")?;
            if used.len() != self.enums[&name].len() {
                return Err(format!("non-exhaustive match for {name}"));
            }
        }
        self.code.push(Instruction::Match(arms));
        Ok(())
    }
    fn expression_block(&mut self) -> Result<Vec<Instruction>, String> {
        self.eat(TokenKind::LBrace)?;
        let outer = std::mem::take(&mut self.code);
        self.expression(0)?;
        self.eat(TokenKind::RBrace)?;
        self.code.push(Instruction::Halt);
        Ok(std::mem::replace(&mut self.code, outer))
    }
    fn expression(&mut self, min_precedence: u8) -> Result<(), String> {
        match self.take() {
            TokenKind::Float(n) => self.code.push(Instruction::Float(n)),
            TokenKind::Minus => {
                self.expression(4)?;
                self.code.push(Instruction::Neg);
            }
            TokenKind::LBracket => {
                let mut count = 0;
                while *self.kind() != TokenKind::RBracket {
                    self.expression(0)?;
                    count += 1;
                    if *self.kind() != TokenKind::Comma {
                        break;
                    }
                    self.take();
                }
                self.eat(TokenKind::RBracket)?;
                self.code.push(Instruction::Array(count));
            }
            TokenKind::Text(s) => self.code.push(Instruction::Text(s)),
            TokenKind::Bool(b) => self.code.push(Instruction::Bool(b)),
            TokenKind::Number(value) => self.code.push(Instruction::Const(value)),
            TokenKind::Fn => {
                self.eat(TokenKind::LParen)?;
                let captures = self.locals.len();
                let mut checks = Vec::new();
                self.enter_scope();
                if *self.kind() != TokenKind::RParen {
                    loop {
                        let p = self.ident()?;
                        let ty = self.annotation()?;
                        self.closure_type(&ty)?;
                        let slot = self.declare(p.clone())?;
                        if ty != Type::Any {
                            checks.push(Instruction::Check {
                                expected: ty,
                                parameter: Some(slot),
                                label: p,
                            });
                        }
                        if *self.kind() != TokenKind::Comma {
                            break;
                        }
                        self.take();
                    }
                }
                let argc = self.locals.len() - captures;
                self.eat(TokenKind::RParen)?;
                let ret = if *self.kind() == TokenKind::Minus {
                    self.take();
                    self.eat(TokenKind::Greater)?;
                    let ty = self.type_name()?;
                    self.closure_type(&ty)?;
                    ty
                } else {
                    Type::Any
                };
                let mut body = self.expression_block()?;
                if ret != Type::Any {
                    body.insert(
                        body.len() - 1,
                        Instruction::Check {
                            expected: ret,
                            parameter: None,
                            label: "closure return".into(),
                        },
                    );
                }
                checks.append(&mut body);
                self.leave_scope();
                self.code
                    .push(Instruction::Closure(captures, argc, checks.into()));
            }
            TokenKind::Ident(name)
                if name == "await"
                    && matches!(self.kind(), TokenKind::Ident(_) | TokenKind::LParen)
                    && self.lookup("await").is_none() =>
            {
                self.expression(4)?;
                self.code.push(Instruction::Wait);
            }
            TokenKind::Ident(name) if name == "match" && self.starts_match() => {
                self.match_expression()?
            }
            TokenKind::Ident(name)
                if *self.kind() == TokenKind::LBrace
                    && matches!(name.as_str(), "async" | "await" | "try") =>
            {
                let body = self.expression_block()?;
                match name.as_str() {
                    "async" => self.code.push(Instruction::Submit(body.into())),
                    "try" => {
                        self.code.push(Instruction::Attempt(body));
                        if self.word("catch") {
                            self.eat(TokenKind::LParen)?;
                            let key = self.ident()?;
                            self.eat(TokenKind::RParen)?;
                            self.enter_scope();
                            let slot = self.declare(key)?;
                            let handler = self.expression_block()?;
                            self.leave_scope();
                            self.code.push(Instruction::Catch(slot, handler));
                        }
                    }
                    _ => {
                        self.code.extend(
                            body.into_iter()
                                .take_while(|i| !matches!(i, Instruction::Halt)),
                        );
                        self.code.push(Instruction::Wait);
                    }
                }
            }
            TokenKind::Ident(name)
                if self.lookup(&name).is_none()
                    && self.enums.contains_key(&name)
                    && *self.kind() == TokenKind::Dot =>
            {
                self.take();
                let field = self.ident()?;
                let tag = format!("{name}.{field}");
                let payload = self.enums[&name]
                    .get(&field)
                    .cloned()
                    .ok_or_else(|| format!("unknown variant {tag}"))?;
                if let Some(ty) = payload {
                    self.eat(TokenKind::LParen)?;
                    self.expression(0)?;
                    self.eat(TokenKind::RParen)?;
                    self.guard(ty, None, &tag);
                    self.code.push(Instruction::Variant(tag));
                } else {
                    self.code.push(Instruction::Text(tag));
                }
            }
            TokenKind::Ident(mut name) => {
                if self.modules.contains(&name)
                    && self.lookup(&name).is_none()
                    && *self.kind() == TokenKind::Dot
                {
                    self.take();
                    name = format!("{name}::{}", self.ident()?);
                }
                if name == "std" && self.lookup(&name).is_none() && *self.kind() == TokenKind::Dot {
                    self.take();
                    let module = self.ident()?;
                    self.eat(TokenKind::Dot)?;
                    let function = self.ident()?;
                    name = format!("std.{module}.{function}");
                }
                if *self.kind() == TokenKind::LParen {
                    self.take();
                    let mut argc = 0;
                    if *self.kind() != TokenKind::RParen {
                        loop {
                            self.expression(0)?;
                            argc += 1;
                            if *self.kind() != TokenKind::Comma {
                                break;
                            }
                            self.take();
                        }
                    }
                    self.eat(TokenKind::RParen)?;
                    if let Some(slot) = self.lookup(&name) {
                        self.code.push(Instruction::Invoke(slot, argc));
                    } else {
                        self.code.push(Instruction::Call(name, argc));
                    }
                } else {
                    let slot = self.lookup(&name).ok_or_else(|| {
                        format!(
                            "unknown variable '{name}' at offset {}",
                            self.tokens[self.pos - 1].offset
                        )
                    })?;
                    self.code.push(Instruction::Load(slot));
                }
            }
            TokenKind::LParen => {
                self.expression(0)?;
                self.eat(TokenKind::RParen)?;
            }
            TokenKind::Worker => {
                self.eat(TokenKind::Dot)?;
                match self.take() {
                    TokenKind::Submit => {
                        self.eat(TokenKind::LBrace)?;
                        let outer_code = std::mem::take(&mut self.code);
                        self.expression(0)?;
                        let mut task_code = std::mem::replace(&mut self.code, outer_code);
                        task_code.push(Instruction::Halt);
                        self.eat(TokenKind::RBrace)?;
                        self.code.push(Instruction::Submit(task_code.into()));
                    }
                    TokenKind::Wait => {
                        self.eat(TokenKind::LParen)?;
                        self.expression(0)?;
                        self.eat(TokenKind::RParen)?;
                        self.code.push(Instruction::Wait);
                    }
                    other => return Err(format!("expected submit or wait, got {other:?}")),
                }
            }
            other => return Err(format!("expected expression, got {other:?}")),
        }
        loop {
            if *self.kind() == TokenKind::LBracket || *self.kind() == TokenKind::Dot {
                if self.take() == TokenKind::Dot {
                    let key = self.ident()?;
                    // The receiver is already on the stack as argument zero.
                    if *self.kind() == TokenKind::LParen {
                        self.take();
                        let mut argc = 1;
                        if *self.kind() != TokenKind::RParen {
                            loop {
                                self.expression(0)?;
                                argc += 1;
                                if *self.kind() != TokenKind::Comma {
                                    break;
                                }
                                self.take();
                            }
                        }
                        self.eat(TokenKind::RParen)?;
                        self.code.push(Instruction::Call(key, argc));
                        continue;
                    }
                    self.code.push(Instruction::Text(key));
                } else {
                    self.expression(0)?;
                    self.eat(TokenKind::RBracket)?;
                }
                self.code.push(Instruction::Call("get".into(), 2));
                continue;
            }
            let (precedence, op) = match self.kind() {
                TokenKind::EqualEqual => (1, Some(Instruction::Eq)),
                TokenKind::BangEqual => (1, Some(Instruction::Ne)),
                TokenKind::Less => (1, Some(Instruction::Lt)),
                TokenKind::LessEqual => (1, Some(Instruction::Le)),
                TokenKind::Greater => (1, Some(Instruction::Gt)),
                TokenKind::GreaterEqual => (1, Some(Instruction::Ge)),
                TokenKind::Plus => (2, Some(Instruction::Add)),
                TokenKind::Minus => (2, Some(Instruction::Sub)),
                TokenKind::Star => (3, Some(Instruction::Mul)),
                TokenKind::Slash => (3, Some(Instruction::Div)),
                _ => (0, None),
            };
            if precedence == 0 || precedence < min_precedence {
                break;
            }
            let offset = self.tokens[self.pos].offset;
            self.take();
            self.expression(precedence + 1)?;
            self.code.push(Instruction::Offset(offset));
            self.code.push(op.expect("operator was matched"));
        }
        Ok(())
    }
}
