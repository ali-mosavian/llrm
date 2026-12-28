//! Reading a static library (`ar`, GNU's variant): its members.

use crate::read::Damaged;

const MAGIC: &[u8] = b"!<arch>\n";
const HEADER: usize = 60;

/// A file of a library.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Member<'a> {
    pub name: String,
    pub contents: &'a [u8],
}

/// Whether `bytes` begin as a library that [`members`] reads.
pub fn is_archive(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

/// The members of the library `bytes`, without its symbol index and its table
/// of long names. A thin library, which holds only the paths of its members,
/// is refused.
pub fn members(bytes: &[u8]) -> Result<Vec<Member<'_>>, Damaged> {
    let damaged = |at: usize| Damaged(format!("no library member at {at:#x}"));
    let mut rest = bytes.strip_prefix(MAGIC).ok_or_else(|| Damaged("not a library".to_owned()))?;
    let (mut members, mut long) = (Vec::new(), &[][..]);
    while !rest.is_empty() {
        let at = bytes.len() - rest.len();
        let (header, past) = rest.split_at_checked(HEADER).ok_or_else(|| damaged(at))?;
        let text = |field: std::ops::Range<usize>| std::str::from_utf8(&header[field]).map(str::trim_end);
        let (Ok(name), Ok(size), b"`\n") = (text(0..16), text(48..58), &header[58..]) else {
            return Err(damaged(at));
        };
        let size = size.parse().map_err(|_| damaged(at))?;
        let contents = past.get(..size).ok_or_else(|| damaged(at))?;
        match name {
            "/" | "/SYM64/" => {}
            "//" => long = contents,
            _ => {
                let name = match name.strip_prefix('/') {
                    None => name.strip_suffix('/').unwrap_or(name).to_owned(),
                    Some(place) => {
                        let place = place.parse::<usize>().ok().and_then(|place| long.get(place..));
                        let line = place.and_then(|from| from.split(|&one| one == b'\n').next());
                        let line = String::from_utf8_lossy(line.ok_or_else(|| damaged(at))?);
                        line.strip_suffix('/').unwrap_or(&line).to_owned()
                    }
                };
                members.push(Member { name, contents });
            }
        }
        // Members begin at even offsets.
        rest = past.get(size.next_multiple_of(2)..).unwrap_or_default();
    }
    Ok(members)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(
        name: &str,
        contents: &str,
    ) -> String {
        let pad = if contents.len() % 2 == 1 { "\n" } else { "" };
        format!("{name:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n{contents}{pad}", 0, 0, 0, 644, contents.len())
    }

    #[test]
    fn a_members_name_may_be_in_the_table_of_long_names() {
        let long = "a_name_past_sixteen_bytes.o/\nanother_name_past_sixteen.o/\n";
        let library = [
            "!<arch>\n".to_owned(),
            entry("/", "index"),
            entry("//", long),
            entry("short.o/", "odd"),
            entry("/29", "even"),
        ]
        .concat();
        let found = members(library.as_bytes()).expect("a library");
        let found: Vec<_> = found.iter().map(|one| (one.name.as_str(), one.contents)).collect();
        assert_eq!(found, [("short.o", &b"odd"[..]), ("another_name_past_sixteen.o", b"even")]);
        assert!(members(&library.as_bytes()[..library.len() - 1]).is_err());
        assert!(members(b"!<thin>\n").is_err());
    }
}
