//! What's read out of a note's text, by 0.20.4's rules: the preview on its card, its ticks, its #tags, its words and
//! details, the photos and files it links to, and the note as plain text (Export › Plain text).
//!
//! ```
//! use notes::text::{preview, boxes, tags};
//! let t = "# Shopping\n- [ ] milk #home\n- [x] bread";
//! assert_eq!(preview(t), "Shopping · ☐ milk #home · ☑ bread");
//! assert_eq!(boxes(t), (1, 2));
//! assert_eq!(tags(t), ["home"]);
//! ```

use std::sync::OnceLock;

use regex::Regex;

use crate::names::{len16, take16, trim};

/// How much of a note is read for its card and search: all of nearly every note.
pub const SEARCH_READ: u64 = 200_000;
/// The folder next to a note holding its photos and files.
pub const ATTACHMENTS: &str = ".attachments";

/// Java's `\s` (ASCII whitespace only, as Kotlin's regexes have it).
fn java_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r')
}

fn letter_or_digit(c: char) -> bool {
    c.is_alphanumeric()
}

/// The first lines of a note without Markdown marks, for its card: up to three lines with a letter or digit in
/// them (photos and table rules left out), `[ ]` as ☐ and `[x]` as ☑, joined with " · ", at most 160 long.
pub fn preview(text: &str) -> String {
    let lines: Vec<String> = kotlin_lines(text)
        .filter(|l| {
            !l.trim_start_matches(|c: char| c.is_whitespace())
                .starts_with("![")
        })
        .map(|l| {
            trim(l)
                .trim_start_matches(['#', '-', '*', '>', ' '])
                .replace("[ ]", "☐")
                .replace("[x]", "☑")
                .replace("**", "")
                .replace("__", "")
        })
        .filter(|l| !l.is_empty() && !l.starts_with("|---") && l.chars().any(letter_or_digit))
        .take(3)
        .collect();
    take16(&lines.join(" · "), 160).to_string()
}

/// Lines as Kotlin's `lineSequence()` splits them (`\r\n`, `\n` or `\r`; a new line at the end gives an empty last
/// line).
pub fn kotlin_lines(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = Some(text);
    std::iter::from_fn(move || {
        let r = rest?;
        match r.find(['\n', '\r']) {
            Some(i) => {
                let line = r.get(..i).unwrap_or("");
                let skip = if r.get(i..).is_some_and(|t| t.starts_with("\r\n")) {
                    2
                } else {
                    1
                };
                rest = r.get(i + skip..);
                Some(line)
            }
            None => {
                rest = None;
                Some(r)
            }
        }
    })
}

/// Ticked and all checkboxes (`- [x]` and `- [ ]`, or with `*`) in a note.
pub fn boxes(text: &str) -> (usize, usize) {
    let (mut ticked, mut all) = (0, 0);
    for l in kotlin_lines(text) {
        let l = l.trim_start_matches(|c: char| c.is_whitespace());
        if l.starts_with("- [ ]") || l.starts_with("* [ ]") {
            all += 1;
        }
        let head = l.get(..5).map(str::to_lowercase).unwrap_or_default();
        if head == "- [x]" || head == "* [x]" {
            all += 1;
            ticked += 1;
        }
    }
    (ticked, all)
}

fn tag_char(c: char) -> bool {
    c.is_alphabetic() || c.is_numeric() || c == '_' || c == '-'
}

/// The #tags in a note, lower case, each once, in the order they come: `#` at the start or after a space, then 1 to
/// 40 letters, digits, `_` or `-` (so "# Title", a heading, isn't one).
pub fn tags(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let hash_at = if i == 0 && chars.first() == Some(&'#') {
            Some(0)
        } else if chars.get(i).copied().is_some_and(java_space) && chars.get(i + 1) == Some(&'#') {
            Some(i + 1)
        } else {
            None
        };
        if let Some(h) = hash_at {
            let tag: String = chars
                .iter()
                .skip(h + 1)
                .take_while(|c| tag_char(**c))
                .take(40)
                .collect();
            if !tag.is_empty() {
                let n = tag.chars().count();
                let t = tag.to_lowercase();
                if !out.contains(&t) {
                    out.push(t);
                }
                i = h + 1 + n;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Words in a note: a letter or digit, then letters, digits, apostrophes, `_` and `-`.
pub fn words(text: &str) -> usize {
    let mut n = 0;
    let mut inside = false;
    for c in text.chars() {
        if inside {
            inside = letter_or_digit(c) || matches!(c, '\'' | '’' | '_' | '-');
        } else if letter_or_digit(c) {
            inside = true;
            n += 1;
        }
    }
    n
}

/// A note's counts for Details and word count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counts {
    /// Words.
    pub words: usize,
    /// Characters (as Java counts).
    pub characters: usize,
    /// Characters, not counting spaces.
    pub no_spaces: usize,
    /// Lines (0 for an empty note; a new line at the end starts one more).
    pub lines: usize,
    /// Reading time in minutes, 200 words a minute, at least 1.
    pub minutes: usize,
    /// Ticked checkboxes.
    pub ticked: usize,
    /// All checkboxes.
    pub boxes: usize,
    /// Photos and files it links to.
    pub files: usize,
}

/// Counts a note's text.
pub fn counts(text: &str) -> Counts {
    let words = words(text);
    let (ticked, boxes) = boxes(text);
    Counts {
        words,
        characters: len16(text),
        no_spaces: text
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(char::len_utf16)
            .sum(),
        lines: if text.is_empty() {
            0
        } else {
            kotlin_lines(text).count()
        },
        minutes: std::cmp::max(1, words.div_ceil(200)),
        ticked,
        boxes,
        files: linked(text).len(),
    }
}

/// A file name in a link, percent-decoded as Java's `URLDecoder` does with `+` kept (bad escapes leave it as it is).
fn decode(name: &str) -> String {
    let b = name.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b.get(i) {
            Some(b'%') => {
                let hex = name
                    .get(i + 1..i + 3)
                    .and_then(|h| u8::from_str_radix(h, 16).ok());
                match hex {
                    Some(v) => {
                        out.push(v);
                        i += 3;
                    }
                    None => return name.to_string(),
                }
            }
            Some(c) => {
                out.push(*c);
                i += 1;
            }
            None => break,
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| name.to_string())
}

/// The photos and files a note links to (their names), in the order they're in the note, each once: a link written
/// `(.attachments/name)`, `(./.attachments/name)` or `<.attachments/name>`.
///
/// ```
/// use notes::text::linked;
/// let t = "![p](.attachments/photo-1.jpg) [📎 a b.pdf](./.attachments/a%20b.pdf) <.attachments/x.txt> (.attachments/.hid)";
/// assert_eq!(linked(t), ["photo-1.jpg", "a b.pdf", "x.txt"]);
/// ```
pub fn linked(text: &str) -> Vec<String> {
    let mark = ".attachments/";
    let mut out: Vec<String> = Vec::new();
    let mut from = 0;
    while let Some(p) = text.get(from..).and_then(|t| t.find(mark)) {
        let at = from + p;
        from = at + mark.len();
        let before = text.get(..at).unwrap_or("");
        if !(before.ends_with('(') || before.ends_with("(./") || before.ends_with('<')) {
            continue;
        }
        let name: String = text
            .get(from..)
            .unwrap_or("")
            .chars()
            .take_while(|c| !java_space(*c) && !")\"'<>/\\".contains(*c))
            .collect();
        if name.is_empty() {
            continue;
        }
        let n = decode(&name);
        if !n.is_empty() && !n.starts_with('.') && !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

fn re(cell: &'static OnceLock<Option<Regex>>, pattern: &str) -> Option<&'static Regex> {
    cell.get_or_init(|| Regex::new(pattern).ok()).as_ref()
}

macro_rules! pattern {
    ($name:ident, $p:expr) => {
        fn $name() -> Option<&'static Regex> {
            static R: OnceLock<Option<Regex>> = OnceLock::new();
            re(&R, $p)
        }
    };
}

pattern!(open_box, r"^(\s*)[-*+] \[ \] ");
pattern!(done_box, r"^(\s*)[-*+] \[[xX]\] ");
pattern!(bullet, r"^(\s*)[-*+] ");
pattern!(heading, r"^#{1,6}\s+");
pattern!(quote, r"^>\s?");
pattern!(image, r"!\[([^\]]*)]\(([^)]*)\)");
pattern!(link, r"\[([^\]]*)]\(([^)]*)\)");
pattern!(bold_stars, r"\*\*(.+?)\*\*");
pattern!(bold_lines, r"__(.+?)__");
pattern!(strike, r"~~(.+?)~~");
pattern!(code, r"`([^`]*)`");
pattern!(rule, r"^\s*(-{3,}|\*{3,}|_{3,})\s*$");
pattern!(table_rule, r"^\s*\|?\s*:?-{3,}");
pattern!(many_lines, r"\n{3,}");

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `*words*` and `_words_` without their marks: a mark not after a letter, digit or `*`, words that start and end
/// with something other than a space, and a mark not before a letter, digit or `*`.
fn unitalic(line: &str) -> String {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        let here = c.get(i).copied().unwrap_or(' ');
        let prev_ok = i == 0 || !c.get(i - 1).is_some_and(|p| word_char(*p) || *p == '*');
        let start_ok = c.get(i + 1).is_some_and(|n| !n.is_whitespace());
        if (here == '*' || here == '_') && prev_ok && start_ok {
            // the shortest stretch ending in a closing mark
            let close = (i + 2..c.len()).find(|&j| {
                matches!(c.get(j), Some('*') | Some('_'))
                    && !c.get(j - 1).is_some_and(|p| p.is_whitespace())
                    && !c.get(j + 1).is_some_and(|n| word_char(*n) || *n == '*')
            });
            if let Some(j) = close {
                out.extend(c.get(i + 1..j).unwrap_or(&[]));
                i = j + 1;
                continue;
            }
        }
        out.push(here);
        i += 1;
    }
    out
}

/// The note as plain words (Export › Plain text): no `#` or `**`, checkboxes as ☐ and ☑, bullets as •, links as
/// "words (address)" (a photo or file in the note by its name only), photos as `[name]`, dividing lines as ———,
/// table rules left out, never more than one empty line in a row.
pub fn plain(text: &str) -> String {
    let mut lines = Vec::new();
    for raw in kotlin_lines(text) {
        let mut l = raw.to_string();
        if let Some(r) = open_box() {
            l = r.replace(&l, "${1}☐ ").into_owned();
        }
        if let Some(r) = done_box() {
            l = r.replace(&l, "${1}☑ ").into_owned();
        }
        if let Some(r) = bullet() {
            l = r.replace(&l, "${1}• ").into_owned();
        }
        if let Some(r) = heading() {
            l = r.replace(&l, "").into_owned();
        }
        if let Some(r) = quote() {
            l = r.replace(&l, "").into_owned();
        }
        if let Some(r) = image() {
            l = r
                .replace_all(&l, |m: &regex::Captures<'_>| {
                    let alt = m.get(1).map(|x| x.as_str()).unwrap_or("");
                    let url = m.get(2).map(|x| x.as_str()).unwrap_or("");
                    let shown = if alt.is_empty() {
                        plenty_store::tree::name(url)
                    } else {
                        alt
                    };
                    format!("[{shown}]")
                })
                .into_owned();
        }
        if let Some(r) = link() {
            l = r
                .replace_all(&l, |m: &regex::Captures<'_>| {
                    let words = m.get(1).map(|x| x.as_str()).unwrap_or("");
                    let url = m.get(2).map(|x| x.as_str()).unwrap_or("");
                    if url.starts_with(ATTACHMENTS) {
                        words.to_string()
                    } else {
                        format!("{words} ({url})")
                    }
                })
                .into_owned();
        }
        for r in [bold_stars(), bold_lines()].into_iter().flatten() {
            l = r.replace_all(&l, "${1}").into_owned();
        }
        l = unitalic(&l);
        for r in [strike(), code()].into_iter().flatten() {
            l = r.replace_all(&l, "${1}").into_owned();
        }
        if rule().is_some_and(|r| r.is_match(&l)) {
            l = "———".into();
        } else if table_rule().is_some_and(|r| r.is_match(&l)) {
            l = String::new();
        }
        lines.push(l);
    }
    let joined = lines.join("\n");
    let tidy = match many_lines() {
        Some(r) => r.replace_all(&joined, "\n\n").into_owned(),
        None => joined,
    };
    trim(&tidy).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_as_0_20_4() {
        assert_eq!(preview(""), "");
        assert_eq!(
            preview("![photo](.attachments/p.jpg)\n## **Plan**\n| a | b |\n|---|---|\n> quoted\n- - -\nmore\nand more"),
            "Plan · | a | b | · quoted"
        );
        assert_eq!(preview("[x] done\n[X] not this"), "☑ done · [X] not this");
        assert_eq!(len16(&preview(&"word ".repeat(100))), 160);
    }

    #[test]
    fn ticks_and_tags() {
        assert_eq!(boxes("  - [X] a\n* [ ] b\n-[ ] c"), (1, 2));
        assert_eq!(tags("#a #B #a"), ["a", "b"]);
        assert!(tags("# Heading\n## Two").is_empty());
        assert_eq!(tags("x #one#two\t#Ünï_c-0"), ["one", "ünï_c-0"]);
        assert_eq!(tags(&format!("#{}", "x".repeat(45)))[0].len(), 40);
        // a hash after a letter isn't a tag
        assert!(tags("C#sharp").is_empty());
    }

    #[test]
    fn counting() {
        assert_eq!(words("It's a well-known co_op, isn’t it? 3 4"), 8);
        let c = counts("one two\n- [x] three\n");
        assert_eq!(
            (c.words, c.lines, c.ticked, c.boxes, c.minutes),
            (4, 3, 1, 1, 1)
        );
        assert_eq!(c.characters, 20);
        assert_eq!(c.no_spaces, 15);
        assert_eq!(counts("").lines, 0);
        assert_eq!(counts(&"w ".repeat(401)).minutes, 3);
        assert_eq!(
            kotlin_lines("a\r\nb\rc").collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
    }

    #[test]
    fn plain_words() {
        let t = "# Title\n- [ ] milk\n  * [x] eggs\n+ bread\n> said\n**bold** _it_ *it2* ~~gone~~ `code`\n[site](https://x.org) ![p](.attachments/p.jpg) ![](.attachments/q.png) [📎 f.pdf](.attachments/f.pdf)\n---\n| a |\n|---|\n\n\n\nend";
        assert_eq!(
            plain(t),
            "Title\n☐ milk\n  ☑ eggs\n• bread\nsaid\nbold it it2 gone code\nsite (https://x.org) [p] [q.png] 📎 f.pdf\n———\n| a |\n\n\nend"
                .replace("\n\n\nend", "\n\nend")
        );
        // underscores inside words stay
        assert_eq!(plain("snake_case_name"), "snake_case_name");
    }
}
