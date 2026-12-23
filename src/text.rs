//! Small text conversions that need no external tool.

/// Decodes UTF-8 (with or without BOM) and falls back to Windows-1254, the
/// usual encoding of older Turkish files.
pub fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => bytes.iter().map(|&b| cp1254(b)).collect(),
    }
}

fn cp1254(byte: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{fffd}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{fffd}',
        '\u{fffd}', '\u{fffd}', '\u{fffd}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›',
        'œ', '\u{fffd}', '\u{fffd}', 'Ÿ',
    ];
    match byte {
        0x80..=0x9f => HIGH[(byte - 0x80) as usize],
        0xd0 => 'Ğ',
        0xdd => 'İ',
        0xde => 'Ş',
        0xf0 => 'ğ',
        0xfd => 'ı',
        0xfe => 'ş',
        _ => byte as char,
    }
}

/// Picks the separator that is most common in the first line.
pub fn csv_separator(text: &str) -> char {
    let line = text.lines().next().unwrap_or("");
    [',', ';', '\t']
        .into_iter()
        .rev()
        .max_by_key(|&sep| line.matches(sep).count())
        .filter(|&sep| line.contains(sep))
        .unwrap_or(',')
}

fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut cell)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            _ => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

pub fn csv_to_markdown(text: &str) -> String {
    let rows = parse_csv(text);
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut out = String::new();
    for (i, row) in rows.iter().enumerate() {
        out.push('|');
        for col in 0..width {
            let cell = row.get(col).map(String::as_str).unwrap_or("");
            let cell = cell.replace('|', "\\|").replace('\n', "<br>");
            out.push_str(&format!(" {cell} |"));
        }
        out.push('\n');
        if i == 0 {
            out.push_str(&format!("|{}\n", " --- |".repeat(width)));
        }
    }
    out
}

/// Keeps only the spoken lines of an SRT file.
pub fn srt_to_text(srt: &str) -> String {
    let mut out = String::new();
    let mut in_cue = false;
    for line in srt.lines().map(str::trim) {
        if line.is_empty() {
            in_cue = false;
        } else if line.contains("-->") {
            in_cue = true;
        } else if in_cue {
            out.push_str(&strip_tags(line));
            out.push('\n');
        }
    }
    out
}

fn strip_tags(line: &str) -> String {
    let mut out = line.to_string();
    for tag in ["<i>", "</i>", "<b>", "</b>", "<u>", "</u>", "</font>"] {
        out = out.replace(tag, "");
    }
    while let Some(start) = out.find("<font") {
        let Some(len) = out[start..].find('>') else { break };
        out.replace_range(start..=start + len, "");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_table_respects_quotes() {
        let md = csv_to_markdown("ad,not\n\"Ali, Veli\",\"a|b\"\n");
        assert_eq!(md, "| ad | not |\n| --- | --- |\n| Ali, Veli | a\\|b |\n");
    }

    #[test]
    fn subtitle_text_keeps_numeric_dialogue() {
        let srt = "1\n00:00:01,000 --> 00:00:02,000\n<i>Kaç?</i>\n42\n\n2\n00:00:03,000 --> 00:00:04,000\nTamam\n";
        assert_eq!(srt_to_text(srt), "Kaç?\n42\nTamam\n");
    }

    #[test]
    fn separators_and_encoding() {
        assert_eq!(csv_separator("a;b;c,d"), ';');
        assert_eq!(csv_separator("a,b"), ',');
        assert_eq!(csv_separator("tek"), ',');
        assert_eq!(decode(b"\xfe\xf0\xfd"), "şğı");
        assert_eq!(decode("\u{feff}ş".as_bytes()), "ş");
    }
}
