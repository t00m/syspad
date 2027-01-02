//! Replaces names of hosts, addresses and customers by stand-ins such as `HOST-1`, and puts the real ones back.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

/// The user's own words, one per line. The file stays on this computer.
pub const FILE_NAME: &str = ".syspad.names";

/// Properties whose values are names.
const PROPERTIES: &[(&str, Kind)] =
    &[("Server", Kind::Host), ("Host", Kind::Host), ("Hostname", Kind::Host), ("Company", Kind::Name), ("Customer", Kind::Name), ("Author", Kind::Name)];

/// Shorter words of the user only count as whole words.
const INSIDE_FROM: usize = 4;

/// Ends of names that no file has. Names of countries need three parts: `a.sh` is a file.
const DOMAINS: &[&str] = &[
    "com", "net", "org", "edu", "gov", "mil", "int", "info", "biz", "eu", "io", "cloud", "local", "localdomain", "lan", "corp", "internal", "intranet", "intra",
    "private", "home", "arpa", "example", "test", "invalid",
];

/// Ends of files with two letters that are no country.
const ENDINGS: &[&str] = &["gz", "xz", "bz", "js", "ts", "rb", "db", "hh", "ko"];

/// Accounts that say nothing about a person.
const ACCOUNTS: &[&str] = &["root", "admin", "administrator", "git", "oracle", "postgres", "mysql", "ansible", "ubuntu", "ec2-user", "sapadm", "daaadm"];

static STAND_IN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:HOST|ADDRESS|MAIL|NAME)-[0-9]+").expect("the pattern is valid"));
static MAIL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([\p{L}\p{N}._%+-]+)@([\p{L}\p{N}][\p{L}\p{N}.-]*)").expect("the pattern is valid"));
static RUN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{L}\p{N}][\p{L}\p{N}.-]*").expect("the pattern is valid"));
static COLONS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9A-Fa-f:]*:[0-9A-Fa-f:]*:[0-9A-Fa-f:.]*").expect("the pattern is valid"));
static IPV4: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]+(?:\.[0-9]+){3}").expect("the pattern is valid"));
// Names such as `db01` or `web-prod-03`. In capitals they are often transactions of SAP, such as SM01.
static NUMBERED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[a-z]{2,}(?:-[a-z]+)*-?0[0-9]+").expect("the pattern is valid"));
static UNC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\\\([\p{L}\p{N}][\p{L}\p{N}.-]*)\\").expect("the pattern is valid"));

pub fn path(notes_dir: &Path) -> PathBuf {
    notes_dir.join(FILE_NAME)
}

/// The words of the user. A missing file has none; one that can't be read is an error, so nothing leaves without them.
pub fn load(notes_dir: &Path) -> io::Result<String> {
    match std::fs::read_to_string(path(notes_dir)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        text => text,
    }
}

pub fn save(notes_dir: &Path, words: &str) -> io::Result<()> {
    crate::store::write_atomic(&path(notes_dir), words)
}

/// What a name stands for, which gives its stand-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Name,
    Mail,
    Address,
    Host,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::Name => "NAME",
            Kind::Mail => "MAIL",
            Kind::Address => "ADDRESS",
            Kind::Host => "HOST",
        }
    }
}

/// The names found in some texts, and the stand-in of each.
#[derive(Default)]
pub struct Names {
    /// Finds every name, the longest first.
    pattern: Option<Regex>,
    /// Names in lower case with their kind.
    kinds: BTreeMap<String, Kind>,
    /// The user's words in lower case.
    words: Vec<String>,
    /// Each spelling has its own stand-in, so the way back is exact.
    stand_ins: BTreeMap<String, String>,
    /// Stand-ins the texts already had, which would be changed on the way back.
    taken: BTreeSet<String>,
    next: BTreeMap<Kind, usize>,
}

/// Names from the metadata of all notes: a note can name a server that only another one lists.
#[derive(Clone, Default)]
pub struct Known(Vec<(String, Kind)>);

impl Known {
    pub fn of(dictionary: &crate::dictionary::Dictionary) -> Self {
        let values = |key: &str, kind: Kind| dictionary.properties.get(key).into_iter().flat_map(move |p| p.values.keys().map(move |v| (v.clone(), kind)));
        Self(PROPERTIES.iter().flat_map(|(key, kind)| values(key, *kind)).collect())
    }
}

/// True if no letter or digit touches the range, so it is not a part of a longer word.
fn stands_alone(text: &str, r: &Range<usize>) -> bool {
    let open = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    open(text[..r.start].chars().next_back()) && open(text[r.end..].chars().next())
}

fn is_domain(name: &str) -> bool {
    let labels: Vec<&str> = name.split('.').collect();
    let last = labels[labels.len() - 1].to_lowercase();
    labels.iter().all(|l| !l.is_empty())
        && ((labels.len() > 1 && DOMAINS.contains(&last.as_str())) || (labels.len() > 2 && last.len() == 2 && last.chars().all(|c| c.is_ascii_alphabetic()) && !ENDINGS.contains(&last.as_str())))
}

/// Masks and addresses that are the same everywhere say nothing.
fn tells(address: Ipv4Addr) -> bool {
    !(address.is_loopback() || address.octets()[0] == 0 || address.octets()[0] == 255)
}

impl Names {
    /// Learns the names in the texts: hosts, addresses, mail addresses and the user's words.
    pub fn new(texts: &[&str], words: &str, known: &Known) -> Result<Names, String> {
        let words = words.lines().map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()).collect();
        let mut names = Names { words, ..Names::default() };
        for (value, kind) in &known.0 {
            names.add_value(value, *kind);
        }
        for text in texts {
            names.taken.extend(STAND_IN.find_iter(text).map(|m| m.as_str().to_string()));
            names.learn(text);
        }
        let mut found: Vec<(&String, bool)> = names.kinds.keys().map(|k| (k, false)).chain(names.words.iter().map(|w| (w, true))).collect();
        if found.is_empty() {
            return Ok(names);
        }
        found.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
        let one = |(name, word): &(&String, bool)| {
            let name = regex::escape(name);
            // A word inside a longer one hides all of it: `acmeprod01` also tells the customer.
            if *word { format!(r"[\p{{L}}\p{{N}}]*{name}[\p{{L}}\p{{N}}]*") } else { name }
        };
        let pattern = found.iter().map(one).collect::<Vec<_>>().join("|");
        let built = regex::RegexBuilder::new(&pattern).case_insensitive(true).size_limit(200 << 20).build();
        names.pattern = Some(built.map_err(|e| e.to_string())?);
        Ok(names)
    }

    fn add(&mut self, name: &str, kind: Kind) {
        let name = name.trim_matches(['.', '-']).to_lowercase();
        // `a` or `db` alone would change half of the text.
        if name.chars().count() > 2 && name != "localhost" {
            self.kinds.entry(name).or_insert(kind);
        }
    }

    fn add_host(&mut self, name: &str) {
        let name = name.trim_matches(['.', '-']);
        if let Ok(address) = name.parse::<Ipv4Addr>() {
            return if tells(address) { self.add(name, Kind::Address) };
        }
        self.add(name, Kind::Host);
        // `db1` of `db1.acme.com`, but not `mail` or `www`.
        if let Some((short, _)) = name.split_once('.')
            && short.contains(|c: char| c.is_ascii_digit() || c == '-')
        {
            self.add(short, Kind::Host);
        }
    }

    fn add_value(&mut self, value: &str, kind: Kind) {
        let value = value.trim().trim_matches(['"', '\'']);
        if kind == Kind::Host { self.add_host(value) } else { self.add(value, kind) }
    }

    fn learn(&mut self, text: &str) {
        if let Some(meta) = crate::metadata::find(text) {
            for (key, kind) in PROPERTIES {
                let values = meta.get(key).map(|f| f.value.clone()).unwrap_or_default();
                values.split(',').for_each(|v| self.add_value(v, *kind));
            }
        }
        for m in MAIL.captures_iter(text) {
            let (who, at) = (&m[1], m[2].trim_matches(['.', '-']));
            let account = ACCOUNTS.contains(&who.to_lowercase().as_str()) || (who.len() == 6 && who.ends_with("adm"));
            if at.contains('.') && !account && at.parse::<Ipv4Addr>().is_err() {
                self.add(&format!("{who}@{at}"), Kind::Mail);
            }
            self.add_host(at);
        }
        for m in RUN.find_iter(text) {
            let name = m.as_str().trim_matches(['.', '-']);
            if name.contains('.') && is_domain(name) {
                self.add_host(name);
            }
        }
        for m in UNC.captures_iter(text) {
            self.add_host(&m[1]);
        }
        for m in NUMBERED.find_iter(text) {
            if stands_alone(text, &m.range()) {
                self.add(m.as_str(), Kind::Host);
            }
        }
        for m in IPV4.find_iter(text) {
            if stands_alone(text, &m.range()) && m.as_str().parse().is_ok_and(tells) {
                self.add(m.as_str(), Kind::Address);
            }
        }
        for m in COLONS.find_iter(text) {
            // A sentence can end with a dot or a colon after the address.
            let end = m.as_str().trim_end_matches('.');
            let found = [end, end.strip_suffix(':').unwrap_or(end)].into_iter().find(|a| a.parse::<Ipv6Addr>().is_ok_and(|a| !a.is_loopback() && !a.is_unspecified()));
            if let Some(address) = found.filter(|a| stands_alone(text, &(m.start()..m.start() + a.len()))) {
                self.add(address, Kind::Address);
            }
        }
    }

    /// The kind of a match, or None if it is only a part of something else.
    fn kind(&self, text: &str, r: &Range<usize>) -> Option<Kind> {
        if !stands_alone(text, r) {
            return None;
        }
        let found = text[r.clone()].to_lowercase();
        let word = || self.words.iter().any(|w| found == *w || (w.chars().count() >= INSIDE_FROM && found.contains(w.as_str())));
        self.kinds.get(&found).copied().or_else(|| word().then_some(Kind::Name))
    }

    /// The text with a stand-in for every name.
    pub fn hide(&mut self, text: &str) -> String {
        let Some(pattern) = self.pattern.take() else { return text.to_string() };
        let mut out = String::with_capacity(text.len());
        let (mut done, mut from) = (0, 0);
        while let Some(m) = pattern.find_at(text, from) {
            if let Some(kind) = self.kind(text, &m.range()) {
                out.push_str(&text[done..m.start()]);
                out.push_str(&self.stand_in(m.as_str(), kind));
                done = m.end();
                from = m.end();
            } else {
                // A shorter name can start inside this match.
                from = m.start() + text[m.start()..].chars().next().map_or(1, char::len_utf8);
            }
        }
        out.push_str(&text[done..]);
        self.pattern = Some(pattern);
        out
    }

    fn stand_in(&mut self, name: &str, kind: Kind) -> String {
        if let Some(known) = self.stand_ins.get(name) {
            return known.clone();
        }
        let next = self.next.entry(kind).or_default();
        let stand_in = loop {
            *next += 1;
            let text = format!("{}-{next}", kind.label());
            if !self.taken.contains(&text) {
                break text;
            }
        };
        self.stand_ins.insert(name.to_string(), stand_in.clone());
        stand_in
    }

    /// The text with the real names back.
    pub fn restore(&self, text: &str) -> String {
        let real: BTreeMap<&str, &str> = self.stand_ins.iter().map(|(name, s)| (s.as_str(), name.as_str())).collect();
        STAND_IN.replace_all(text, |c: &regex::Captures| real.get(&c[0]).copied().unwrap_or(&c[0]).to_string()).into_owned()
    }

    /// Different names replaced so far.
    pub fn len(&self) -> usize {
        self.stand_ins.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stand_ins.is_empty()
    }

    /// Where the stand-ins are in a text that `hide` gave.
    pub fn marks(&self, text: &str) -> Vec<Range<usize>> {
        let mine: BTreeSet<&str> = self.stand_ins.values().map(String::as_str).collect();
        STAND_IN.find_iter(text).filter(|m| mine.contains(m.as_str())).map(|m| m.range()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hides, checks the way back, and returns the hidden text.
    fn hide(text: &str, words: &str) -> String {
        let mut names = Names::new(&[text], words, &Known::default()).unwrap();
        let hidden = names.hide(text);
        assert_eq!(names.restore(&hidden), text);
        hidden
    }

    #[test]
    fn hosts_and_addresses_get_stand_ins() {
        assert_eq!(hide("ssh root@db01.acme.com from 10.1.2.3, then db01 again", ""), "ssh root@HOST-1 from ADDRESS-1, then HOST-2 again");
        assert_eq!(hide("ping fe80::1:2 and 10.1.2.3:443.", ""), "ping ADDRESS-1 and ADDRESS-2:443.");
        assert_eq!(hide("ssh prdadm@sapprd; sapprd is up", ""), "ssh prdadm@HOST-1; HOST-1 is up");
        assert_eq!(hide(r"copy \\files01\share and FILES01", ""), r"copy \\HOST-1\share and HOST-2");
    }

    #[test]
    fn metadata_names_servers_and_customers() {
        let text = "---\nCustomer: Umbrella Ltd\nServer: web1, sapbjp\n---\n\n# sapbjp down\n\nUmbrella Ltd called about web1-old and web10.\n";
        let want = "---\nCustomer: NAME-1\nServer: HOST-1, HOST-2\n---\n\n# HOST-2 down\n\nNAME-1 called about HOST-1-old and web10.\n";
        assert_eq!(hide(text, ""), want);
    }

    #[test]
    fn plain_host_names_are_found() {
        assert_eq!(hide("db01 and web-prod-03, not SM01, rhel9, sha256 or ORA-00257", ""), "HOST-1 and HOST-2, not SM01, rhel9, sha256 or ORA-00257");
        // Another note lists this server.
        let props = [("Server".to_string(), vec!["titan".to_string()]), ("Author".into(), vec!["Ana Ruiz".into()])];
        let known = Known::of(&crate::dictionary::Dictionary::build([props.as_slice()]));
        assert_eq!(Names::new(&[], "", &known).unwrap().hide("Ana Ruiz restarted titan"), "NAME-1 restarted HOST-1");
    }

    #[test]
    fn mail_addresses_hide_the_person() {
        assert_eq!(hide("Ask jane.doe@acme.com or acme.com", ""), "Ask MAIL-1 or HOST-1");
    }

    #[test]
    fn the_words_of_the_user_hide_in_longer_words() {
        assert_eq!(hide("Acme and ACME run acmeprod1 and /srv/acme_data", " acme \n\n"), "NAME-1 and NAME-2 run NAME-3 and /srv/NAME-4_data");
        // A short word only counts alone.
        assert_eq!(hide("Ion is in a region", "ion"), "NAME-1 is in a region");
        assert_eq!(hide("Café Ñu in café", "café"), "NAME-1 Ñu in NAME-2");
    }

    #[test]
    fn plain_text_stays() {
        for text in ["Edit notes.md, run.sh and a.tar.gz at 12:30:45", "mask 255.255.255.0 on 127.0.0.1 and localhost", "kernel 7.3.11-2 and std::fs", ""] {
            assert_eq!(hide(text, ""), text);
        }
    }

    #[test]
    fn stand_ins_in_the_text_are_not_used_again() {
        assert_eq!(hide("HOST-1 is a label, db1.lan a host", ""), "HOST-1 is a label, HOST-2 a host");
    }

    #[test]
    fn answers_get_the_real_names_back() {
        let mut names = Names::new(&["db01.acme.com"], "", &Known::default()).unwrap();
        assert_eq!(names.hide("db01.acme.com"), "HOST-1");
        assert_eq!(names.restore("Restart **HOST-1**, not HOST-12 or HOST-9."), "Restart **db01.acme.com**, not HOST-12 or HOST-9.");
        assert_eq!(names.marks("HOST-2 HOST-1"), vec![7..13]);
    }

    #[test]
    fn a_list_that_cant_be_read_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(load(tmp.path()).unwrap(), "");
        save(tmp.path(), "acme\n").unwrap();
        assert_eq!(load(tmp.path()).unwrap(), "acme\n");
        std::fs::write(path(tmp.path()), [0xff]).unwrap();
        assert!(load(tmp.path()).is_err());
    }
}
