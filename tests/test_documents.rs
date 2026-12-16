//! IP-1 to IP-6, the document obligations. A one for one
//! port of tests/test_documents.py at e031741, plus the
//! IP-14 fold set test the port owes.

use std::collections::BTreeSet;
use std::path::PathBuf;

use impatient_programming::{folded, read_document, root, splitlines, suffix_of, walk};
use unicode_normalization::UnicodeNormalization;

const PRINCIPLES: [&str; 10] = [
    "Speed is the point",
    "Local gates before CI",
    "Three reviews or it is not done",
    "Contract before code",
    "Count honestly",
    "Measure everything",
    "Verify the real thing",
    "Work survives the worker",
    "The perfection bar",
    "Agents work, the human judges",
];

const TOOLS: [&str; 10] = [
    "flighttape",
    "retroforge",
    "bluepencil",
    "unheard",
    "onrecord",
    "tetlock",
    "muda",
    "secondtake",
    "touchstone",
    "impatient-programming",
];

const FORBIDDEN: [char; 9] = [
    ':', ';', '\u{2014}', '\u{2013}', '\u{2015}', '\u{ff1a}', '\u{ff1b}', '\u{fe58}', '\u{fe54}',
];

/// One distinctive phrase per tool, taken from that tool's
/// own README, so two tools' lines cannot be swapped or
/// blurred without a test failing.
fn tool_phrase(tool: &str) -> &'static str {
    match tool {
        "flighttape" => "lands as one flight tape",
        "retroforge" => "proposal file",
        "bluepencil" => "a readable list of edits",
        "unheard" => "obedience",
        "onrecord" => "receipts",
        "tetlock" => "grades the sentence",
        "muda" => "itemized statement for one stated calendar month",
        "secondtake" => "ending in a keep, tune, or revert proposal",
        "touchstone" => "experiment registry",
        "impatient-programming" => "statement of the practice",
        _ => unreachable!("unknown tool {tool}"),
    }
}

fn readme() -> String {
    read_document("README.md")
}

fn manifesto() -> String {
    read_document("MANIFESTO.md")
}

/// The text before the first occurrence of the needle, or
/// the whole text when the needle never occurs. Python's
/// split with a count of one, taking the first part.
fn before_first<'a>(text: &'a str, needle: &str) -> &'a str {
    match text.split_once(needle) {
        Some((head, _)) => head,
        None => text,
    }
}

/// The tools section of the README: after the tools
/// heading, before the next section heading.
fn tools_section(readme: &str) -> &str {
    let after = readme
        .split_once("## The tools")
        .map(|(_, tail)| tail)
        .expect("the README carries a tools heading");
    before_first(after, "## ")
}

#[test]
fn test_the_copy_bar_holds_in_both_documents() {
    for (name, text) in [("README.md", readme()), ("MANIFESTO.md", manifesto())] {
        // Compatibility forms fold to the barred characters
        // under NFKC, so the check runs on the folded text as
        // well as the raw text.
        let folded_text = folded(&text);
        for char in FORBIDDEN {
            assert!(!text.contains(char), "{name} contains {char:?}");
            assert!(!folded_text.contains(char), "{name} folds to {char:?}");
        }
    }
}

#[test]
fn test_the_readme_tells_no_name_story() {
    // David's ruling of 2026-11-05: a README states what
    // the software is, what it does, and how it is used.
    // It never narrates a name, a namesake, or an origin,
    // and it carries no practitioner framing. IP-46.
    // The owner ruling of 2026-12-16 lifts the markers
    // that barred crediting the original method, and the
    // credit is pinned by its own test below. IP-327.
    // The markers match over the lowered text, so a
    // marker standing at a sentence head, in the capital
    // the sentence gives it, is seen too.
    let lowered = readme().to_lowercase();
    assert!(!lowered.contains("own take"));
    assert!(!lowered.contains("a note on the name"));
    assert!(!lowered.contains("practitioner"));
    assert!(!lowered.contains("the name stays"));
    assert!(!lowered.contains("not that method"));
    assert!(!lowered.contains("namesake"));
    assert!(!lowered.contains("named after"));
}

#[test]
fn test_the_readme_credits_the_original_method() {
    // The owner ruling of 2026-12-16. The lede names the
    // original author and site, and a Credits section
    // before License names the author, links the
    // original, and states its license. IP-327.
    let readme = readme();
    let lede = readme
        .lines()
        .find(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .expect("the README carries a lede");
    assert!(lede.contains("Obie Fernandez"));
    assert!(lede.contains("impatientprogramming.org"));
    let (_, after) = readme
        .split_once("## Credits")
        .expect("the README carries a credits heading");
    let credits = before_first(after, "## ");
    assert!(credits.contains("Obie Fernandez"));
    // A Markdown link with a protocol-relative address,
    // so GitHub, the Pages renderer, and the release
    // renderer all resolve it, and no colon is printed.
    assert!(credits.contains("(//www.impatientprogramming.org)"));
    assert!(credits.contains("CC BY 4.0"));
    assert!(after.contains("## License"));
}

#[test]
fn test_every_principle_is_named_in_the_readme() {
    let readme = readme();
    assert!(readme.contains("## Principles"));
    for principle in PRINCIPLES {
        let bold = format!("**{principle}.**");
        assert!(readme.contains(&bold), "{principle}");
        let bullet = splitlines(&readme)
            .into_iter()
            .find(|line| line.contains(&bold))
            .expect("a principle bullet line");
        // A name with no statement after it is not a principle.
        assert!(bullet.chars().count() > 120, "{principle}");
    }
}

#[test]
fn test_every_principle_has_a_manifesto_section() {
    let manifesto = manifesto();
    let sections: Vec<&str> = manifesto.split("\n## ").collect();
    for principle in PRINCIPLES {
        assert!(
            manifesto.contains(&format!("## {principle}")),
            "{principle}"
        );
        let body = sections
            .iter()
            .find(|part| part.starts_with(principle))
            .expect("a manifesto section");
        // A heading over a gutted paragraph is not an argument.
        assert!(body.chars().count() > 400, "{principle}");
    }
}

#[test]
fn test_the_tools_section_names_all_ten_repos() {
    let readme = readme();
    let section = tools_section(&readme);
    for tool in TOOLS {
        assert!(section.contains(&format!("**{tool}**")), "{tool}");
    }
}

/// Whitespace in the interpreter's sense: the Unicode
/// White_Space property, plus the four separator controls
/// U+001C to U+001F that CPython also counts.
fn py_is_space(char: char) -> bool {
    char.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&char)
}

/// Whitespace collapsed to single spaces, as
/// " ".join(text.split()) collapses.
fn collapsed(text: &str) -> String {
    text.split(py_is_space)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The tools section's bullets, in document order, one
/// entry per bullet the section opens. IP-27. A bullet is
/// its whole block: the opening line plus the lines
/// indented under it, and the text the checks read is
/// the block whitespace-joined, so a state frame split
/// across the block's lines, or standing on a
/// continuation line, is read whole. A line indented is
/// a line opening with a space or a tab. IP-37. Blank
/// lines inside a bullet are skipped, and the block
/// continues at the next indented line, so a frame in
/// an indented paragraph after a blank line is read
/// whole too; a blank line followed by a line that is
/// not indented ends the block.
fn tool_bullets(section: &str) -> Vec<(&str, String)> {
    let lines = splitlines(section);
    let mut bullets = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let opener = TOOLS
            .iter()
            .copied()
            .find(|tool| lines[index].starts_with(&format!("- **{tool}**")));
        let Some(tool) = opener else {
            index += 1;
            continue;
        };
        let mut block = vec![lines[index]];
        let mut next = index + 1;
        while next < lines.len() {
            if lines[next].starts_with(' ') || lines[next].starts_with('\t') {
                block.push(lines[next]);
                next += 1;
            } else if lines[next].is_empty() {
                let mut probe = next + 1;
                while probe < lines.len() && lines[probe].is_empty() {
                    probe += 1;
                }
                if probe < lines.len()
                    && (lines[probe].starts_with(' ') || lines[probe].starts_with('\t'))
                {
                    next = probe;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        bullets.push((tool, collapsed(&block.join("\n"))));
        index = next;
    }
    bullets
}

/// The text after an ordered bullet's marker
/// and its opening "**": one to nine digits, a
/// period or a closing parenthesis, one to
/// four spaces, and the bold open. The spacing
/// range is the one the markdown allows after
/// a list marker; five or more spaces would
/// open a code block instead of a bullet.
/// IP-49 widens the single space first written
/// here to that range. A line that does not
/// open that way names no bullet here.
fn ordered_bullet_rest(line: &str) -> Option<&str> {
    let digits = line
        .bytes()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if digits == 0 || digits > 9 {
        return None;
    }
    let after = &line[digits..];
    let after = after
        .strip_prefix('.')
        .or_else(|| after.strip_prefix(')'))?;
    let spaces = after.bytes().take_while(|byte| *byte == b' ').count();
    if spaces == 0 || spaces > 4 {
        return None;
    }
    after[spaces..].strip_prefix("**")
}

/// IP-32. Every bullet name the tools section
/// carries, in document order: the text between
/// a line's opening marker and its closing
/// "**", normalized by lowercasing and
/// stripping one trailing period. A line whose
/// bold never closes names the rest of the
/// line, which no pin matches. IP-38. The
/// marker is any of the three this markdown
/// can open a bullet with, dash, asterisk, or
/// plus, so an extra bullet under an asterisk
/// or a plus enters the inventory too. IP-45.
/// An ordered marker opens a bullet too, so
/// an extra bullet in that form, digits and a
/// period or a closing parenthesis, enters
/// the inventory as well. IP-49. The ordered
/// marker's spacing runs one to four spaces,
/// the range the markdown allows after a list
/// marker, so a widely spaced ordered bullet
/// enters the inventory too.
fn section_bullet_names(section: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in splitlines(section) {
        let Some(rest) = ["- **", "* **", "+ **"]
            .iter()
            .find_map(|marker| line.strip_prefix(marker))
            .or_else(|| ordered_bullet_rest(line))
        else {
            continue;
        };
        let name = match rest.split_once("**") {
            Some((name, _)) => name,
            None => rest,
        };
        let lowered = name.to_lowercase();
        let normalized = lowered.strip_suffix('.').unwrap_or(&lowered);
        names.push(normalized.to_string());
    }
    names
}

/// The state frames a bullet carries: every match of
/// the frame a state is stated in, a number word or a
/// digit run followed by "of one hundred rounds
/// closed", the match running from the number's first
/// character to the frame's end. Matches never
/// overlap; the scan resumes at a match's end.
fn state_frames(bullet: &str) -> Vec<&str> {
    const TAIL: &str = " of one hundred rounds closed";
    let bytes = bullet.as_bytes();
    let mut frames = Vec::new();
    let mut cursor = 0;
    while let Some(rel) = bullet[cursor..].find(TAIL) {
        let tail_start = cursor + rel;
        let mut start = tail_start;
        while start > 0 && bytes[start - 1].is_ascii_alphanumeric() {
            start -= 1;
        }
        if start < tail_start {
            frames.push(&bullet[start..tail_start + TAIL.len()]);
        }
        cursor = tail_start + TAIL.len();
    }
    frames
}

/// The number a state token names: a digit run reads as
/// itself, a number word over the words a count in this
/// record can be spelled with (IP-24's set).
fn state_value(token: &str) -> usize {
    if !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_digit()) {
        return token.parse().expect("a digit state token");
    }
    match token.to_lowercase().as_str() {
        "zero" => 0,
        "one" => 1,
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "five" => 5,
        "six" => 6,
        "seven" => 7,
        "eight" => 8,
        "nine" => 9,
        "ten" => 10,
        "eleven" => 11,
        "twelve" => 12,
        "thirteen" => 13,
        "fourteen" => 14,
        "fifteen" => 15,
        "sixteen" => 16,
        "seventeen" => 17,
        "eighteen" => 18,
        "nineteen" => 19,
        "twenty" => 20,
        "thirty" => 30,
        "forty" => 40,
        "fifty" => 50,
        "sixty" => 60,
        "seventy" => 70,
        "eighty" => 80,
        "ninety" => 90,
        "hundred" => 100,
        _ => panic!("no state value for {token:?}"),
    }
}

/// One tool's bullet text. The Python collects the
/// bullets in a dict, so a duplicated tool bullet is
/// judged by its last block; the lookup takes the last
/// match for the same reason. IP-30 forbids the
/// duplicate itself in this inventory, so this lookup's
/// last-wins reading now only ever sees the one bullet.
fn bullet_of<'a>(bullets: &'a [(&'a str, String)], tool: &str) -> &'a str {
    bullets
        .iter()
        .rev()
        .find(|(name, _)| *name == tool)
        .map(|(_, text)| text.as_str())
        .expect("a tool bullet")
}

#[test]
fn test_the_tools_lines_carry_each_repos_own_job() {
    let readme = readme();
    let section = tools_section(&readme);
    let bullets = tool_bullets(section);
    let named: BTreeSet<&str> = bullets.iter().map(|(tool, _)| *tool).collect();
    let all: BTreeSet<&str> = TOOLS.iter().copied().collect();
    assert_eq!(named, all);
    for tool in TOOLS {
        assert!(
            bullet_of(&bullets, tool).contains(tool_phrase(tool)),
            "{tool}"
        );
    }
    // Each state sits on its own tool's line, so two states
    // cannot be swapped without a test failing.
    assert!(bullet_of(&bullets, "flighttape").contains("Sixteen of one hundred rounds closed"));
    for tool in ["unheard", "tetlock", "secondtake"] {
        assert!(
            bullet_of(&bullets, tool).contains("Nine of one hundred rounds closed"),
            "{tool}"
        );
    }
    for tool in ["retroforge", "bluepencil", "onrecord", "muda", "touchstone"] {
        assert!(
            bullet_of(&bullets, tool).contains("Eight of one hundred rounds closed"),
            "{tool}"
        );
    }
    assert!(bullet_of(&bullets, "impatient-programming").contains("of one hundred rounds closed"));
}

/// IP-30. The tools inventory carries exactly one
/// bullet per tool. A duplicated bullet fails here,
/// whatever its lines say: the record does not carry
/// two bullets for one tool. This supersedes the
/// last-line-wins reading IP-11's dict semantics gave
/// a duplicate for this inventory.
#[test]
fn test_the_tools_inventory_carries_one_bullet_per_tool() {
    let readme = readme();
    let section = tools_section(&readme);
    let bullets = tool_bullets(section);
    assert_eq!(bullets.len(), TOOLS.len());
    for tool in TOOLS {
        assert_eq!(
            bullets.iter().filter(|(name, _)| *name == tool).count(),
            1,
            "{tool}"
        );
    }
    // IP-32. The inventory is exact: the multiset
    // of bullet names the section carries,
    // normalized, is the pinned names each once,
    // so a lookalike duplicate, a case variant,
    // or an extra bullet for an unpinned name
    // fails here even though no content pin
    // reads it.
    let mut carried = section_bullet_names(section);
    carried.sort();
    let mut pinned: Vec<String> = TOOLS.iter().map(|tool| tool.to_string()).collect();
    pinned.sort();
    assert_eq!(carried, pinned);
}

const CODE_SUFFIXES: [&str; 16] = [
    ".py", ".js", ".mjs", ".jsx", ".ts", ".tsx", ".go", ".rs", ".rb", ".sh", ".java", ".c", ".cc",
    ".cpp", ".swift", ".php",
];

const SKIPPED_PARTS: [&str; 10] = [
    ".git",
    "scripts",
    "tests",
    "src",
    "target",
    "venv",
    ".venv",
    "env",
    "node_modules",
    "__pycache__",
];

#[test]
fn test_no_product_code_lives_in_the_repo() {
    let root = root();
    let mut files = Vec::new();
    walk(&root, &mut files);
    let code: Vec<&PathBuf> = files
        .iter()
        .filter(|path| {
            if !CODE_SUFFIXES.contains(&suffix_of(path).as_str()) {
                return false;
            }
            let relative = path.strip_prefix(&root).unwrap_or(path);
            !relative
                .components()
                .any(|part| SKIPPED_PARTS.contains(&part.as_os_str().to_str().unwrap_or("")))
        })
        .collect();
    assert!(code.is_empty(), "product code in the repo: {code:?}");
}

#[test]
fn test_the_wider_portfolio_sentence_is_present() {
    assert!(readme().contains("The same method runs across the rest of the portfolio"));
}

// The states below are pins on what the sibling repos report.
// They are refreshed by hand in batched refresh rounds like
// Rounds 4 to 6, not each time a sibling closes a round, so the
// record can sit stale between refreshes; the round reviews
// check the pins against those repos. The aggregate count
// runs over the nine sibling bullets only, so this repo's
// own state never enters it and a closure here cannot trip
// the pin that watches the siblings.
#[test]
fn test_the_tool_states_are_pinned_to_the_repos_reports() {
    let readme = readme();
    let section = tools_section(&readme);
    let bullets = tool_bullets(section);
    assert!(bullet_of(&bullets, "flighttape").contains("Sixteen of one hundred rounds closed"));
    let count_state = |state: &str| -> usize {
        TOOLS
            .iter()
            .filter(|tool| **tool != "impatient-programming")
            .map(|tool| bullet_of(&bullets, tool).matches(state).count())
            .sum()
    };
    assert_eq!(count_state("Nine of one hundred rounds closed"), 3);
    assert_eq!(count_state("Eight of one hundred rounds closed"), 5);
    // IP-23. A bullet states its state exactly once: the
    // frame's matches on each sibling bullet number
    // exactly one, and that match is the pinned state, so
    // a second state sentence cannot stand beside the
    // pinned one unseen.
    let pins: [(&str, &str); 9] = [
        ("flighttape", "Sixteen of one hundred rounds closed"),
        ("retroforge", "Eight of one hundred rounds closed"),
        ("bluepencil", "Eight of one hundred rounds closed"),
        ("unheard", "Nine of one hundred rounds closed"),
        ("onrecord", "Eight of one hundred rounds closed"),
        ("tetlock", "Nine of one hundred rounds closed"),
        ("muda", "Eight of one hundred rounds closed"),
        ("secondtake", "Nine of one hundred rounds closed"),
        ("touchstone", "Eight of one hundred rounds closed"),
    ];
    for (tool, state) in pins {
        assert_eq!(state_frames(bullet_of(&bullets, tool)), [state], "{tool}");
    }
}

/// IP-29. The state watch extends to the MANIFESTO:
/// the frame matcher finds no state frame there. The
/// manifesto states no per-tool counts by design, and
/// a bare frame standing in it contradicts that design
/// whether or not it names a sibling. IP-33. The watch
/// reads the whitespace-joined text, the collapse of
/// IP-27, so a frame split across a newline is seen
/// whole.
#[test]
fn test_the_manifesto_carries_no_state_frame() {
    assert!(state_frames(&collapsed(&manifesto())).is_empty());
}

/// IP-25. The README states this repo's own state twice,
/// in the own bullet's state word and in the Programme
/// status line's digits, and the two must agree. The
/// check compares the numbers, not a literal, so it
/// holds at whatever value a closure sets in both
/// places.
#[test]
fn test_the_readmes_own_state_statements_agree() {
    let readme = readme();
    let section = tools_section(&readme);
    let bullets = tool_bullets(section);
    let own = bullet_of(&bullets, "impatient-programming");
    let frames = state_frames(own);
    assert_eq!(frames.len(), 1, "the own bullet states its state once");
    let word = frames[0].split(' ').next().expect("a state word");
    let status_tail = readme
        .split_once("Closed perfection rounds, ")
        .map(|(_, tail)| tail)
        .expect("the README carries a programme status line");
    let digits: String = status_tail
        .chars()
        .take_while(|char| char.is_ascii_digit())
        .collect();
    let status: usize = digits.parse().expect("a digit status count");
    assert_eq!(state_value(word), status);
    // IP-149. The watch extends to the contract range
    // line. The README states the contract's range, and
    // the range names the items through the latest
    // closed round's closure item under IP-69, so the
    // bound the line carries must equal the number of
    // the latest closure record in the contract. A
    // later edit could move the range line without
    // moving either statement above, and the nitpick
    // that charged this extension stands at IP-141.
    // The check compares the numbers, not a literal,
    // so it holds at whatever bound a closure sets.
    let contract = read_document("CONTRACT.md");
    let range_tail = readme
        .split_once("Contract, IP-1 to IP-")
        .map(|(_, tail)| tail)
        .expect("the README carries a contract range line");
    let range_digits: String = range_tail
        .chars()
        .take_while(|char| char.is_ascii_digit())
        .collect();
    let bound: usize = range_digits.parse().expect("a digit range bound");
    assert_eq!(bound, latest_closure_record(&contract));
}

/// The number of the latest closure record in the
/// contract: the highest record whose opening closes
/// its round. A record is one of the contract's list
/// items, opening with its number, and its text runs
/// to the next record's opening. The record's text
/// joins before its opening is read, so an opening
/// split across a wrap is seen whole. The openings
/// have taken two shapes across the rounds, one
/// naming the round as it closes and one closing on
/// the standing gate and the standing record, and
/// both stand watched here.
fn latest_closure_record(contract: &str) -> usize {
    let mut latest = 0usize;
    let mut records: Vec<(usize, String)> = Vec::new();
    let mut current: Option<(usize, String)> = None;
    for line in contract.lines() {
        let heading = line.strip_prefix("- IP-").and_then(|rest| {
            let digits: String = rest
                .chars()
                .take_while(|char| char.is_ascii_digit())
                .collect();
            if !digits.is_empty() && rest[digits.len()..].starts_with(". ") {
                digits.parse::<usize>().ok()
            } else {
                None
            }
        });
        match heading {
            Some(number) => {
                if let Some(record) = current.take() {
                    records.push(record);
                }
                current = Some((number, line.to_string()));
            }
            None => {
                if let Some((_, text)) = &mut current {
                    text.push(' ');
                    text.push_str(line);
                }
            }
        }
    }
    if let Some(record) = current.take() {
        records.push(record);
    }
    for (number, text) in records {
        let collapsed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let opening = collapsed
            .split_once(". ")
            .map(|(_, tail)| tail)
            .unwrap_or("");
        let closes = opening.starts_with("The round closes ")
            || opening
                .strip_prefix("Round ")
                .map(|rest| {
                    let digits: String = rest
                        .chars()
                        .take_while(|char| char.is_ascii_digit())
                        .collect();
                    !digits.is_empty() && rest[digits.len()..].starts_with(" closes ")
                })
                .unwrap_or(false);
        if closes && number > latest {
            latest = number;
        }
    }
    latest
}

/// IP-14. The interpreter's fold set: every codepoint whose
/// NFKC normalization holds a barred character, computed by
/// CPython 3.12 (unicodedata 15.0.0) over the whole space.
/// The crate must produce the identical set.
#[test]
fn test_the_nfkc_fold_set_matches_the_interpreter() {
    let mut found: BTreeSet<u32> = BTreeSet::new();
    for cp in 0..=0x10FFFFu32 {
        if (0xD800..=0xDFFF).contains(&cp) {
            continue;
        }
        let Some(char) = char::from_u32(cp) else {
            continue;
        };
        let folded_text: String = char.nfkc().collect();
        if FORBIDDEN.iter().any(|barred| folded_text.contains(*barred)) {
            found.insert(cp);
        }
    }
    let expected: BTreeSet<u32> = [
        0x003A, 0x003B, 0x037E, 0x2013, 0x2014, 0x2015, 0x2A74, 0xFE13, 0xFE14, 0xFE31, 0xFE32,
        0xFE54, 0xFE55, 0xFE58, 0xFF1A, 0xFF1B,
    ]
    .into_iter()
    .collect();
    assert_eq!(found, expected);
}
