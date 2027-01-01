//! A small CSS dialect: comments, variables, type/#name/[attribute] selectors,
//! descendant and child combinators, `:nth-child(n)`, states such as `:active`.
//!
//! Element types are XAML class names without their namespace, `#name` is `x:Name`.

use crate::say;
use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sheet {
    pub rules: Vec<Rule>,
    pub errors: Vec<Error>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub selectors: Vec<Selector>,
    pub decls: Vec<Decl>,
    pub line: usize,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Decl {
    pub name: String,
    pub value: String,
    pub line: usize,
    /// `!important`: weaker selectors win with it, and stronger ones lose without.
    pub important: bool,
}

/// Compounds from the outermost ancestor to the subject. The flag says whether the
/// compound must be a direct child of the one before it.
#[derive(Debug, Clone, PartialEq)]
pub struct Selector(pub Vec<(bool, Compound)>);

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Compound {
    pub ty: Option<String>,
    pub name: Option<String>,
    pub attrs: Vec<Attr>,
    pub nth: Option<usize>,
    pub states: Vec<State>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Attr {
    pub name: String,
    pub op: Op,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Exists,
    Equals,
    Contains,
    Starts,
    Ends,
}

/// The states Windows puts its taskbar elements in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    /// The app in front, or a tray button whose panel is open.
    Active,
    Hover,
    Pressed,
    /// The app has a window open.
    Running,
    Closed,
    /// The app has two windows or more, which gives its button a second background.
    Multiple,
    Attention,
    Error,
    Paused,
    Completed,
}

impl State {
    pub const ALL: [(&str, Self); 10] = [
        ("active", Self::Active),
        ("hover", Self::Hover),
        ("pressed", Self::Pressed),
        ("running", Self::Running),
        ("closed", Self::Closed),
        ("multiple", Self::Multiple),
        ("attention", Self::Attention),
        ("error", Self::Error),
        ("paused", Self::Paused),
        ("completed", Self::Completed),
    ];

    /// Whether the name of a XAML visual state, like `ActivePointerOver`, means this state.
    pub fn is_in(self, visual: &str) -> bool {
        // `MultiWindowActive`, `WindowSharingActive` and `MultiWindowSharingActive` are active all the same.
        let v = visual.strip_prefix("MultiWindow").unwrap_or(visual);
        let v = v.strip_prefix("WindowSharing").or(v.strip_prefix("Sharing")).unwrap_or(v);
        match self {
            Self::Active => v.starts_with("Active") || v.starts_with("Checked"),
            Self::Hover => v.ends_with("PointerOver"),
            Self::Pressed => v.ends_with("Pressed"),
            Self::Running => v.ends_with("RunningIndicator") && !v.starts_with("No"),
            Self::Closed => v == "NoRunningIndicator",
            Self::Multiple => visual.contains("MultiWindow") || visual.contains("AttentionMulti"),
            Self::Attention => v.contains("Attention") && !v.ends_with("Margin"),
            Self::Error => v.starts_with("TaskError") || matches!(v, "Error" | "IndeterminateError" | "UpdatingError"),
            Self::Paused => v.starts_with("TaskPaused") || matches!(v, "Paused" | "IndeterminatePaused" | "UpdatingPaused"),
            Self::Completed => v.starts_with("TaskCompleted"),
        }
    }
}

/// What a selector needs to know about an element.
pub trait Element: Sized {
    fn ty(&self) -> &str;
    fn name(&self) -> &str;
    fn parent(&self) -> Option<Self>;
    /// One-based position among its siblings.
    fn index(&self) -> usize;
    fn attr(&self, name: &str) -> Option<String>;
    fn state(&self, state: State) -> bool;
}

/// `Taskbar.TaskListButton` → `TaskListButton`
pub fn short_type(full: &str) -> &str {
    full.rsplit('.').next().unwrap_or(full)
}

impl Compound {
    fn matches<E: Element>(&self, e: &E) -> bool {
        self.ty.as_ref().is_none_or(|t| t == short_type(e.ty()))
            && self.name.as_ref().is_none_or(|n| n == e.name())
            && self.nth.is_none_or(|n| n == e.index())
            && self.states.iter().all(|s| e.state(*s))
            && self.attrs.iter().all(|a| {
                e.attr(&a.name).is_some_and(|v| {
                    let (v, w) = (v.to_lowercase(), a.value.to_lowercase());
                    match a.op {
                        Op::Exists => !v.is_empty(),
                        Op::Equals => v == w,
                        Op::Contains => v.contains(&w),
                        Op::Starts => v.starts_with(&w),
                        Op::Ends => v.ends_with(&w),
                    }
                })
            })
    }
}

impl Selector {
    pub fn specificity(&self) -> (usize, usize, usize) {
        self.0.iter().fold((0, 0, 0), |(a, b, c), (_, x)| {
            (a + x.name.is_some() as usize, b + x.attrs.len() + x.states.len() + x.nth.is_some() as usize, c + x.ty.is_some() as usize)
        })
    }

    pub fn matches<E: Element>(&self, e: &E) -> bool {
        fn up<E: Element>(rest: &[(bool, Compound)], direct: bool, e: &E) -> bool {
            let Some(((next_direct, c), before)) = rest.split_last() else { return true };
            let mut at = e.parent();
            while let Some(p) = at {
                if c.matches(&p) && up(before, *next_direct, &p) {
                    return true;
                }
                if direct {
                    return false;
                }
                at = p.parent();
            }
            false
        }
        let Some(((direct, subject), before)) = self.0.split_last() else { return false };
        subject.matches(e) && up(before, *direct, e)
    }
}

impl Sheet {
    /// Keeps the rules for the Start menu, which begin with `StartMenu`, or only the others.
    /// The two share many element names, and a rule for one must not reach the other.
    pub fn keep(&mut self, start: bool) {
        let is_start = |c: &Compound| c.ty.as_deref() == Some("StartMenu");
        for r in &mut self.rules {
            r.selectors.retain(|s| s.0.first().is_some_and(|(_, c)| is_start(c)) == start);
            for s in r.selectors.iter_mut().filter(|_| start) {
                if s.0.len() > 1 {
                    s.0.remove(0);
                    s.0[0].0 = false;
                } else {
                    s.0[0].1.ty = None;
                    s.0[0].1.name = Some("MainMenu".into());
                }
            }
        }
        self.rules.retain(|r| !r.selectors.is_empty());
    }

    pub fn uses_states(&self) -> bool {
        self.rules.iter().flat_map(|r| &r.selectors).flat_map(|s| &s.0).any(|(_, c)| !c.states.is_empty())
    }

    /// The winning declarations for an element, in source order.
    pub fn cascade<'a, E: Element>(&'a self, e: &E) -> Vec<&'a Decl> {
        let mut hits: Vec<_> = self
            .rules
            .iter()
            .filter_map(|r| {
                let s = r.selectors.iter().filter(|s| s.matches(e)).map(Selector::specificity).max()?;
                Some((s, r))
            })
            .collect();
        hits.sort_by_key(|(s, _)| *s); // stable: later rules win ties
        let mut out: Vec<&Decl> = vec![];
        for d in hits.iter().flat_map(|(_, r)| &r.decls) {
            add(&mut out, d);
        }
        // Last, so that they also win where one property says a part of another, as `border-color` does of `border`.
        out.sort_by_key(|d| d.important);
        out
    }
}

/// Adds a declaration that comes later, and so wins unless the one there is `!important`.
pub fn add<D: std::borrow::Borrow<Decl>>(out: &mut Vec<D>, d: D) {
    let new = d.borrow();
    if out.iter().any(|o| o.borrow().name == new.name && o.borrow().important && !new.important) {
        return;
    }
    out.retain(|o| o.borrow().name != d.borrow().name);
    out.push(d);
}

pub fn parse(text: &str) -> Sheet {
    let text = blank_comments(text);
    let mut sheet = Sheet::default();
    let mut vars = HashMap::new();
    let line_at = |pos: usize| text[..pos].matches('\n').count() + 1;
    let mut pos = 0;
    while pos < text.len() {
        let start = pos + text[pos..].len() - text[pos..].trim_start().len();
        if start >= text.len() {
            break;
        }
        let line = line_at(start);
        let Some(open) = find_top(&text, start, '{') else {
            sheet.errors.push(Error { line, message: say!("“{{” is missing after the selector", "Manca “{{” dopo il selettore") });
            break;
        };
        let close = find_top(&text, open + 1, '}');
        if close.is_none() {
            sheet.errors.push(Error { line, message: say!("This rule is missing its closing “}}”", "A questa regola manca la “}}” finale") });
        }
        let end = close.unwrap_or(text.len());
        let decls = declarations(&text, open + 1, end, &line_at, &mut sheet.errors);
        let head = text[start..open].trim();
        if head == ":root" {
            for d in decls {
                if d.name.starts_with("--") {
                    vars.insert(d.name, d.value);
                } else {
                    sheet.errors.push(Error { line: d.line, message: say!(":root can only hold --variables", ":root può contenere solo --variabili") });
                }
            }
        } else {
            match split_top(head, ',').into_iter().map(selector).collect::<Result<Vec<_>, _>>() {
                Ok(selectors) => sheet.rules.push(Rule { selectors, decls, line }),
                Err(message) => sheet.errors.push(Error { line, message }),
            }
        }
        pos = (end + 1).min(text.len());
    }
    for rule in &mut sheet.rules {
        rule.decls.retain_mut(|d| match expand(&d.value, &vars, 0) {
            Ok(v) => {
                d.value = v;
                true
            }
            Err(message) => {
                sheet.errors.push(Error { line: d.line, message });
                false
            }
        });
    }
    sheet
}

/// Replaces comments with spaces, so that positions and line numbers stay valid.
fn blank_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut quote = None;
    while let Some(c) = chars.next() {
        if quote.is_none() && c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            out.push_str("  ");
            let mut star = false;
            for c in chars.by_ref() {
                out.push(if c == '\n' { '\n' } else { ' ' });
                if star && c == '/' {
                    break;
                }
                star = c == '*';
            }
            continue;
        }
        match quote {
            Some(q) if q == c || c == '\n' => quote = None,
            None if c == '"' || c == '\'' => quote = Some(c),
            _ => {}
        }
        out.push(c);
    }
    out
}

/// Finds `what` outside of quotes and parentheses.
fn find_top(text: &str, from: usize, what: char) -> Option<usize> {
    let (mut quote, mut depth) = (None, 0usize);
    for (i, c) in text[from..].char_indices() {
        match quote {
            Some(q) => {
                if q == c || c == '\n' {
                    quote = None;
                }
                continue;
            }
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                continue;
            }
            None => {}
        }
        if c == what && depth == 0 {
            return Some(from + i);
        }
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            // An unclosed parenthesis must not swallow the following rules.
            '{' | '}' if what != c => depth = 0,
            '}' => return Some(from + i),
            _ => {}
        }
    }
    None
}

pub fn split_top(text: &str, sep: char) -> Vec<&str> {
    let mut out = vec![];
    let mut from = 0;
    while let Some(i) = find_top(text, from, sep) {
        out.push(text[from..i].trim());
        from = i + sep.len_utf8();
    }
    out.push(text[from..].trim());
    out
}

fn declarations(
    text: &str,
    from: usize,
    end: usize,
    line_at: &impl Fn(usize) -> usize,
    errors: &mut Vec<Error>,
) -> Vec<Decl> {
    let mut out: Vec<Decl> = vec![];
    let mut at = from;
    while at < end {
        let stop = find_top(&text[..end], at, ';').unwrap_or(end);
        let raw = &text[at..stop];
        let body = raw.trim();
        if !body.is_empty() {
            let line = line_at(at + raw.len() - raw.trim_start().len());
            match body.split_once(':') {
                Some((n, v)) if !v.trim().is_empty() && !n.trim().contains(char::is_whitespace) => {
                    let v = v.trim();
                    let forced = v.rsplit_once('!').filter(|(_, w)| w.trim().eq_ignore_ascii_case("important")).map(|(v, _)| v.trim_end());
                    out.push(Decl { name: n.trim().into(), value: forced.unwrap_or(v).into(), line, important: forced.is_some() })
                }
                _ => errors.push(Error { line, message: say!("“{body}” is not a “property: value” pair", "“{body}” non è una coppia “proprietà: valore”") }),
            }
        }
        at = stop + 1;
    }
    out
}

fn expand(value: &str, vars: &HashMap<String, String>, depth: usize) -> Result<String, String> {
    let Some(i) = value.find("var(") else { return Ok(value.into()) };
    if depth > 16 {
        return Err(say!("These variables refer to each other endlessly", "Le variabili si richiamano a vicenda all'infinito"));
    }
    let rest = &value[i + 4..];
    let end = find_top(rest, 0, ')').ok_or_else(|| say!("“var(” is missing its closing “)”", "A “var(” manca la “)” finale"))?;
    let (name, fallback) = match rest[..end].split_once(',') {
        Some((n, f)) => (n.trim(), Some(f.trim())),
        None => (rest[..end].trim(), None),
    };
    let v = vars.get(name).map(String::as_str).or(fallback).ok_or_else(|| say!("Unknown variable {name}", "Variabile {name} sconosciuta"))?;
    expand(&format!("{}{v}{}", &value[..i], &rest[end + 1..]), vars, depth + 1)
}

fn selector(text: &str) -> Result<Selector, String> {
    let mut parts = vec![];
    let mut direct = false;
    let mut rest = text.trim();
    if rest.is_empty() {
        return Err(say!("Empty selector", "Selettore vuoto"));
    }
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('>') {
            if direct || parts.is_empty() {
                return Err(say!("Misplaced “>” in “{text}”", "“>” fuori posto in “{text}”"));
            }
            direct = true;
            rest = r.trim_start();
            continue;
        }
        let (c, r) = compound(rest, text)?;
        parts.push((direct, c));
        direct = false;
        rest = r.trim_start();
    }
    if direct {
        return Err(say!("“{text}” ends with “>”", "“{text}” finisce con “>”"));
    }
    Ok(Selector(parts))
}

fn ident(text: &str) -> (&str, &str) {
    let end = text.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-')).unwrap_or(text.len());
    text.split_at(end)
}

fn compound<'a>(mut rest: &'a str, whole: &str) -> Result<(Compound, &'a str), String> {
    let mut c = Compound::default();
    let before = rest.len();
    if let Some(r) = rest.strip_prefix('*') {
        rest = r;
    } else {
        let (ty, r) = ident(rest);
        if !ty.is_empty() {
            c.ty = Some(ty.into());
            rest = r;
        }
    }
    loop {
        if let Some(r) = rest.strip_prefix('#') {
            let (name, r) = ident(r);
            if name.is_empty() {
                return Err(say!("A name is missing after “#” in “{whole}”", "Manca il nome dopo “#” in “{whole}”"));
            }
            c.name = Some(name.into());
            rest = r;
        } else if let Some(r) = rest.strip_prefix('[') {
            let end = find_top(r, 0, ']').ok_or_else(|| say!("“]” is missing in “{whole}”", "Manca “]” in “{whole}”"))?;
            c.attrs.push(attr(&r[..end])?);
            rest = &r[end + 1..];
        } else if let Some(r) = rest.strip_prefix(":nth-child(") {
            let end = r.find(')').ok_or_else(|| say!("“)” is missing in “{whole}”", "Manca “)” in “{whole}”"))?;
            c.nth = Some(r[..end].trim().parse().map_err(|_| say!("“:nth-child()” takes a plain number", "“:nth-child()” vuole un numero semplice"))?);
            rest = &r[end + 1..];
        } else if let Some(r) = rest.strip_prefix(':') {
            let (name, r) = ident(r);
            let Some((_, state)) = State::ALL.iter().find(|(n, _)| *n == name) else {
                let all: Vec<_> = State::ALL.iter().map(|(n, _)| format!(":{n}")).collect();
                return Err(say!("“:{name}” doesn't exist. The states are {}", "“:{name}” non esiste. Gli stati sono {}"; all.join(" ")));
            };
            c.states.push(*state);
            rest = r;
        } else {
            break;
        }
    }
    if rest.len() == before || rest.starts_with([':', '.']) {
        return Err(say!("“{rest}” isn't supported in the selector “{whole}”", "“{rest}” non è supportato nel selettore “{whole}”"));
    }
    Ok((c, rest))
}

fn attr(text: &str) -> Result<Attr, String> {
    let Some(eq) = text.find('=') else {
        return Ok(Attr { name: text.trim().into(), op: Op::Exists, value: String::new() });
    };
    let (mut name, value) = (text[..eq].trim(), text[eq + 1..].trim());
    let op = match name.chars().last() {
        Some('*') => Op::Contains,
        Some('^') => Op::Starts,
        Some('$') => Op::Ends,
        _ => Op::Equals,
    };
    if op != Op::Equals {
        name = name[..name.len() - 1].trim();
    }
    if name.is_empty() {
        return Err(say!("The attribute name is missing in “[{text}]”", "Manca il nome dell'attributo in “[{text}]”"));
    }
    Ok(Attr { name: name.into(), op, value: value.trim_matches(['"', '\'']).into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct E(Vec<(&'static str, &'static str, usize)>);
    impl Element for E {
        fn ty(&self) -> &str {
            self.0.last().unwrap().0
        }
        fn name(&self) -> &str {
            self.0.last().unwrap().1
        }
        fn index(&self) -> usize {
            self.0.last().unwrap().2
        }
        fn parent(&self) -> Option<Self> {
            (self.0.len() > 1).then(|| E(self.0[..self.0.len() - 1].to_vec()))
        }
        fn state(&self, state: State) -> bool {
            self.0.last().unwrap().0.ends_with("Button") && state.is_in("ActivePointerOver")
        }
        fn attr(&self, name: &str) -> Option<String> {
            (name == "title").then(|| "Firefox — 2 windows".into())
        }
    }
    fn icon() -> E {
        E(vec![("Taskbar.TaskbarFrame", "", 1), ("Taskbar.TaskListButton", "", 3), ("Windows.UI.Xaml.Controls.Grid", "IconPanel", 1), ("Windows.UI.Xaml.Controls.Image", "Icon", 2)])
    }
    fn hits(sel: &str) -> bool {
        let s = parse(&format!("{sel} {{ a: b }}"));
        assert_eq!(s.errors, vec![], "{sel}");
        s.rules[0].selectors.iter().any(|x| x.matches(&icon()))
    }

    #[test]
    fn selectors() {
        for s in ["Image", "#Icon", "Image#Icon", "*", "TaskListButton Image", "Grid > Image", "TaskbarFrame Grid#IconPanel>#Icon",
            "TaskListButton:nth-child(3) #Icon", "[title*=firefox]", "[title^='Fire']", "Foo, #Icon", "TaskListButton:active:hover #Icon"] {
            assert!(hits(s), "{s}");
        }
        for s in ["Grid", "TaskListButton > Image", "TaskListButton:nth-child(2) Image", "[title=Firefox]", "Image Image", "TaskListButton:pressed Image"] {
            assert!(!hits(s), "{s}");
        }
    }

    #[test]
    fn start_menu_rules_are_apart() {
        let all = parse("TextBlock, StartMenu > #Logo { opacity: 1 } StartMenu { color: red } #Icon { opacity: 0 }");
        let (mut bar, mut start) = (all.clone(), all);
        bar.keep(false);
        start.keep(true);
        assert_eq!(bar.rules.len(), 2);
        assert_eq!(bar.rules[0].selectors, parse("TextBlock {}").rules[0].selectors);
        assert_eq!(start.rules.len(), 2);
        assert_eq!(start.rules[0].selectors, parse("#Logo {}").rules[0].selectors);
        assert_eq!(start.rules[1].selectors, parse("#MainMenu {}").rules[0].selectors);
    }

    #[test]
    fn states() {
        let is = |s: State, v: &str| s.is_in(v);
        assert!(is(State::Active, "ActiveNormal") && is(State::Active, "WindowSharingActive") && is(State::Active, "CheckedPointerOver"));
        assert!(!is(State::Active, "InactiveNormal") && !is(State::Active, "Unchecked"));
        assert!(is(State::Running, "InactiveRunningIndicator") && !is(State::Running, "NoRunningIndicator"));
        assert!(!is(State::Attention, "RequestingAttentionMultiWindowMargin"));
        for v in ["MultiWindowActive", "MultiWindowSharingActive"] {
            assert!(is(State::Active, v) && is(State::Multiple, v), "{v}");
        }
        assert!(is(State::Hover, "MultiWindowPointerOver") && is(State::Multiple, "TaskErrorMultiWindow") && is(State::Multiple, "RequestingAttentionMulti"));
        // Those of a loading bar.
        assert!(is(State::Error, "UpdatingError") && is(State::Paused, "Paused") && !is(State::Error, "Updating"));
        assert!(!is(State::Multiple, "ActiveNormal") && !is(State::Active, "MultiWindowNormal"));
        assert!(parse("A:foo { b: c }").errors[0].message.contains(":active"));
    }

    #[test]
    fn child_combinator_backtracks() {
        let e = E(vec![("A", "", 1), ("B", "", 1), ("X", "", 1), ("B", "", 1), ("C", "", 1)]);
        let s = parse("A > B C { a: b }");
        assert!(s.rules[0].selectors[0].matches(&e));
    }

    #[test]
    fn cascade_uses_specificity_then_order() {
        let s = parse("#Icon { width: 1 } Image { width: 2; height: 3 } Image { height: 4 }");
        let e = icon();
        let got: Vec<_> = s.cascade(&e).iter().map(|d| (d.name.as_str(), d.value.as_str())).collect();
        assert_eq!(got, [("height", "4"), ("width", "1")]);
    }

    #[test]
    fn important_wins_over_stronger_selectors() {
        let s = parse("Image { width: 1 !important; height: 1 ! IMPORTANT; border: 0 !important } #Icon { width: 2; height: 2 !important; border-color: red }");
        assert_eq!(s.errors, []);
        let got: Vec<_> = s.cascade(&icon()).iter().map(|d| (d.name.as_str(), d.value.as_str())).collect();
        assert_eq!(got, [("border-color", "red"), ("width", "1"), ("border", "0"), ("height", "2")]);
        assert_eq!(parse("A { content: \"wow!\" }").rules[0].decls[0].value, "\"wow!\"");
    }

    #[test]
    fn variables_comments_and_lines() {
        let s = parse(":root { --a: #fff; --b: var(--a) }\n/* { ; */\nGrid {\n  color: var(--b);\n  x: var(--no, 3px);\n  y: var(--no);\n}");
        assert_eq!(s.rules[0].line, 3);
        assert_eq!(s.rules[0].decls[0].value, "#fff");
        assert_eq!(s.rules[0].decls[1].value, "3px");
        assert_eq!(s.errors, [Error { line: 6, message: "Unknown variable --no".into() }]);
    }

    #[test]
    fn quoted_and_nested_punctuation() {
        let s = parse("Image { icon: url(\"C:/a;b}.png\"); background: linear-gradient(90deg, rgb(1,2,3), red) }");
        assert_eq!(s.errors, []);
        assert_eq!(s.rules[0].decls[0].value, "url(\"C:/a;b}.png\")");
        assert_eq!(s.rules[0].decls.len(), 2);
    }

    #[test]
    fn half_typed_input_never_panics() {
        let whole = "/* è */ :root{--a:var(--a)} Grid#x[a*='b']:nth-child(2) > B, C { w: var(--a, 'x'); z: url(\"q\") }";
        for (i, _) in whole.char_indices() {
            parse(&whole[..i]);
            parse(&whole[i..]);
        }
        assert!(!parse("Grid { width 3 }").errors.is_empty());
        assert!(!parse("Grid:focus { width: 3 }").errors.is_empty());
        assert!(!parse(":root{--a:var(--a)} G { x: var(--a) }").errors.is_empty());
    }
}
