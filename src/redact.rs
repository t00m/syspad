//! Finds secrets in text, such as passwords, tokens and private keys, and hides them.

use std::ops::Range;

/// What replaces each secret.
pub const MARK: &str = "[REDACTED]";

/// Key names that hold a secret when a value follows them.
const KEYS: &[&str] = &[
    "password",
    "passwd",
    "passphrase",
    "secret",
    "token",
    "apikey",
    "api_key",
    "api-key",
    "accesskey",
    "access_key",
    "private_key",
    "privatekey",
    "credential",
];

/// Token prefixes of well known services, with the shortest real length.
const PREFIXES: &[(&str, usize)] = &[
    ("ghp_", 30),
    ("gho_", 30),
    ("ghu_", 30),
    ("ghs_", 30),
    ("ghr_", 30),
    ("github_pat_", 40),
    ("glpat-", 20),
    ("xoxb-", 20),
    ("xoxp-", 20),
    ("xoxa-", 20),
    ("xoxr-", 20),
    ("xoxs-", 20),
    ("sk_live_", 20),
    ("rk_live_", 20),
    ("sk-", 32),
];

/// The text with every secret replaced by `[REDACTED]`, and how many were found.
pub fn redact(text: &str) -> (String, usize) {
    let spans = find(text);
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for span in &spans {
        out.push_str(&text[last..span.start]);
        out.push_str(MARK);
        last = span.end;
    }
    out.push_str(&text[last..]);
    (out, spans.len())
}

/// The byte ranges of all secrets, sorted and never overlapping.
pub fn find(text: &str) -> Vec<Range<usize>> {
    let mut spans = private_keys(text);
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        let shift = |r: Range<usize>| r.start + start..r.end + start;
        spans.extend(key_values(body).into_iter().map(shift));
        spans.extend(url_passwords(body).into_iter().map(shift));
        spans.extend(tokens(body).into_iter().map(shift));
        start += line.len();
    }
    spans.retain(|r| !r.is_empty() && &text[r.clone()] != MARK);
    spans.sort_by_key(|r| (r.start, std::cmp::Reverse(r.end)));
    let mut merged: Vec<Range<usize>> = Vec::new();
    for span in spans {
        match merged.last_mut() {
            Some(last) if span.start < last.end => last.end = last.end.max(span.end),
            _ => merged.push(span),
        }
    }
    merged
}

/// The body of each PEM private key block, between its BEGIN and END lines.
fn private_keys(text: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("-----BEGIN ") {
        let begin = from + at;
        let Some(eol) = text[begin..].find('\n').map(|n| begin + n + 1) else { break };
        let head = &text[begin..eol];
        if !head.contains("PRIVATE KEY-----") {
            from = eol;
            continue;
        }
        // Without an END line the key runs to the end of the text.
        let end = text[eol..].find("-----END ").map_or(text.len(), |n| eol + n);
        let body = text[eol..end].trim_end_matches(['\n', '\r']);
        spans.push(eol..eol + body.len());
        from = end.max(eol);
        if end == text.len() {
            break;
        }
    }
    spans
}

fn is_key_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')
}

/// Values after keys such as `password=`, `token:` or `Authorization:`, in one line.
fn key_values(line: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut i = 0;
    let bytes = line.as_bytes();
    while i < line.len() {
        let c = bytes[i] as char;
        let starts_word = is_key_char(c) && (i == 0 || !is_key_char(bytes[i - 1] as char));
        if !starts_word {
            i += 1;
            continue;
        }
        let end = line[i..].find(|c: char| !is_key_char(c)).map_or(line.len(), |n| i + n);
        let key = line[i..end].to_ascii_lowercase();
        let authorization = key.ends_with("authorization");
        // `passwd: files` in nsswitch.conf names a database, not a password.
        if key == "passwd" && line[end..].trim_start().starts_with(':') {
            i = end;
            continue;
        }
        if (authorization || KEYS.iter().any(|k| key.contains(k)))
            && let Some(span) = value_after(line, end, authorization)
        {
            i = span.end.max(end);
            spans.push(span);
            continue;
        }
        i = end;
    }
    spans
}

/// The value after the key that ends at `from`, if a `=` or `:` follows it.
fn value_after(line: &str, from: usize, authorization: bool) -> Option<Range<usize>> {
    let rest = &line[from..];
    // A quoted key, such as "password": "x" in JSON.
    let after_quote = rest.strip_prefix(['"', '\'']).unwrap_or(rest);
    let spaced = after_quote.trim_start_matches([' ', '\t']);
    let sep = spaced.chars().next()?;
    if (sep != '=' && sep != ':') || spaced.starts_with("://") || spaced.starts_with("::") {
        return None;
    }
    let after_sep = &spaced[1..];
    let after_sep = after_sep.strip_prefix('=').unwrap_or(after_sep);
    let value = after_sep.trim_start_matches([' ', '\t']);
    let start = line.len() - value.len();
    let spaced_out = value.len() < after_sep.len();
    let range = if let Some(q) = value.chars().next().filter(|c| *c == '"' || *c == '\'') {
        let close = value[1..].find(q)?;
        start + 1..start + 1 + close
    } else if authorization {
        // Keep the scheme, such as Bearer or Basic, and hide the word after it.
        let mut words = value.split_whitespace();
        let first = words.next().unwrap_or("");
        let scheme = first.chars().all(|c| c.is_ascii_alphabetic()) && words.next().is_some();
        let at = if scheme { line.len() - value[first.len()..].trim_start().len() } else { start };
        at..line[at..].find(char::is_whitespace).map_or(line.len(), |n| at + n)
    } else if spaced_out {
        // `key = a b` or `key: a b` in a config file: the value is the rest of the line.
        start..start + value.trim_end().trim_end_matches([',', ';']).len()
    } else {
        // `key=value` among other words: the value ends at the next blank or separator.
        let len = value.find(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '&' | '}' | ')' | '"' | '\'')).unwrap_or(value.len());
        start..start + len
    };
    let found = &line[range.clone()];
    let placeholder = found.is_empty()
        || found == MARK
        || found.chars().all(|c| c == '*' || c == 'x' || c == 'X')
        || found.starts_with('$')
        || found.starts_with("{{")
        || (found.starts_with('<') && found.ends_with('>'))
        || found.starts_with('%');
    (!placeholder).then_some(range)
}

/// The password in URLs such as `https://user:password@host`.
fn url_passwords(line: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut from = 0;
    while let Some(at) = line[from..].find("://") {
        let auth_start = from + at + 3;
        let auth_end = line[auth_start..].find(|c: char| c == '/' || c.is_whitespace() || c == '"' || c == '\'').map_or(line.len(), |n| auth_start + n);
        let authority = &line[auth_start..auth_end];
        if let Some(at_sign) = authority.rfind('@')
            && let Some(colon) = authority[..at_sign].find(':')
        {
            let range = auth_start + colon + 1..auth_start + at_sign;
            if !range.is_empty() {
                spans.push(range);
            }
        }
        from = auth_end.max(auth_start);
    }
    spans
}

/// Tokens that look like keys of well known services, anywhere in the line.
fn tokens(line: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut i = 0;
    let bytes = line.as_bytes();
    while i < line.len() {
        if !is_key_char(bytes[i] as char) || (i > 0 && is_key_char(bytes[i - 1] as char)) {
            i += 1;
            continue;
        }
        let end = line[i..].find(|c: char| !is_key_char(c)).map_or(line.len(), |n| i + n);
        let word = line[i..end].trim_end_matches(['.', '-']);
        if is_token(word) {
            spans.push(i..i + word.len());
        }
        i = end;
    }
    spans
}

fn is_token(word: &str) -> bool {
    let aws = (word.starts_with("AKIA") || word.starts_with("ASIA"))
        && word.len() == 20
        && word.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    let known = PREFIXES.iter().any(|(p, min)| word.starts_with(p) && word.len() >= *min && !word.contains('.'));
    let parts: Vec<_> = word.split('.').collect();
    let jwt = word.starts_with("eyJ") && parts.len() == 3 && parts.iter().all(|p| p.len() >= 10);
    aws || known || jwt
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(text: &str) -> String {
        redact(text).0
    }

    #[test]
    fn plain_text_is_unchanged() {
        let text = "Failed password for root from 10.0.0.1 port 22\nauth required pam_unix.so\n";
        assert_eq!(redact(text), (text.to_string(), 0));
    }

    #[test]
    fn key_value_pairs_in_logs() {
        assert_eq!(r("user=bob password=hunter2 host=db1"), "user=bob password=[REDACTED] host=db1");
        assert_eq!(r("DB_PASSWORD=s3cr3t ./run.sh"), "DB_PASSWORD=[REDACTED] ./run.sh");
        assert_eq!(r("GET /api?token=abc123&page=2"), "GET /api?token=[REDACTED]&page=2");
    }

    #[test]
    fn config_files_hide_the_rest_of_the_line() {
        assert_eq!(r("password = correct horse battery\n"), "password = [REDACTED]\n");
        assert_eq!(r("  client_secret: abc def\r\n"), "  client_secret: [REDACTED]\r\n");
    }

    #[test]
    fn quoted_values_keep_their_quotes() {
        assert_eq!(r(r#"{"password": "p@ss w0rd", "user": "x"}"#), r#"{"password": "[REDACTED]", "user": "x"}"#);
        assert_eq!(r("api_key='k-123'"), "api_key='[REDACTED]'");
    }

    #[test]
    fn authorization_headers_keep_the_scheme() {
        assert_eq!(r("Authorization: Bearer eyJhbGciOi.x.y"), "Authorization: Bearer [REDACTED]");
        assert_eq!(r("Proxy-Authorization: Basic dXNlcjpwYXNz"), "Proxy-Authorization: Basic [REDACTED]");
        assert_eq!(r("X-Authorization:[key-id=1] Vary:[gzip]"), "X-Authorization:[REDACTED] Vary:[gzip]");
        assert_eq!(r("authorization: abc123 next"), "authorization: [REDACTED] next");
    }

    #[test]
    fn placeholders_and_variables_are_not_secrets() {
        for text in ["passwd:     files systemd", "-sPDFPassword=%a", "password=$DB_PASS", "password: {{ vault_pw }}", "password=********", "token=<token>", "password=%PASS%", "password:"] {
            assert_eq!(redact(text).1, 0, "{text}");
        }
    }

    #[test]
    fn urls_lose_their_password_only() {
        assert_eq!(r("git clone https://bob:t0k3n@git.example.com/x.git"), "git clone https://bob:[REDACTED]@git.example.com/x.git");
        assert_eq!(r("postgres://app:pw@db:5432/app"), "postgres://app:[REDACTED]@db:5432/app");
        assert_eq!(redact("ssh://git@host/x and http://host:8080/").1, 0);
    }

    #[test]
    fn known_tokens_anywhere() {
        let gh = format!("ghp_{}", "a".repeat(36));
        assert_eq!(r(&format!("token {gh} expired")), "token [REDACTED] expired");
        assert_eq!(r("key AKIAIOSFODNN7EXAMPLE."), "key [REDACTED].");
        assert_eq!(redact("AKIA is short and ghp_x too").1, 0);
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";
        assert_eq!(r(&format!("cookie {jwt}")), "cookie [REDACTED]");
    }

    #[test]
    fn private_key_bodies() {
        let text = "id:\n-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXk\nAAAAB3NzaC1\n-----END OPENSSH PRIVATE KEY-----\nend\n";
        assert_eq!(r(text), "id:\n-----BEGIN OPENSSH PRIVATE KEY-----\n[REDACTED]\n-----END OPENSSH PRIVATE KEY-----\nend\n");
        let public = "-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----\n";
        assert_eq!(redact(public).1, 0);
    }

    #[test]
    fn a_key_without_end_hides_the_rest() {
        assert_eq!(r("-----BEGIN RSA PRIVATE KEY-----\nMIIE\nabc\n"), "-----BEGIN RSA PRIVATE KEY-----\n[REDACTED]\n");
    }

    #[test]
    fn redacting_twice_changes_nothing() {
        let once = r("password=x token: abc https://u:p@h\n");
        assert_eq!(redact(&once), (once.clone(), 0));
    }

    #[test]
    fn counts_each_secret() {
        assert_eq!(redact("password=a\nsecret=b\n").1, 2);
    }

    #[test]
    fn unicode_text_is_safe() {
        assert_eq!(r("contraseña password=ñandú café"), "contraseña password=[REDACTED] café");
    }
}
