/// One step of the typewriter: returns (index, text, deleting, delay in ms before the step after it).
pub fn next(texts: &[&str], idx: usize, value: &str, deleting: bool) -> (usize, String, bool) {
    let target = texts[idx];
    if deleting {
        let mut v = value.to_string();
        v.pop();
        if v.is_empty() {
            return (((idx + 1) % texts.len()), v, false);
        }
        (idx, v, true)
    } else if value == target {
        (idx, value.to_string(), true)
    } else {
        (idx, target.chars().take(value.chars().count() + 1).collect(), false)
    }
}

/// Delay (ms) before applying `next` to this state.
pub fn delay(texts: &[&str], idx: usize, value: &str, deleting: bool) -> u64 {
    if deleting {
        50
    } else if value == texts[idx] {
        1500
    } else {
        75
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_pauses_deletes_then_moves_on() {
        let t = ["ab", "c"];
        let (mut i, mut v, mut d) = (0, String::new(), false);
        let mut seen = vec![];
        for _ in 0..8 {
            (i, v, d) = next(&t, i, &v, d);
            seen.push(v.clone());
        }
        assert_eq!(seen, ["a", "ab", "ab", "a", "", "c", "c", "" ]);
        assert_eq!(delay(&t, 0, "ab", false), 1500);
        assert_eq!(delay(&t, 0, "a", true), 50);
    }
}
