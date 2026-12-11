use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock; // Add this import

#[derive(Debug, Deserialize, Serialize, JsonSchema, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RustTopic {
    Ownership,
    Borrowing,
    Lifetimes,
    Traits,
    Concurrency,
    Async,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema, Clone)]
pub struct RustLesson {
    pub topic: RustTopic,
    pub difficulty: String,
    pub summary: String,
    pub key_concepts: Vec<String>,
    pub practice_problem: String,
}

// Change 'const' to 'static' and wrap in LazyLock
pub static CURRICULUM: LazyLock<Vec<RustLesson>> = LazyLock::new(|| {
    vec![
        RustLesson {
            topic: RustTopic::Ownership,
            difficulty: "Beginner".to_string(),
            summary: "Understanding how Rust manages memory without a garbage collector.".to_string(),
            key_concepts: vec!["Move semantics".to_string(), "Copy trait".to_string(), "Scope".to_string()],
            practice_problem: "Write a function that takes a String and returns it, demonstrating a move.".to_string(),
        },
        RustLesson {
            topic: RustTopic::Borrowing,
            difficulty: "Beginner".to_string(),
            summary: "Learning about references and the rules of borrowing.".to_string(),
            key_concepts: vec!["Immutable references".to_string(), "Mutable references".to_string(), "Reference counting".to_string()],
            practice_problem: "Create a function that modifies a value via a mutable reference.".to_string(),
        },
        RustLesson {
            topic: RustTopic::Traits,
            difficulty: "Intermediate".to_string(),
            summary: "Defining shared behavior across different types.".to_string(),
            key_concepts: vec!["Trait bounds".to_string(), "Default implementations".to_string(), "Derive macro".to_string()],
            practice_problem: "Implement a 'Summary' trait for a 'Book' and 'User' struct.".to_string(),
        },
    ]
});
