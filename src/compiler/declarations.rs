//! Lower top-level declaration blocks to functions before call validation.
use super::{lex, Parser, Token, TokenKind as K, Type};
use std::collections::{BTreeMap, BTreeSet};
type Params = Vec<(String, String)>;
#[derive(Clone)]
struct Signature {
    args: Params,
    result: String,
}
impl Signature {
    fn compatible(&self, other: &Self) -> bool {
        self.result == other.result
            && self
                .args
                .iter()
                .map(|x| &x.1)
                .eq(other.args.iter().map(|x| &x.1))
    }
    fn params(&self) -> String {
        self.args.iter().map(|(n, t)| format!(",{n}:{t}")).collect()
    }
}
#[derive(Default, Clone)]
struct Class {
    fields: Params,
    methods: BTreeMap<String, String>,
    bases: BTreeSet<String>,
}
fn emit(tokens: &mut Vec<Token>, text: &str) -> Result<(), String> {
    let mut part = lex(text)?;
    part.pop();
    tokens.extend(part);
    Ok(())
}
impl Parser {
    pub(super) fn word(&mut self, word: &str) -> bool {
        if matches!(self.kind(),K::Ident(x) if x==word) {
            self.take();
            true
        } else {
            false
        }
    }
    fn method_header(&mut self) -> Result<(String, Signature), String> {
        self.eat(K::Fn)?;
        let name = self.ident()?;
        self.eat(K::LParen)?;
        let mut args = Vec::new();
        if self.kind() != &K::RParen {
            loop {
                let n = self.ident()?;
                self.eat(K::Colon)?;
                args.push((n, self.ident()?));
                if self.kind() != &K::Comma {
                    break;
                }
                self.take();
            }
        }
        self.eat(K::RParen)?;
        self.eat(K::Minus)?;
        self.eat(K::Greater)?;
        Ok((
            name,
            Signature {
                args,
                result: self.ident()?,
            },
        ))
    }
    fn braced(&mut self) -> Result<Vec<Token>, String> {
        let start = self.pos;
        self.eat(K::LBrace)?;
        let mut depth = 1;
        while depth > 0 {
            match self.take() {
                K::LBrace => depth += 1,
                K::RBrace => depth -= 1,
                K::Eof => return Err("unterminated declaration".into()),
                _ => {}
            }
        }
        Ok(self.tokens[start..self.pos].to_vec())
    }
    pub(super) fn declarations(&mut self) -> Result<(), String> {
        if !self.tokens.iter().any(
            |t| matches!(&t.kind,K::Ident(x) if matches!(x.as_str(),"class"|"interface"|"module")),
        ) {
            return Ok(());
        }
        let mut classes = BTreeMap::<String, Class>::new();
        let mut contracts = BTreeMap::<String, BTreeMap<String, Signature>>::new();
        let mut signatures = BTreeMap::<String, Signature>::new();
        let mut modules = BTreeSet::new();
        let mut out = Vec::new();
        while self.kind() != &K::Eof {
            if matches!(self.kind(),K::Ident(x) if matches!(x.as_str(),"class"|"module"|"interface"))
                && !matches!(
                    self.tokens.get(self.pos + 1).map(|t| &t.kind),
                    Some(K::Ident(_))
                )
            {
                out.push(self.tokens[self.pos].clone());
                self.pos += 1;
                continue;
            }
            if self.word("module") {
                let name = self.ident()?;
                if name == "std" || classes.contains_key(&name) || !modules.insert(name.clone()) {
                    return Err(format!("invalid or duplicate module {name}"));
                }
                self.eat(K::LBrace)?;
                let start = out.len();
                let mut names = BTreeSet::new();
                while self.kind() != &K::RBrace {
                    self.eat(K::Fn)?;
                    let key = self.ident()?;
                    names.insert(key.clone());
                    emit(&mut out, "fn")?;
                    out.push(Token {
                        kind: K::Ident(format!("{name}::{key}")),
                        offset: self.tokens[self.pos - 1].offset,
                    });
                    while self.kind() != &K::LBrace {
                        if matches!(self.kind(), K::Eof | K::RBrace) {
                            return Err("missing module function body".into());
                        }
                        out.push(self.tokens[self.pos].clone());
                        self.pos += 1;
                    }
                    out.extend(self.braced()?);
                }
                self.take();
                for i in start + 1..out.len().saturating_sub(1) {
                    if out[i + 1].kind == K::LParen && out[i - 1].kind != K::Dot {
                        if let K::Ident(x) = &mut out[i].kind {
                            if names.contains(x) {
                                *x = format!("{name}::{x}");
                            }
                        }
                    }
                }
                continue;
            }
            if self.word("interface") {
                let name = self.ident()?;
                if modules.contains(&name)
                    || self.objects.contains_key(&name)
                    || Type::named(&name).is_some()
                {
                    return Err(format!("duplicate type {name}"));
                }
                self.eat(K::LBrace)?;
                let mut methods = BTreeMap::new();
                while self.kind() != &K::RBrace {
                    let (key, sig) = self.method_header()?;
                    self.eat(K::Semicolon)?;
                    if methods.insert(key.clone(), sig).is_some() {
                        return Err(format!("duplicate interface method {key}"));
                    }
                }
                self.take();
                self.objects.insert(name.clone(), Vec::new());
                contracts.insert(name, methods);
                continue;
            }
            if self.word("class") {
                let name = self.ident()?;
                if modules.contains(&name)
                    || self.objects.contains_key(&name)
                    || Type::named(&name).is_some()
                {
                    return Err(format!("duplicate type {name}"));
                }
                let mut class = if self.word("extends") {
                    let parent = self.ident()?;
                    classes
                        .get(&parent)
                        .cloned()
                        .ok_or_else(|| format!("unknown base class {parent}"))?
                } else {
                    Class::default()
                };
                if self.word("implements") {
                    loop {
                        let key = self.ident()?;
                        if !contracts.contains_key(&key) {
                            return Err(format!("unknown interface {key}"));
                        }
                        class.bases.insert(key);
                        if self.kind() != &K::Comma {
                            break;
                        }
                        self.take();
                    }
                }
                self.eat(K::LBrace)?;
                let mut own = BTreeSet::new();
                while self.kind() != &K::RBrace {
                    if self.kind() != &K::Fn {
                        let field = self.ident()?;
                        if field == "__class" || class.fields.iter().any(|(n, _)| n == &field) {
                            return Err(format!("invalid or duplicate field {field}"));
                        }
                        self.eat(K::Colon)?;
                        class.fields.push((field, self.ident()?));
                        self.eat(K::Semicolon)?;
                        continue;
                    }
                    let (key, sig) = self.method_header()?;
                    if !own.insert(key.clone())
                        || signatures
                            .get(&key)
                            .is_some_and(|old| !old.compatible(&sig))
                    {
                        return Err(format!("duplicate or incompatible method {key}"));
                    }
                    let internal = format!("{name}::{key}");
                    emit(&mut out, "fn")?;
                    out.push(Token {
                        kind: K::Ident(internal.clone()),
                        offset: self.tokens[self.pos].offset,
                    });
                    emit(
                        &mut out,
                        &format!("(self:{name}{}) -> {}", sig.params(), sig.result),
                    )?;
                    out.extend(self.braced()?);
                    signatures.insert(key.clone(), sig);
                    class.methods.insert(key, internal);
                }
                self.take();
                for base in &class.bases {
                    if let Some(contract) = contracts.get(base) {
                        for (key, sig) in contract {
                            if !class.methods.contains_key(key) || !signatures[key].compatible(sig)
                            {
                                return Err(format!("{name} must implement {base}.{key}"));
                            }
                        }
                    }
                }
                class.bases.insert(name.clone());
                self.objects.insert(name.clone(), Vec::new());
                for base in &class.bases {
                    self.objects.get_mut(base).unwrap().push(name.clone());
                }
                let args = class
                    .fields
                    .iter()
                    .map(|(f, t)| format!("{f}:{t}"))
                    .collect::<Vec<_>>()
                    .join(",");
                emit(&mut out,&format!("fn {name}({args})->{name}{{let __object=put(map(),\"__class\",\"{name}\");"))?;
                for (field, _) in &class.fields {
                    emit(
                        &mut out,
                        &format!("__object=put(__object,\"{field}\",{field});"),
                    )?;
                }
                emit(&mut out, "return __object;}")?;
                classes.insert(name, class);
                continue;
            }
            if self.kind() == &K::LBrace {
                out.extend(self.braced()?);
            } else {
                out.push(self.tokens[self.pos].clone());
                self.pos += 1;
            }
        }
        for (key, sig) in signatures {
            let args: String = sig.args.iter().map(|(n, _)| format!(",{n}")).collect();
            emit(
                &mut out,
                &format!("fn {key}(self:map{})->{}{{", sig.params(), sig.result),
            )?;
            for (name, class) in &classes {
                if let Some(method) = class.methods.get(&key) {
                    emit(&mut out, &format!("if(self.__class==\"{name}\"){{return "))?;
                    out.push(Token {
                        kind: K::Ident(method.clone()),
                        offset: 0,
                    });
                    emit(&mut out, &format!("(self{args});}}"))?;
                }
            }
            emit(&mut out, "throw \"unknown method receiver\";}")?;
        }
        out.push(self.tokens[self.pos].clone());
        self.tokens = out;
        self.modules = modules;
        self.pos = 0;
        Ok(())
    }
}
