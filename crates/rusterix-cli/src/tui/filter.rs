//! Record filter: a small boolean expression language.
//!
//! Grammar (precedence `not` > `and` > `or`; whitespace is implicit AND):
//!
//! ```text
//! expr      := or
//! or        := and ( ("or"|"||") and )*
//! and       := unary ( ("and"|"&&")? unary )*
//! unary     := ("not"|"!") unary | primary
//! primary   := "(" expr ")" | predicate
//! predicate := selector ( op value )?
//! op        := "=" | "==" | "!=" | "<" | "<=" | ">" | ">="
//! ```
//!
//! Selectors split by decode cost:
//! - cheap (no field decode): `cat`, `frn`, `sac`, `sic`, `tod`, `hex`
//! - semantic (forces a decode): `text`, `ITEM.FIELD` (e.g. `I040.RHO`), bare `FIELD`
//!
//! `=` means equality for numbers and *contains* for strings; `==` is exact.
//! Ranges are written `lo..hi` (inclusive, numeric). A selector with no
//! operator is a presence test (e.g. `frn=10`, or a bare item/field name).

use rusterix::meta::FieldValue;

use crate::tui::semantic::format_field_value;

/// Decode cost of a predicate, so evaluation can do cheap leaves first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cost {
    Cheap,
    Semantic,
}

/// What a predicate reads.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Selector {
    Cat,
    Frn,
    Sac,
    Sic,
    Tod,
    Hex,
    Text,
    /// A decoded field, optionally scoped to an item token (`I040.RHO` vs `RHO`).
    Field {
        item: Option<String>,
        name: String,
    },
}

impl Selector {
    fn cost(&self) -> Cost {
        match self {
            Selector::Text | Selector::Field { .. } => Cost::Semantic,
            _ => Cost::Cheap,
        }
    }
}

/// Comparison operator. `Loose` is `=` (equality for numbers, contains for
/// strings); `Exact` is `==`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Loose,
    Exact,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// A parsed value: keeps the raw lexeme for string compares plus numeric/range
/// interpretations when applicable.
#[derive(Debug, Clone, PartialEq)]
struct Value {
    lexeme: String,
    num: Option<f64>,
    range: Option<(f64, f64)>,
}

impl Value {
    fn parse(text: &str) -> Self {
        let range = text.split_once("..").and_then(|(a, b)| {
            Some((a.trim().parse::<f64>().ok()?, b.trim().parse::<f64>().ok()?))
        });
        Value {
            lexeme: text.to_string(),
            num: text.parse::<f64>().ok(),
            range,
        }
    }
}

/// A leaf predicate: `selector op value`, or a presence test (`op` = `None`).
#[derive(Debug, Clone, PartialEq)]
struct Pred {
    selector: Selector,
    test: Option<(Op, Value)>,
}

#[derive(Debug, Clone, PartialEq)]
enum Node {
    Leaf(Pred),
    Not(Box<Node>),
    And(Box<Node>, Box<Node>),
    Or(Box<Node>, Box<Node>),
}

impl Node {
    fn cost(&self) -> Cost {
        match self {
            Node::Leaf(p) => p.selector.cost(),
            Node::Not(n) => n.cost(),
            Node::And(a, b) | Node::Or(a, b) => a.cost().max(b.cost()),
        }
    }

    fn eval(&self, ctx: &dyn FilterCtx) -> bool {
        match self {
            Node::Leaf(p) => eval_pred(p, ctx),
            Node::Not(n) => !n.eval(ctx),
            // Evaluate the cheaper side first so semantic decodes are skipped
            // whenever the cheap side already settles the result.
            Node::And(a, b) => {
                let (first, second) = order(a, b);
                first.eval(ctx) && second.eval(ctx)
            }
            Node::Or(a, b) => {
                let (first, second) = order(a, b);
                first.eval(ctx) || second.eval(ctx)
            }
        }
    }
}

fn order<'a>(a: &'a Node, b: &'a Node) -> (&'a Node, &'a Node) {
    if a.cost() <= b.cost() { (a, b) } else { (b, a) }
}

/// Data a record exposes to the filter. Cheap accessors are eager; the semantic
/// ones are only called when a semantic predicate is reached.
pub trait FilterCtx {
    fn category(&self) -> u8;
    fn has_frn(&self, frn: u16) -> bool;
    fn sac(&self) -> Option<f64>;
    fn sic(&self) -> Option<f64>;
    fn tod(&self) -> Option<f64>;
    /// Lowercase hex of the record's raw bytes (no separators).
    fn hex(&self) -> String;
    /// Lowercase flattened semantic render, or `None` if unavailable.
    fn render_text(&self) -> Option<String>;
    /// Whether any decoded value of this field, scoped to `item` if given,
    /// satisfies `test`.
    ///
    /// A repetitive item contributes one value per element, so this is an
    /// any-element test: `I036.X=29` finds the record holding that element
    /// rather than only inspecting element 0. Write `not (I036.X!=29)` for the
    /// every-element reading. Called with a `test` that always returns true to
    /// ask for mere presence.
    fn any_field(
        &self,
        item: Option<&str>,
        name: &str,
        test: &mut dyn FnMut(&FieldValue) -> bool,
    ) -> bool;
    /// Whether the record contains an item with this token (e.g. `I040`).
    /// Lets a bare unscoped token act as an item-presence test.
    fn has_item(&self, name: &str) -> bool;
}

/// A parsed filter expression. An empty filter matches all.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    root: Option<Node>,
    pub raw: String,
}

impl Filter {
    pub fn parse(input: &str) -> Result<Self, String> {
        let raw = input.trim().to_string();
        let tokens = tokenize(input)?;
        if tokens.is_empty() {
            return Ok(Filter { root: None, raw });
        }
        let mut parser = Parser { tokens, pos: 0 };
        let node = parser.parse_or()?;
        if parser.pos != parser.tokens.len() {
            return Err(format!("unexpected `{}`", parser.tokens[parser.pos]));
        }
        Ok(Filter {
            root: Some(node),
            raw,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// Whether evaluating this filter can require a semantic decode.
    pub fn has_semantic(&self) -> bool {
        self.root
            .as_ref()
            .is_some_and(|n| n.cost() == Cost::Semantic)
    }

    pub fn matches(&self, ctx: &dyn FilterCtx) -> bool {
        match &self.root {
            None => true,
            Some(node) => node.eval(ctx),
        }
    }
}

// ---- evaluation -------------------------------------------------------------

fn eval_pred(pred: &Pred, ctx: &dyn FilterCtx) -> bool {
    match &pred.selector {
        Selector::Cat => num_selector(pred, Some(ctx.category() as f64)),
        Selector::Sac => num_selector(pred, ctx.sac()),
        Selector::Sic => num_selector(pred, ctx.sic()),
        Selector::Tod => num_selector(pred, ctx.tod()),
        Selector::Frn => match &pred.test {
            // `frn=10` / `frn 10` → presence; the value's integer is the FRN.
            Some((_, v)) => v.num.map(|n| ctx.has_frn(n as u16)).unwrap_or(false),
            None => false,
        },
        Selector::Hex => match &pred.test {
            Some((op, v)) => str_compare(&ctx.hex(), *op, &v.lexeme.to_lowercase()),
            None => !ctx.hex().is_empty(),
        },
        Selector::Text => {
            let Some(text) = ctx.render_text() else {
                return false;
            };
            match &pred.test {
                Some((op, v)) => str_compare(&text, *op, &v.lexeme.to_lowercase()),
                None => !text.is_empty(),
            }
        }
        Selector::Field { item, name } => {
            let item = item.as_deref();
            match &pred.test {
                Some((op, v)) => ctx.any_field(item, name, &mut |fv| field_compare(fv, *op, v)),
                None => {
                    ctx.any_field(item, name, &mut |_| true)
                        // An unscoped bare token may name an item rather than a
                        // field (e.g. `I040`); treat it as an item-presence test.
                        || (item.is_none() && ctx.has_item(name))
                }
            }
        }
    }
}

/// Numeric selector against an optional structural value.
fn num_selector(pred: &Pred, actual: Option<f64>) -> bool {
    let Some(actual) = actual else { return false };
    match &pred.test {
        None => true, // presence: value exists
        Some((op, v)) => num_compare(actual, *op, v),
    }
}

fn num_compare(actual: f64, op: Op, v: &Value) -> bool {
    if let Some((lo, hi)) = v.range {
        let inside = actual >= lo && actual <= hi;
        // A range is a containment test; `!=` negates it, other ops still
        // contain (an ordering op against a range has no sensible meaning).
        return if op == Op::Ne { !inside } else { inside };
    }
    let Some(target) = v.num else { return false };
    match op {
        Op::Loose | Op::Exact => actual == target,
        Op::Ne => actual != target,
        Op::Lt => actual < target,
        Op::Le => actual <= target,
        Op::Gt => actual > target,
        Op::Ge => actual >= target,
    }
}

/// Compares a decoded field value, numerically when both sides are numeric,
/// else as (lowercased) strings against the field's rendered form.
fn field_compare(field: &FieldValue, op: Op, v: &Value) -> bool {
    if (v.range.is_some() || v.num.is_some())
        && let Some(actual) = field_as_f64(field)
    {
        return num_compare(actual, op, v);
    }
    let rendered = format_field_value(field).to_lowercase();
    str_compare(&rendered, op, &v.lexeme.to_lowercase())
}

fn field_as_f64(field: &FieldValue) -> Option<f64> {
    match field {
        FieldValue::Int(i) => Some(*i as f64),
        FieldValue::Float(f) => Some(*f),
        FieldValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

fn str_compare(haystack: &str, op: Op, needle: &str) -> bool {
    match op {
        Op::Loose => haystack.contains(needle),
        Op::Exact => haystack == needle,
        Op::Ne => haystack != needle,
        Op::Lt => haystack < needle,
        Op::Le => haystack <= needle,
        Op::Gt => haystack > needle,
        Op::Ge => haystack >= needle,
    }
}

// ---- tokenizer --------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Word(String),
    Op(Op),
    And,
    Or,
    Not,
    LParen,
    RParen,
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Word(w) => write!(f, "{w}"),
            Token::Op(_) => write!(f, "<operator>"),
            Token::And => write!(f, "and"),
            Token::Or => write!(f, "or"),
            Token::Not => write!(f, "not"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
        }
    }
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            c if c.is_whitespace() => i += 1,
            '(' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            '&' if chars.get(i + 1) == Some(&'&') => {
                tokens.push(Token::And);
                i += 2;
            }
            '|' if chars.get(i + 1) == Some(&'|') => {
                tokens.push(Token::Or);
                i += 2;
            }
            '!' if chars.get(i + 1) == Some(&'=') => {
                tokens.push(Token::Op(Op::Ne));
                i += 2;
            }
            '!' => {
                tokens.push(Token::Not);
                i += 1;
            }
            '=' if chars.get(i + 1) == Some(&'=') => {
                tokens.push(Token::Op(Op::Exact));
                i += 2;
            }
            '=' => {
                tokens.push(Token::Op(Op::Loose));
                i += 1;
            }
            '<' if chars.get(i + 1) == Some(&'=') => {
                tokens.push(Token::Op(Op::Le));
                i += 2;
            }
            '<' => {
                tokens.push(Token::Op(Op::Lt));
                i += 1;
            }
            '>' if chars.get(i + 1) == Some(&'=') => {
                tokens.push(Token::Op(Op::Ge));
                i += 2;
            }
            '>' => {
                tokens.push(Token::Op(Op::Gt));
                i += 1;
            }
            // A lone `&` or `|` (not the doubled `&&` / `||`) is a typo, not
            // the start of a word. Reject it explicitly so the word scan below
            // can never consume zero characters and spin forever.
            '&' | '|' => {
                return Err(format!("unexpected `{c}` (did you mean `{c}{c}`?)"));
            }
            _ => {
                let start = i;
                while i < chars.len() {
                    let c = chars[i];
                    if c.is_whitespace()
                        || matches!(c, '(' | ')' | '=' | '!' | '<' | '>' | '&' | '|')
                    {
                        break;
                    }
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                tokens.push(match word.to_ascii_lowercase().as_str() {
                    "and" => Token::And,
                    "or" => Token::Or,
                    "not" => Token::Not,
                    _ => Token::Word(word),
                });
            }
        }
    }
    Ok(tokens)
}

// ---- parser -----------------------------------------------------------------

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn parse_or(&mut self) -> Result<Node, String> {
        let mut node = self.parse_and()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.pos += 1;
            let rhs = self.parse_and()?;
            node = Node::Or(Box::new(node), Box::new(rhs));
        }
        Ok(node)
    }

    fn parse_and(&mut self) -> Result<Node, String> {
        let mut node = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Token::And) => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    node = Node::And(Box::new(node), Box::new(rhs));
                }
                // Implicit AND: another unary follows with no explicit operator.
                Some(Token::Word(_) | Token::Not | Token::LParen) => {
                    let rhs = self.parse_unary()?;
                    node = Node::And(Box::new(node), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(node)
    }

    fn parse_unary(&mut self) -> Result<Node, String> {
        if matches!(self.peek(), Some(Token::Not)) {
            self.pos += 1;
            return Ok(Node::Not(Box::new(self.parse_unary()?)));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Node, String> {
        match self.peek() {
            Some(Token::LParen) => {
                self.pos += 1;
                let node = self.parse_or()?;
                if !matches!(self.peek(), Some(Token::RParen)) {
                    return Err("expected `)`".to_string());
                }
                self.pos += 1;
                Ok(node)
            }
            Some(Token::Word(_)) => self.parse_predicate(),
            other => Err(match other {
                Some(t) => format!("unexpected `{t}`"),
                None => "unexpected end of filter".to_string(),
            }),
        }
    }

    fn parse_predicate(&mut self) -> Result<Node, String> {
        let Some(Token::Word(word)) = self.peek().cloned() else {
            return Err("expected a selector".to_string());
        };
        self.pos += 1;
        let selector = parse_selector(&word)?;

        let op = match self.peek() {
            Some(Token::Op(op)) => Some(*op),
            _ => None,
        };
        let test = if let Some(op) = op {
            self.pos += 1;
            let Some(Token::Word(val)) = self.peek().cloned() else {
                return Err(format!("expected a value after the operator in `{word}`"));
            };
            self.pos += 1;
            Some((op, Value::parse(&val)))
        } else {
            None
        };

        Ok(Node::Leaf(Pred { selector, test }))
    }
}

fn parse_selector(word: &str) -> Result<Selector, String> {
    Ok(match word.to_ascii_lowercase().as_str() {
        "cat" => Selector::Cat,
        "frn" => Selector::Frn,
        "sac" => Selector::Sac,
        "sic" => Selector::Sic,
        "tod" => Selector::Tod,
        "hex" => Selector::Hex,
        "text" => Selector::Text,
        _ => match word.split_once('.') {
            Some((item, name)) if !item.is_empty() && !name.is_empty() => Selector::Field {
                item: Some(item.to_string()),
                name: name.to_string(),
            },
            _ => Selector::Field {
                item: None,
                name: word.to_string(),
            },
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(s: &str) -> Filter {
        Filter::parse(s).unwrap_or_else(|e| panic!("parse `{s}` failed: {e}"))
    }

    #[test]
    fn empty_matches_all() {
        let f = ok("   ");
        assert!(f.is_empty());
        assert!(!f.has_semantic());
    }

    #[test]
    fn v1_back_compat_parses() {
        for s in ["cat=48", "frn=10", "sac=49", "sic=144", "text=tom"] {
            assert!(!ok(s).is_empty());
        }
    }

    #[test]
    fn cheap_clauses_are_not_semantic() {
        assert!(!ok("cat=48 and sac=49").has_semantic());
        assert!(!ok("hex=3003").has_semantic());
    }

    #[test]
    fn field_and_text_are_semantic() {
        assert!(ok("I040.RHO>100").has_semantic());
        assert!(ok("text=tom").has_semantic());
        assert!(ok("rho<50").has_semantic());
    }

    #[test]
    fn parses_booleans_and_parens() {
        assert!(!ok("cat=48 and (sac=49 or sac=22)").is_empty());
        assert!(!ok("not text=test and frn=10").is_empty());
        assert!(!ok("cat=62 || cat=48").is_empty());
    }

    #[test]
    fn parses_comparisons_and_ranges() {
        assert!(!ok("fl>=350").is_empty());
        assert!(!ok("tod=30..31").is_empty());
        assert!(!ok("I040.RHO != 0").is_empty());
    }

    #[test]
    fn rejects_garbage() {
        assert!(Filter::parse("cat=48 and").is_err());
        assert!(Filter::parse("(cat=48").is_err());
        assert!(Filter::parse("cat=").is_err());
        assert!(Filter::parse("and cat=48").is_err());
    }

    #[test]
    fn lone_boolean_op_is_rejected_not_hung() {
        // A stray single `&`/`|` must error rather than spin the lexer forever.
        assert!(Filter::parse("cat=48 & sac=1").is_err());
        assert!(Filter::parse("cat=48 | sac=1").is_err());
        assert!(Filter::parse("&").is_err());
        assert!(Filter::parse("|").is_err());
        // The doubled forms still parse as boolean operators.
        assert!(!ok("cat=48 && sac=1").is_empty());
        assert!(!ok("cat=48 || sac=1").is_empty());
    }

    /// Minimal context exercising item/field presence semantics.
    struct TestCtx {
        items: &'static [&'static str],
        fields: &'static [(&'static str, &'static str)],
    }

    impl FilterCtx for TestCtx {
        fn category(&self) -> u8 {
            48
        }
        fn has_frn(&self, _frn: u16) -> bool {
            false
        }
        fn sac(&self) -> Option<f64> {
            None
        }
        fn sic(&self) -> Option<f64> {
            None
        }
        fn tod(&self) -> Option<f64> {
            None
        }
        fn hex(&self) -> String {
            String::new()
        }
        fn render_text(&self) -> Option<String> {
            None
        }
        fn any_field(
            &self,
            _item: Option<&str>,
            name: &str,
            test: &mut dyn FnMut(&FieldValue) -> bool,
        ) -> bool {
            // A name may appear more than once, standing in for the elements of
            // a repetitive item.
            self.fields
                .iter()
                .filter(|(f, _)| f.eq_ignore_ascii_case(name))
                .any(|(_, v)| test(&FieldValue::Int(v.parse().unwrap_or(0))))
        }
        fn has_item(&self, name: &str) -> bool {
            self.items.iter().any(|i| i.eq_ignore_ascii_case(name))
        }
    }

    #[test]
    fn range_containment_and_negation() {
        let ctx = TestCtx {
            items: &[],
            fields: &[("RHO", "100")],
        };
        assert!(ok("RHO=50..150").matches(&ctx)); // inside the range
        assert!(!ok("RHO=150..200").matches(&ctx)); // outside the range
        assert!(!ok("RHO!=50..150").matches(&ctx)); // negated, inside → no match
        assert!(ok("RHO!=0..50").matches(&ctx)); // negated, outside → match
    }

    #[test]
    fn bare_item_token_is_a_presence_test() {
        let ctx = TestCtx {
            items: &["I040", "I010"],
            fields: &[("RHO", "100")],
        };
        // Bare item token matches an item key, even with no field of that name.
        assert!(ok("I040").matches(&ctx));
        assert!(ok("i040").matches(&ctx)); // case-insensitive
        assert!(!ok("I070").matches(&ctx)); // absent item
        // Bare field name still works as a field-presence test.
        assert!(ok("RHO").matches(&ctx));
        assert!(!ok("NOPE").matches(&ctx));
    }

    /// A repetitive item repeats a field name once per element, so a predicate
    /// has to consider all of them — testing only the first would hide every
    /// record whose match sits in a later element.
    #[test]
    fn a_repeated_field_matches_on_any_element() {
        let ctx = TestCtx {
            items: &["I036"],
            fields: &[("X", "0"), ("X", "29"), ("X", "7")],
        };
        assert!(ok("X=29").matches(&ctx)); // a middle element
        assert!(ok("X=7").matches(&ctx)); // the last element
        assert!(ok("X=0").matches(&ctx)); // the first element
        assert!(!ok("X=13").matches(&ctx)); // no element
        assert!(ok("X>10").matches(&ctx)); // ordering, satisfied by one element

        // Any-element is the rule, so `!=` is satisfied by one differing
        // element; `not (...)` is how you ask about every element.
        assert!(ok("X!=0").matches(&ctx));
        assert!(!ok("not (X=29)").matches(&ctx));
        assert!(ok("not (X=13)").matches(&ctx));
    }
}
