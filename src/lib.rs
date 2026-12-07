#![forbid(unsafe_code)]
//! Craft structured word-processing and block-document engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum WordError {
    #[error("empty document title")]
    EmptyTitle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextRun {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordDoc {
    pub title: String,
    pub sections: Vec<Vec<TextRun>>,
}

impl WordDoc {
    pub fn new(title: impl Into<String>) -> Result<Self, WordError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(WordError::EmptyTitle);
        }
        Ok(Self {
            title,
            sections: Vec::new(),
        })
    }

    pub fn add_paragraph(&mut self, runs: Vec<TextRun>) {
        self.sections.push(runs);
    }

    pub fn word_count(&self) -> usize {
        self.sections
            .iter()
            .flat_map(|s| s.iter())
            .map(|r| r.text.split_whitespace().count())
            .sum()
    }

    pub fn to_markdown(&self) -> String {
        let mut out = format!("# {}\n\n", self.title);
        for para in &self.sections {
            for run in para {
                let formatted = if run.code {
                    format!("`{}`", run.text)
                } else if run.bold && run.italic {
                    format!("***{}***", run.text)
                } else if run.bold {
                    format!("**{}**", run.text)
                } else if run.italic {
                    format!("*{}*", run.text)
                } else {
                    run.text.clone()
                };
                out.push_str(&formatted);
            }
            out.push_str("\n\n");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_doc_markdown_and_count_aaa() {
        // Arrange
        let mut doc = WordDoc::new("Brief").unwrap();
        doc.add_paragraph(vec![
            TextRun {
                text: "Hello ".into(),
                bold: true,
                italic: false,
                code: false,
            },
            TextRun {
                text: "SigmaOS".into(),
                bold: false,
                italic: false,
                code: true,
            },
        ]);

        // Act
        let md = doc.to_markdown();
        let wc = doc.word_count();

        // Assert
        assert_eq!(wc, 2);
        assert!(md.contains("**Hello **`SigmaOS`"));
    }

    #[test]
    fn test_empty_title_rejected_aaa() {
        // Arrange & Act
        let res = WordDoc::new("");

        // Assert
        assert_eq!(res.err(), Some(WordError::EmptyTitle));
    }
}
