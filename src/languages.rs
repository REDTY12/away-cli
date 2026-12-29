#[derive(Debug)]
pub(crate) struct Token {
    pub text: String,
    pub start: usize,
    pub end: usize,
    pub string: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Syntax {
    JavaScript,
    Python,
    Json,
    Toml,
    Yaml,
}

/// A deliberately small lexer: comments and Python docstrings are not code.
/// Interpolated templates and incomplete strings are excluded from static analysis.
pub(crate) fn tokens(source: &str, syntax: Syntax) -> Vec<Token> {
    let python = syntax == Syntax::Python;
    let js = syntax == Syntax::JavaScript;
    let b = source.as_bytes();
    let mut result: Vec<Token> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if (matches!(syntax, Syntax::Python | Syntax::Toml | Syntax::Yaml) && b[i] == b'#')
            || (js && b.get(i..i + 2) == Some(b"//"))
        {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if js && b.get(i..i + 2) == Some(b"/*") {
            i += 2;
            while i + 1 < b.len() && &b[i..i + 2] != b"*/" {
                i += 1;
            }
            i = (i + 2).min(b.len());
            continue;
        }
        if js
            && b[i] == b'/'
            && result.last().is_none_or(|t| {
                !t.string
                    && matches!(
                        t.text.as_str(),
                        "=" | "(" | "[" | "," | ":" | "return" | "=>" | "!" | ";" | "{"
                    )
            })
        {
            // Regex literals are data, including any apparent quotes or imports inside.
            i += 1;
            let mut in_class = false;
            while i < b.len() && b[i] != b'\n' {
                if b[i] == b'\\' {
                    i = (i + 2).min(b.len());
                    continue;
                }
                if b[i] == b'[' {
                    in_class = true;
                }
                if b[i] == b']' {
                    in_class = false;
                }
                if b[i] == b'/' && !in_class {
                    i += 1;
                    break;
                }
                i += 1;
            }
            while i < b.len() && b[i].is_ascii_alphabetic() {
                i += 1;
            }
            continue;
        }
        if b[i] == b'"' || b[i] == b'\'' && syntax != Syntax::Json || b[i] == b'`' && js {
            let quote = b[i];
            let start = i;
            let triple = matches!(syntax, Syntax::Python | Syntax::Toml)
                && b.get(i..i + 3).is_some_and(|s| s == [quote; 3]);
            let literal = quote == b'\'' && matches!(syntax, Syntax::Toml | Syntax::Yaml);
            i += if triple { 3 } else { 1 };
            let content = i;
            let mut closed = false;
            while i < b.len() {
                if b[i] == b'\\' && !literal {
                    i = (i + 2).min(b.len());
                    continue;
                }
                if literal && syntax == Syntax::Yaml && b.get(i..i + 2) == Some(b"''") {
                    i += 2;
                    continue;
                }
                if b[i] == quote && (!triple || b.get(i..i + 3).is_some_and(|s| s == [quote; 3])) {
                    closed = true;
                    break;
                }
                if b[i] == b'\n' && quote != b'`' && !triple {
                    break;
                }
                i += 1;
            }
            if closed {
                let raw = &source[content..i];
                let f_string = python
                    && result.last().is_some_and(|t| {
                        !t.string
                            && t.end == start
                            && matches!(t.text.to_ascii_lowercase().as_str(), "f" | "fr" | "rf")
                    });
                if !triple && !f_string && !(quote == b'`' && raw.contains("${")) {
                    result.push(Token {
                        text: if literal {
                            raw.replace("''", "'")
                        } else {
                            raw.replace("\\\\", "\\").replace("\\/", "/")
                        },
                        start,
                        end: i + 1,
                        string: true,
                    });
                }
                i += if triple { 3 } else { 1 };
            }
            continue;
        }
        let start = i;
        if b[i].is_ascii_alphabetic() || matches!(b[i], b'_' | b'$') {
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'_' | b'$')) {
                i += 1;
            }
        } else {
            i += source[i..].chars().next().map_or(1, char::len_utf8);
        }
        result.push(Token {
            text: source[start..i].into(),
            start,
            end: i,
            string: false,
        });
    }
    result
}

pub(crate) fn imports(tokens: &[Token]) -> Vec<&Token> {
    let mut found = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        if t.string || i > 0 && tokens[i - 1].text == "." {
            continue;
        }
        if t.text == "require"
            && tokens.get(i + 1).is_some_and(|t| t.text == "(")
            && tokens.get(i + 3).is_some_and(|t| t.text == ")")
            && let Some(s) = tokens.get(i + 2).filter(|s| s.string)
        {
            found.push(s);
        }
        if t.text == "import" || t.text == "export" {
            if t.text == "export"
                && tokens
                    .get(i + 1)
                    .is_some_and(|s| !matches!(s.text.as_str(), "{" | "*" | "type"))
            {
                continue;
            }
            if let Some(s) = tokens.get(i + 1).filter(|s| s.string && t.text == "import") {
                found.push(s);
                continue;
            }
            // Dynamic import(), import.meta, and unrelated later statements are excluded.
            if tokens
                .get(i + 1)
                .is_some_and(|s| matches!(s.text.as_str(), "(" | "."))
            {
                continue;
            }
            let mut braces = 0usize;
            for pair in tokens[i + 1..].windows(2) {
                if matches!(pair[0].text.as_str(), ";" | "import" | "export") {
                    break;
                }
                if !pair[0].string && pair[0].text == "{" {
                    braces += 1;
                }
                if !pair[0].string && pair[0].text == "}" {
                    braces = braces.saturating_sub(1);
                }
                if !pair[0].string && pair[0].text == "from" && braces == 0 && pair[1].string {
                    found.push(&pair[1]);
                    break;
                }
            }
        }
    }
    found.sort_by_key(|s| s.start);
    found.dedup_by_key(|s| s.start);
    found
}
