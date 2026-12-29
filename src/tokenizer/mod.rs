mod scrub;

use scrub::*;

pub struct Tokenizer {
    pub source_file: Vec<Statement>,
}

impl Tokenizer {
    pub fn from(string: String) -> Self {
        Self {
            source_file: { scrub::Scrub::from(string).scrub() },
        }
    }
}
