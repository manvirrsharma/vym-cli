pub mod controller;
pub mod service;
pub mod repository;
pub mod dto;
pub mod crud;

pub trait Maker {
    fn validate(&self) -> Result<(), String>;
    fn generate(&self) -> Result<(), String>;
    fn register(&self) -> Result<(), String>;
    fn rollback(&self) -> Result<(), String>;
}

/// Converts snake_case or lowercase strings to PascalCase
pub fn to_pascal_case(input: &str) -> String {
    let mut result = String::new();
    let mut capitalize_next = true;

    for c in input.chars() {
        if c == '_' || c == '-' || c == ' ' {
            capitalize_next = true;
        } else if capitalize_next {
            result.push(c.to_ascii_uppercase());
            capitalize_next = false;
        } else {
            result.push(c.to_ascii_lowercase());
        }
    }
    
    // Naive pluralization removal for basic cases (e.g. users -> User)
    if result.ends_with('s') && !result.ends_with("ss") {
        result.pop();
    }

    result
}

/// Converts PascalCase to camelCase
pub fn to_camel_case(input: &str) -> String {
    let pascal = to_pascal_case(input);
    if pascal.is_empty() {
        return pascal;
    }
    
    let mut chars = pascal.chars();
    match chars.next() {
        None => String::new(),
        Some(f) => f.to_lowercase().collect::<String>() + chars.as_str(),
    }
}
