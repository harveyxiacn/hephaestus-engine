//! Expression language of `.hephspec` (`waitUntil`, `assert.expr`, `query`).
//!
//! Literals (numbers, `'str'`/`"str"`, `true`/`false`/`null`, `[a, b]`),
//! dotted names resolved by an [`Env`], member and index access, calls
//! (`distance`, `length`, `abs`, `min`, `max`, `sqrt`, `floor`, `ceil`,
//! `round`, `len`, `approx`), unary `! -`, `* / %`, `+ -`, comparisons,
//! `== !=`, and short-circuit `&& ||`.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Val {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<Val>),
    Map(BTreeMap<String, Val>),
}
impl Val {
    pub fn truthy(&self) -> bool {
        match self {
            Val::Null => false,
            Val::Bool(b) => *b,
            Val::Num(n) => *n != 0.,
            Val::Str(s) => !s.is_empty(),
            Val::List(l) => !l.is_empty(),
            Val::Map(m) => !m.is_empty(),
        }
    }
    pub fn vec3(v: [f32; 3]) -> Self {
        Val::List(v.iter().map(|x| Val::Num(f64::from(*x))).collect())
    }
    pub fn from_json(v: &serde_json::Value) -> Self {
        match v {
            serde_json::Value::Null => Val::Null,
            serde_json::Value::Bool(b) => Val::Bool(*b),
            serde_json::Value::Number(n) => Val::Num(n.as_f64().unwrap_or(0.)),
            serde_json::Value::String(s) => Val::Str(s.clone()),
            serde_json::Value::Array(a) => Val::List(a.iter().map(Val::from_json).collect()),
            serde_json::Value::Object(o) => Val::Map(
                o.iter()
                    .map(|(k, v)| (k.clone(), Val::from_json(v)))
                    .collect(),
            ),
        }
    }
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }
    fn nums(&self) -> Option<Vec<f64>> {
        match self {
            Val::List(l) => l
                .iter()
                .map(|x| match x {
                    Val::Num(n) => Some(*n),
                    _ => None,
                })
                .collect(),
            _ => None,
        }
    }
    /// Member access on maps and numeric vectors (`x`/`y`/`z`/`w`, `length`).
    pub fn member(&self, name: &str) -> Option<Val> {
        match self {
            Val::Map(m) => m.get(name).cloned(),
            Val::List(l) => {
                let idx = match name {
                    "x" => 0,
                    "y" => 1,
                    "z" => 2,
                    "w" => 3,
                    "length" | "len" => {
                        return Some(match self.nums() {
                            Some(v) => Val::Num(v.iter().map(|x| x * x).sum::<f64>().sqrt()),
                            None => Val::Num(l.len() as f64),
                        });
                    }
                    _ => name.parse().ok()?,
                };
                l.get(idx).cloned()
            }
            Val::Str(s) if name == "length" || name == "len" => {
                Some(Val::Num(s.chars().count() as f64))
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvalError {
    /// A name the environment cannot resolve (e.g. a script watch without a script host).
    Unresolved(String),
    Type(String),
    Syntax(String),
}
impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvalError::Unresolved(n) => write!(f, "unresolved name '{n}'"),
            EvalError::Type(m) => write!(f, "type error: {m}"),
            EvalError::Syntax(m) => write!(f, "syntax error: {m}"),
        }
    }
}

/// Name resolution for dotted identifiers.
pub trait Env {
    fn resolve(&self, path: &[String]) -> Result<Val, EvalError>;
}
impl Env for BTreeMap<String, Val> {
    fn resolve(&self, path: &[String]) -> Result<Val, EvalError> {
        let mut v = self
            .get(&path[0])
            .cloned()
            .ok_or_else(|| EvalError::Unresolved(path.join(".")))?;
        for p in &path[1..] {
            v = v
                .member(p)
                .ok_or_else(|| EvalError::Unresolved(path.join(".")))?;
        }
        Ok(v)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Lit(Val),
    Name(Vec<String>),
    List(Vec<Expr>),
    Member(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    Not(Box<Expr>),
    Neg(Box<Expr>),
    Bin(Box<Expr>, Op, Box<Expr>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Ident(String),
    Sym(&'static str),
}
fn lex(src: &str) -> Result<Vec<Tok>, EvalError> {
    let s: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = vec![];
    const SYMS: [&str; 19] = [
        "==", "!=", "<=", ">=", "&&", "||", "<", ">", "!", "+", "-", "*", "/", "%", "(", ")", ",",
        "[", "]",
    ];
    while i < s.len() {
        let c = s[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || (c == '.' && s.get(i + 1).is_some_and(char::is_ascii_digit))
        {
            let start = i;
            while i < s.len()
                && (s[i].is_ascii_digit()
                    || s[i] == '.'
                    || s[i] == 'e'
                    || s[i] == 'E'
                    || ((s[i] == '-' || s[i] == '+') && matches!(s[i - 1], 'e' | 'E')))
            {
                i += 1;
            }
            let text: String = s[start..i].iter().collect();
            out.push(Tok::Num(
                text.parse()
                    .map_err(|_| EvalError::Syntax(format!("bad number {text}")))?,
            ));
        } else if c == '\'' || c == '"' {
            let q = c;
            i += 1;
            let mut text = String::new();
            while i < s.len() && s[i] != q {
                if s[i] == '\\' && i + 1 < s.len() {
                    i += 1;
                }
                text.push(s[i]);
                i += 1;
            }
            if i >= s.len() {
                return Err(EvalError::Syntax("unterminated string".into()));
            }
            i += 1;
            out.push(Tok::Str(text));
        } else if c.is_alphabetic() || c == '_' || c == '$' {
            let start = i;
            while i < s.len() && (s[i].is_alphanumeric() || s[i] == '_' || s[i] == '$') {
                i += 1;
            }
            out.push(Tok::Ident(s[start..i].iter().collect()));
        } else if c == '.' {
            out.push(Tok::Sym("."));
            i += 1;
        } else {
            let rest: String = s[i..s.len().min(i + 2)].iter().collect();
            let sym = SYMS
                .iter()
                .find(|sym| rest.starts_with(**sym))
                .ok_or_else(|| EvalError::Syntax(format!("unexpected character '{c}'")))?;
            out.push(Tok::Sym(sym));
            i += sym.len();
        }
    }
    Ok(out)
}

struct Parser {
    t: Vec<Tok>,
    i: usize,
}
impl Parser {
    fn peek_sym(&self, s: &str) -> bool {
        matches!(self.t.get(self.i), Some(Tok::Sym(x)) if *x == s)
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek_sym(s) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, s: &str) -> Result<(), EvalError> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(EvalError::Syntax(format!("expected '{s}'")))
        }
    }
    fn binary(&mut self, level: usize) -> Result<Expr, EvalError> {
        const LEVELS: [&[(&str, Op)]; 5] = [
            &[("||", Op::Or)],
            &[("&&", Op::And)],
            &[("==", Op::Eq), ("!=", Op::Ne)],
            &[("<=", Op::Le), (">=", Op::Ge), ("<", Op::Lt), (">", Op::Gt)],
            &[("+", Op::Add), ("-", Op::Sub)],
        ];
        if level == LEVELS.len() {
            return self.term();
        }
        let mut lhs = self.binary(level + 1)?;
        'outer: loop {
            for (sym, op) in LEVELS[level] {
                if self.eat(sym) {
                    let rhs = self.binary(level + 1)?;
                    lhs = Expr::Bin(Box::new(lhs), *op, Box::new(rhs));
                    continue 'outer;
                }
            }
            return Ok(lhs);
        }
    }
    fn term(&mut self) -> Result<Expr, EvalError> {
        let mut lhs = self.unary()?;
        loop {
            let op = if self.eat("*") {
                Op::Mul
            } else if self.eat("/") {
                Op::Div
            } else if self.eat("%") {
                Op::Rem
            } else {
                return Ok(lhs);
            };
            let rhs = self.unary()?;
            lhs = Expr::Bin(Box::new(lhs), op, Box::new(rhs));
        }
    }
    fn unary(&mut self) -> Result<Expr, EvalError> {
        if self.eat("!") {
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        if self.eat("-") {
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        self.postfix()
    }
    fn postfix(&mut self) -> Result<Expr, EvalError> {
        let mut e = self.primary()?;
        loop {
            if self.eat(".") {
                let name = match self.t.get(self.i) {
                    Some(Tok::Ident(n)) => n.clone(),
                    Some(Tok::Num(n)) => n.to_string(),
                    _ => return Err(EvalError::Syntax("expected member name".into())),
                };
                self.i += 1;
                e = match e {
                    Expr::Name(mut p) => {
                        p.push(name);
                        Expr::Name(p)
                    }
                    other => Expr::Member(Box::new(other), name),
                };
            } else if self.eat("[") {
                let idx = self.binary(0)?;
                self.expect("]")?;
                e = Expr::Index(Box::new(e), Box::new(idx));
            } else {
                return Ok(e);
            }
        }
    }
    fn primary(&mut self) -> Result<Expr, EvalError> {
        let tok = self
            .t
            .get(self.i)
            .cloned()
            .ok_or_else(|| EvalError::Syntax("unexpected end".into()))?;
        self.i += 1;
        match tok {
            Tok::Num(n) => Ok(Expr::Lit(Val::Num(n))),
            Tok::Str(s) => Ok(Expr::Lit(Val::Str(s))),
            Tok::Ident(id) => match id.as_str() {
                "true" => Ok(Expr::Lit(Val::Bool(true))),
                "false" => Ok(Expr::Lit(Val::Bool(false))),
                "null" => Ok(Expr::Lit(Val::Null)),
                _ if self.peek_sym("(") => {
                    self.i += 1;
                    let mut args = vec![];
                    if !self.eat(")") {
                        loop {
                            args.push(self.binary(0)?);
                            if self.eat(")") {
                                break;
                            }
                            self.expect(",")?;
                        }
                    }
                    Ok(Expr::Call(id, args))
                }
                _ => Ok(Expr::Name(vec![id])),
            },
            Tok::Sym("(") => {
                let e = self.binary(0)?;
                self.expect(")")?;
                Ok(e)
            }
            Tok::Sym("[") => {
                let mut items = vec![];
                if !self.eat("]") {
                    loop {
                        items.push(self.binary(0)?);
                        if self.eat("]") {
                            break;
                        }
                        self.expect(",")?;
                    }
                }
                Ok(Expr::List(items))
            }
            Tok::Sym(s) => Err(EvalError::Syntax(format!("unexpected '{s}'"))),
        }
    }
}

pub fn parse(src: &str) -> Result<Expr, EvalError> {
    let mut p = Parser { t: lex(src)?, i: 0 };
    let e = p.binary(0)?;
    if p.i != p.t.len() {
        return Err(EvalError::Syntax(format!("trailing input in '{src}'")));
    }
    Ok(e)
}

fn num(v: &Val, what: &str) -> Result<f64, EvalError> {
    match v {
        Val::Num(n) => Ok(*n),
        Val::Bool(b) => Ok(f64::from(u8::from(*b))),
        _ => Err(EvalError::Type(format!(
            "{what}: expected number, got {}",
            short(v)
        ))),
    }
}
fn short(v: &Val) -> String {
    let s = serde_json::to_string(v).unwrap_or_default();
    if s.len() > 40 {
        format!("{}…", &s[..40])
    } else {
        s
    }
}
fn values_equal(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::Num(x), Val::Num(y)) => x == y,
        (Val::List(x), Val::List(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(l, r)| values_equal(l, r))
        }
        _ => a == b,
    }
}

pub fn eval(e: &Expr, env: &dyn Env) -> Result<Val, EvalError> {
    Ok(match e {
        Expr::Lit(v) => v.clone(),
        Expr::Name(p) => env.resolve(p)?,
        Expr::List(items) => Val::List(
            items
                .iter()
                .map(|x| eval(x, env))
                .collect::<Result<_, _>>()?,
        ),
        Expr::Member(b, name) => {
            let v = eval(b, env)?;
            v.member(name)
                .ok_or_else(|| EvalError::Type(format!("no member '{name}' on {}", short(&v))))?
        }
        Expr::Index(b, i) => {
            let v = eval(b, env)?;
            match eval(i, env)? {
                Val::Num(n) => v.member(&(n as usize).to_string()),
                Val::Str(s) => v.member(&s),
                _ => None,
            }
            .ok_or_else(|| EvalError::Type("bad index".into()))?
        }
        Expr::Not(x) => Val::Bool(!eval(x, env)?.truthy()),
        Expr::Neg(x) => Val::Num(-num(&eval(x, env)?, "negation")?),
        Expr::Bin(l, Op::And, r) => {
            let lv = eval(l, env)?;
            if !lv.truthy() {
                Val::Bool(false)
            } else {
                Val::Bool(eval(r, env)?.truthy())
            }
        }
        Expr::Bin(l, Op::Or, r) => {
            let lv = eval(l, env)?;
            if lv.truthy() {
                Val::Bool(true)
            } else {
                Val::Bool(eval(r, env)?.truthy())
            }
        }
        Expr::Bin(l, op, r) => {
            let (a, b) = (eval(l, env)?, eval(r, env)?);
            match op {
                Op::Eq => Val::Bool(values_equal(&a, &b)),
                Op::Ne => Val::Bool(!values_equal(&a, &b)),
                Op::Lt | Op::Le | Op::Gt | Op::Ge => {
                    let ord = match (&a, &b) {
                        (Val::Str(x), Val::Str(y)) => x.partial_cmp(y),
                        _ => num(&a, "comparison")?.partial_cmp(&num(&b, "comparison")?),
                    }
                    .ok_or_else(|| EvalError::Type("incomparable values".into()))?;
                    Val::Bool(match op {
                        Op::Lt => ord.is_lt(),
                        Op::Le => ord.is_le(),
                        Op::Gt => ord.is_gt(),
                        _ => ord.is_ge(),
                    })
                }
                Op::Add => match (&a, &b) {
                    (Val::Str(x), y) => Val::Str(format!("{x}{}", display(y))),
                    (x, Val::Str(y)) => Val::Str(format!("{}{y}", display(x))),
                    _ => Val::Num(num(&a, "+")? + num(&b, "+")?),
                },
                Op::Sub => Val::Num(num(&a, "-")? - num(&b, "-")?),
                Op::Mul => Val::Num(num(&a, "*")? * num(&b, "*")?),
                Op::Div => Val::Num(num(&a, "/")? / num(&b, "/")?),
                Op::Rem => Val::Num(num(&a, "%")? % num(&b, "%")?),
                Op::And | Op::Or => unreachable!(),
            }
        }
        Expr::Call(name, args) => {
            let vals = args
                .iter()
                .map(|a| eval(a, env))
                .collect::<Result<Vec<_>, _>>()?;
            call(name, &vals)?
        }
    })
}
fn display(v: &Val) -> String {
    match v {
        Val::Str(s) => s.clone(),
        Val::Num(n) => n.to_string(),
        other => short(other),
    }
}
fn call(name: &str, a: &[Val]) -> Result<Val, EvalError> {
    let arity = |n: usize| {
        if a.len() == n {
            Ok(())
        } else {
            Err(EvalError::Type(format!("{name}() takes {n} argument(s)")))
        }
    };
    let vec_of = |v: &Val| {
        v.nums()
            .ok_or_else(|| EvalError::Type(format!("{name}(): expected a numeric vector")))
    };
    Ok(match name {
        "distance" => {
            arity(2)?;
            let (x, y) = (vec_of(&a[0])?, vec_of(&a[1])?);
            if x.len() != y.len() {
                return Err(EvalError::Type("distance(): dimension mismatch".into()));
            }
            Val::Num(
                x.iter()
                    .zip(&y)
                    .map(|(p, q)| (p - q) * (p - q))
                    .sum::<f64>()
                    .sqrt(),
            )
        }
        "length" => {
            arity(1)?;
            Val::Num(vec_of(&a[0])?.iter().map(|x| x * x).sum::<f64>().sqrt())
        }
        "len" => {
            arity(1)?;
            Val::Num(match &a[0] {
                Val::List(l) => l.len() as f64,
                Val::Str(s) => s.chars().count() as f64,
                Val::Map(m) => m.len() as f64,
                _ => 0.,
            })
        }
        "abs" | "sqrt" | "floor" | "ceil" | "round" => {
            arity(1)?;
            let x = num(&a[0], name)?;
            Val::Num(match name {
                "abs" => x.abs(),
                "sqrt" => x.sqrt(),
                "floor" => x.floor(),
                "ceil" => x.ceil(),
                _ => x.round(),
            })
        }
        "min" | "max" if !a.is_empty() => {
            let xs = a
                .iter()
                .map(|v| num(v, name))
                .collect::<Result<Vec<_>, _>>()?;
            Val::Num(if name == "min" {
                xs.into_iter().fold(f64::INFINITY, f64::min)
            } else {
                xs.into_iter().fold(f64::NEG_INFINITY, f64::max)
            })
        }
        "approx" => {
            if !(2..=3).contains(&a.len()) {
                return Err(EvalError::Type("approx(a, b, eps?)".into()));
            }
            let eps = a.get(2).map(|v| num(v, name)).transpose()?.unwrap_or(1e-4);
            Val::Bool((num(&a[0], name)? - num(&a[1], name)?).abs() <= eps)
        }
        _ => return Err(EvalError::Syntax(format!("unknown function {name}()"))),
    })
}

/// Parse and evaluate.
pub fn evaluate(src: &str, env: &dyn Env) -> Result<Val, EvalError> {
    eval(&parse(src)?, env)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grammar_and_semantics() {
        let mut env = BTreeMap::new();
        env.insert("speed".to_string(), Val::Num(5.));
        env.insert(
            "race".to_string(),
            Val::Map([("state".to_string(), Val::Str("running".into()))].into()),
        );
        env.insert(
            "a".to_string(),
            Val::List(vec![Val::Num(0.), Val::Num(3.), Val::Num(4.)]),
        );
        let t = |s: &str| evaluate(s, &env).unwrap();
        assert_eq!(t("speed > 3 && speed < 60"), Val::Bool(true));
        assert_eq!(t("race.state == 'running'"), Val::Bool(true));
        assert_eq!(t("distance(a, [0,0,0]) <= 5"), Val::Bool(true));
        assert_eq!(t("a.length"), Val::Num(5.));
        assert_eq!(t("-2 * (1 + 2) % 4"), Val::Num(-2.));
        assert_eq!(t("!(speed == 5) || a[1] == 3"), Val::Bool(true));
        assert_eq!(t("approx(0.1 + 0.2, 0.3)"), Val::Bool(true));
        assert_eq!(t("max(1, speed, 2)"), Val::Num(5.));
        // Short circuit hides unresolved right-hand sides.
        assert_eq!(t("speed < 0 && missing.thing"), Val::Bool(false));
        assert_eq!(
            evaluate("missing.thing > 1", &env),
            Err(EvalError::Unresolved("missing.thing".into()))
        );
        assert!(matches!(evaluate("1 +", &env), Err(EvalError::Syntax(_))));
        assert!(matches!(evaluate("'a' < 1", &env), Err(EvalError::Type(_))));
    }
}
