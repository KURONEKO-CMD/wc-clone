pub struct Counts {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
    pub chars: usize,
}

pub fn count_text(s: &str) -> Counts {
    let lines = s.lines().count();
    let words = s.split_whitespace().count();
    let bytes = s.as_bytes().len();
    let chars = s.chars().count();

    Counts {lines, words, bytes, chars}
}