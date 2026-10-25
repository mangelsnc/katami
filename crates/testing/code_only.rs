// Included with `include!` by the integration tests of more than one crate,
// which cannot share a module any other way without a workspace member.

/// The executable part of a snippet of Rust: comments — both `//` and
/// `/* */`, which may open and close mid-line — and the contents of string
/// literals removed, so a guard over it cannot be satisfied by a mention of
/// the construct it looks for inside prose or a message.
fn code_only(snippet: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = snippet.chars().collect();
    let mut i = 0;
    let mut in_string = false;
    let mut block_depth = 0usize;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if block_depth > 0 {
            match (c, next) {
                ('/', Some('*')) => {
                    block_depth += 1;
                    i += 2;
                }
                ('*', Some('/')) => {
                    block_depth -= 1;
                    i += 2;
                }
                _ => i += 1,
            }
            continue;
        }
        if in_string {
            match c {
                '\\' => i += 2,
                '"' => {
                    in_string = false;
                    out.push('"');
                    i += 1;
                }
                _ => i += 1,
            }
            continue;
        }
        match (c, next) {
            ('/', Some('/')) => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            ('/', Some('*')) => {
                block_depth = 1;
                i += 2;
            }
            ('"', _) => {
                in_string = true;
                out.push('"');
                i += 1;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}
