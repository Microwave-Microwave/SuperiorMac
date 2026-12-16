use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandBarResult {
    pub id: String,
    pub kind: String, // "calc" | "action" | "app" | "snippet" | "clipboard"
    pub title: String,
    pub subtitle: String,
    pub payload: String,
    pub score: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimerState {
    pub active: bool,
    pub label: String,
    pub total_secs: u64,
    pub remaining_secs: u64,
    pub started_at_epoch: Option<i64>,
}

impl Default for TimerState {
    fn default() -> Self {
        Self {
            active: false,
            label: "Pomodoro".to_string(),
            total_secs: 25 * 60,
            remaining_secs: 25 * 60,
            started_at_epoch: None,
        }
    }
}

impl TimerState {
    pub fn start(&mut self, label: &str, minutes: u64) {
        let secs = (minutes.max(1)) * 60;
        self.active = true;
        self.label = label.to_string();
        self.total_secs = secs;
        self.remaining_secs = secs;
        self.started_at_epoch = Some(chrono::Utc::now().timestamp());
    }

    pub fn stop(&mut self) {
        self.active = false;
        self.started_at_epoch = None;
    }

    pub fn current_snapshot(&self) -> Self {
        let mut copy = self.clone();
        if self.active {
            if let Some(start) = self.started_at_epoch {
                let elapsed = (chrono::Utc::now().timestamp() - start).max(0) as u64;
                copy.remaining_secs = self.total_secs.saturating_sub(elapsed);
                if copy.remaining_secs == 0 {
                    copy.active = false;
                }
            }
        }
        copy
    }
}

/// Evaluates simple arithmetic expressions like `1920 / 2`, `(25 + 15) * 3`, `1440 * 0.75` for the Command Bar.
pub fn eval_simple_math(expr: &str) -> Option<f64> {
    let s = expr.trim();
    if s.is_empty() || !s.chars().any(|c| "+-*/%".contains(c)) {
        return None;
    }
    if !s
        .chars()
        .all(|c| c.is_ascii_digit() || "+-*/(). ".contains(c))
    {
        return None;
    }
    let tokens = tokenize_math(s)?;
    let mut pos = 0usize;
    let val = parse_add_sub(&tokens, &mut pos)?;
    if pos == tokens.len() && val.is_finite() {
        Some((val * 1_000_000.0).round() / 1_000_000.0)
    } else {
        None
    }
}

#[derive(Debug, Clone)]
enum Tok {
    Num(f64),
    Op(char),
    LParen,
    RParen,
}

fn tokenize_math(s: &str) -> Option<Vec<Tok>> {
    let mut out = Vec::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            ' ' => i += 1,
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            c @ ('+' | '-' | '*' | '/') => {
                out.push(Tok::Op(c));
                i += 1;
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let num: f64 = s[start..i].parse().ok()?;
                out.push(Tok::Num(num));
            }
            _ => return None,
        }
    }
    Some(out)
}

fn parse_add_sub(toks: &[Tok], pos: &mut usize) -> Option<f64> {
    let mut lhs = parse_mul_div(toks, pos)?;
    while let Some(Tok::Op(op @ ('+' | '-'))) = toks.get(*pos) {
        *pos += 1;
        let rhs = parse_mul_div(toks, pos)?;
        lhs = if *op == '+' { lhs + rhs } else { lhs - rhs };
    }
    Some(lhs)
}

fn parse_mul_div(toks: &[Tok], pos: &mut usize) -> Option<f64> {
    let mut lhs = parse_atom(toks, pos)?;
    while let Some(Tok::Op(op @ ('*' | '/'))) = toks.get(*pos) {
        *pos += 1;
        let rhs = parse_atom(toks, pos)?;
        lhs = if *op == '*' {
            lhs * rhs
        } else if rhs.abs() > 1e-12 {
            lhs / rhs
        } else {
            return None;
        };
    }
    Some(lhs)
}

fn parse_atom(toks: &[Tok], pos: &mut usize) -> Option<f64> {
    match toks.get(*pos)? {
        Tok::Num(v) => {
            *pos += 1;
            Some(*v)
        }
        Tok::Op('-') => {
            *pos += 1;
            Some(-parse_atom(toks, pos)?)
        }
        Tok::LParen => {
            *pos += 1;
            let v = parse_add_sub(toks, pos)?;
            if matches!(toks.get(*pos), Some(Tok::RParen)) {
                *pos += 1;
                Some(v)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn fuzzy_score(query: &str, haystack: &str) -> i32 {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return 1;
    }
    let h = haystack.to_lowercase();
    if h == q {
        return 100;
    }
    if h.starts_with(&q) {
        return 85;
    }
    if h.contains(&q) {
        return 60;
    }
    // Subsequence match
    let mut qi = q.chars().peekable();
    for ch in h.chars() {
        if qi.peek() == Some(&ch) {
            qi.next();
        }
    }
    if qi.peek().is_none() {
        35
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_bar_math_eval() {
        assert_eq!(eval_simple_math("(1440 - 16) / 2"), Some(712.0));
        assert_eq!(eval_simple_math("12 * 3 + 4"), Some(40.0));
        assert_eq!(eval_simple_math("hello"), None);
    }
}
