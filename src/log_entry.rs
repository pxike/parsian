#[derive(Debug)]
pub struct LogEntry <'a> {
    pub timestamp: &'a str,
    pub status: &'a str,
    pub ip_address: &'a str,
    pub http_route: &'a str,
    pub status_code: u16,
    pub message: &'a str, // always valid
}

pub fn smart_split(line: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut in_quotes = false;
    let mut in_brackets = false;

    for (i, c) in line.char_indices() {
        match c {
            '"' => in_quotes = !in_quotes,
            '[' => in_brackets = true,
            ']' => in_brackets = false,
            ' ' if !in_quotes && !in_brackets => {
                if start != i {
                    parts.push(&line[start..i]);
                }
                start = i + 1;
            }
            _ => {}
        }
    }

    if start < line.len() {
        parts.push(&line[start..]);
    }

    parts
}


pub fn parse_file<'a>(contents: &'a str) -> Vec<LogEntry<'a>> {
    let mut entries: Vec<LogEntry> = Vec::new();

    contents
        .lines()
        .for_each(|line| {
            let tokens = smart_split(line);

            if tokens.len() >= 6 {
                let entry = LogEntry {
                    timestamp: tokens[0],
                    status: tokens[1],
                    ip_address: tokens[2],
                    http_route: tokens[3],
                    status_code: tokens[4].parse().unwrap_or(0),
                    message: tokens.get(5).copied().unwrap_or_default(), // Optional
                };
                entries.push(entry);
            }
        });
    entries
}

pub fn filter_by<'a, F>(entries: &'a [LogEntry<'a>], predicate: F) -> Vec<&'a LogEntry<'a>>
where
    F: Fn(&LogEntry) -> bool,
{
    entries.iter().filter(|e| predicate(e)).collect()
}

pub fn get_biggest_status_code_entry<'a>(entries: &'a [LogEntry<'a>]) -> Option<&'a LogEntry<'a>> {
    entries.iter().max_by_key(|e| e.status_code)
}


pub fn merge_entries<'a>(
    entries1: &[&'a LogEntry<'a>], 
    entries2: &[&'a LogEntry<'a>]
) -> Vec<&'a LogEntry<'a>> {
    entries1.iter().chain(entries2.iter()).cloned().collect()
}