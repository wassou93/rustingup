#![allow(unused, clippy::needless_return)]

use std::fmt::Display;

#[derive(Debug)]
struct Person {
    name: String,
    age: usize,
}

trait Formatter {
    fn format<T: Display>(&self, value: T) -> String;
}

struct SimpleFormatter;

impl Formatter for SimpleFormatter {
    fn format<T: Display>(&self, value: T) -> String {
        return format!("Value: {}", value);
    }
}

fn apply_format<F>(formatter: F) -> impl for<'a> Fn(&'a str) -> String
where
    F: Formatter,
{
    move |s| formatter.format(s)
}

fn main() {
    let person = Person {
        name: String::from("Wassim"),
        age: 100,
    };
    println!("Person {:?}\n", person);

    let word: &str;
    let my_string: String;
    {
        my_string = String::from("Hello world!");
        word = first_word(&my_string);
    }

    println!("First word: {}", word);

    // Higher rank traits
    let formatter = SimpleFormatter;
    let format_fn = apply_format(formatter);

    let s1 = "Hello";
    let s2 = String::from("World");

    println!("{}", format_fn(s1));
    println!("{}", format_fn(&s2));
}

fn print_debug<T>(input: T)
where
    T: std::fmt::Debug,
{
    println!("{:?}", input)
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    return s;
}
