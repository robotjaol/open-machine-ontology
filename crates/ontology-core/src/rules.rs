// match tag with star
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == text;
    }
    let first = parts[0];
    if !text.starts_with(first) {
        return false;
    }
    let mut position = first.len();
    let last = parts[parts.len() - 1];
    for part in &parts[1..parts.len() - 1] {
        if part.is_empty() {
            continue;
        }
        match text[position..].find(part) {
            Some(index) => position += index + part.len(),
            None => return false,
        }
    }
    text.len() - position >= last.len() && text.ends_with(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_match() {
        assert!(glob_match("Line1.Temp", "Line1.Temp"));
        assert!(!glob_match("Line1.Temp", "Line1.Temp2"));
    }

    #[test]
    fn star_in_middle() {
        assert!(glob_match("Line1.*.Temp", "Line1.Filler.Temp"));
        assert!(!glob_match("Line1.*.Temp", "Line2.Filler.Temp"));
    }

    #[test]
    fn star_at_ends() {
        assert!(glob_match("*Temp", "Filler_Temp"));
        assert!(glob_match("Filler*", "Filler_Temp"));
        assert!(glob_match("*", "anything"));
    }

    #[test]
    fn no_overlap_on_last_part() {
        assert!(!glob_match("ab*ba", "aba"));
    }
}
