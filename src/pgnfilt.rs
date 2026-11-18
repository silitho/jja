//
// jja: swiss army knife for chess file formats
// src/pgnfilt.rs: Portable Game Notation header filtering
//
// Copyright (c) 2023, 2026 Ali Polatel <alip@chesswob.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Portable Game Notation header filtering.
//!
//! A filter expression selects games by their tag pairs, e.g.
//! `Date >= 2015 AND NOT EventType =~ blitz AND (Result = 1-0 OR Result = 1/2-1/2)`.
//!
//! The grammar, from the lowest to the highest precedence:
//!
//! ```text
//! filter     ::= and ( "OR" and )*
//! and        ::= unary ( "AND" unary )*
//! unary      ::= "NOT" unary | "(" filter ")" | condition
//! condition  ::= tag operator value
//! tag        ::= [A-Za-z0-9_]+
//! operator   ::= "=" | "!=" | "<" | "<=" | ">" | ">=" | "=~" | "!~"
//! value      ::= quoted | unquoted
//! ```
//!
//! - Any tag may be used. `UTCDate` is an alias of `Date`. `Player`, `Elo`, `Title` and
//!   `RatingDiff` match either side, e.g. `Elo >= 2500` is
//!   `(WhiteElo >= 2500 OR BlackElo >= 2500)`.
//! - A condition on a tag the game does not have is false, so `NOT EventType =~ blitz` is
//!   true for a game without the `EventType` tag.
//! - `=~` and `!~` match a case-insensitive regular expression.
//! - `<`, `<=`, `>` and `>=` compare integers. On `Date`, all operators compare the
//!   components of a date value, `YYYY`, `YYYY.MM` or `YYYY.MM.DD`, in order, e.g.
//!   `Date >= 2015.06`. A comparison which needs an unknown component, e.g. the month of
//!   `2015.??.??`, is false.
//! - A quoted value is enclosed in double quotes, `\"` and `\\` escape a quote and a
//!   backslash. An unquoted value extends to the next whitespace and keeps its balanced
//!   parentheses, e.g. `Event =~ (Open|Cup)`; trailing unbalanced `)` close groups.

use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    error::Error,
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use console::style;
use regex::{Regex, RegexBuilder};

use crate::tr;

/// Tags matching either side: the name of the variable and the suffix of the side tags.
const SIDE_VARIABLES: [(&str, &str); 4] = [
    ("Player", ""),
    ("Elo", "Elo"),
    ("Title", "Title"),
    ("RatingDiff", "RatingDiff"),
];

/// Returns the name under which a tag is filtered: `UTCDate` is an alias of `Date`.
pub fn tag_name(tag: &str) -> &str {
    if tag == "UTCDate" {
        "Date"
    } else {
        tag
    }
}

/// An operator comparing the value of a tag with a value.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Operator {
    /// Equal to, `=`.
    Eq,
    /// Not equal to, `!=`.
    Ne,
    /// Less than, `<`.
    Lt,
    /// Less than or equal to, `<=`.
    Le,
    /// Greater than, `>`.
    Gt,
    /// Greater than or equal to, `>=`.
    Ge,
    /// Matches a case-insensitive regular expression, `=~`.
    Re,
    /// Does not match a case-insensitive regular expression, `!~`.
    ReNeg,
}

impl FromStr for Operator {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "=" => Ok(Operator::Eq),
            "!=" => Ok(Operator::Ne),
            "<" => Ok(Operator::Lt),
            "<=" => Ok(Operator::Le),
            ">" => Ok(Operator::Gt),
            ">=" => Ok(Operator::Ge),
            "=~" => Ok(Operator::Re),
            "!~" => Ok(Operator::ReNeg),
            _ => Err(()),
        }
    }
}

impl Display for Operator {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            Operator::Eq => "=",
            Operator::Ne => "!=",
            Operator::Lt => "<",
            Operator::Le => "<=",
            Operator::Gt => ">",
            Operator::Ge => ">=",
            Operator::Re => "=~",
            Operator::ReNeg => "!~",
        })
    }
}

impl Operator {
    /// Returns true if the ordering of a tag value relative to the value satisfies the
    /// operator, always false for `=~` and `!~`.
    fn accepts(self, ordering: Ordering) -> bool {
        match self {
            Operator::Eq => ordering == Ordering::Equal,
            Operator::Ne => ordering != Ordering::Equal,
            Operator::Lt => ordering == Ordering::Less,
            Operator::Le => ordering != Ordering::Greater,
            Operator::Gt => ordering == Ordering::Greater,
            Operator::Ge => ordering != Ordering::Less,
            Operator::Re | Operator::ReNeg => false,
        }
    }
}

/// How the value of a condition is matched.
#[derive(Clone, Debug)]
enum Matcher {
    /// A regular expression, for `=~` and `!~`.
    Regex(Regex),
    /// The components of a date, for the other operators on `Date`.
    Date(Vec<u32>),
    /// The value, compared as a string by `=` and `!=`, as an integer by the others.
    Value,
}

/// A condition on a tag, e.g. `WhiteElo >= 2500`.
#[derive(Clone, Debug)]
pub struct Condition {
    tag: String,
    operator: Operator,
    value: String,
    matcher: Matcher,
}

impl PartialEq for Condition {
    fn eq(&self, other: &Self) -> bool {
        // The matcher is derived from the other fields.
        self.tag == other.tag && self.operator == other.operator && self.value == other.value
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{} {} {:?}", self.tag, self.operator, self.value)
    }
}

impl Condition {
    fn new(tag: &str, operator: Operator, value: &str) -> Result<Self, FilterExpressionParseError> {
        let tag = tag_name(tag).to_string();
        let matcher = match operator {
            Operator::Re | Operator::ReNeg => Matcher::Regex(
                RegexBuilder::new(value)
                    .case_insensitive(true)
                    .build()
                    .map_err(|err| {
                        FilterExpressionParseError::InvalidRegex(value.to_string(), err.to_string())
                    })?,
            ),
            _ if tag == "Date" => parse_date(value).map_or(Matcher::Value, Matcher::Date),
            _ => Matcher::Value,
        };
        Ok(Self {
            tag,
            operator,
            value: value.to_string(),
            matcher,
        })
    }

    /// Returns true if the value of the tag, `None` if the game does not have the tag,
    /// satisfies the condition.
    fn matches(&self, tag_value: Option<&str>) -> bool {
        let Some(tag_value) = tag_value else {
            return false;
        };
        match &self.matcher {
            Matcher::Regex(regex) => regex.is_match(tag_value) == (self.operator == Operator::Re),
            Matcher::Date(date) => compare_date(tag_value, date)
                .is_some_and(|ordering| self.operator.accepts(ordering)),
            Matcher::Value => match self.operator {
                Operator::Eq => tag_value == self.value,
                Operator::Ne => tag_value != self.value,
                operator => match (tag_value.parse::<i32>(), self.value.parse::<i32>()) {
                    (Ok(tag_value), Ok(value)) => operator.accepts(tag_value.cmp(&value)),
                    _ => false,
                },
            },
        }
    }
}

/// Parses a component of a date, `None` if it is unknown, e.g. `??`.
fn date_component(component: &str) -> Option<u32> {
    if component.is_empty() || !component.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    component.parse().ok()
}

/// Parses a date value, `YYYY`, `YYYY.MM` or `YYYY.MM.DD`, into its components.
fn parse_date(value: &str) -> Option<Vec<u32>> {
    let components: Vec<&str> = value.split('.').collect();
    if components.len() > 3 {
        return None;
    }
    components.into_iter().map(date_component).collect()
}

/// Compares the components of a date tag value, e.g. `2015.??.??`, with the components of a
/// date value. Returns `None` if a component needed by the comparison is unknown.
fn compare_date(tag_value: &str, date: &[u32]) -> Option<Ordering> {
    let mut components = tag_value.split('.');
    for &value in date {
        let ordering = date_component(components.next()?)?.cmp(&value);
        if ordering != Ordering::Equal {
            return Some(ordering);
        }
    }
    Some(Ordering::Equal)
}

/// A filter expression, see the module documentation.
#[derive(Clone, Debug, PartialEq)]
pub enum Filter {
    /// A condition on a tag.
    Condition(Condition),
    /// True if the filter is false.
    Not(Box<Filter>),
    /// True if all the filters are true.
    And(Vec<Filter>),
    /// True if any of the filters is true.
    Or(Vec<Filter>),
}

impl Filter {
    /// Returns the names of the tags the filter uses, see `tag_name`.
    pub fn tags(&self) -> HashSet<String> {
        let mut tags = HashSet::new();
        self.collect_tags(&mut tags);
        tags
    }

    fn collect_tags(&self, tags: &mut HashSet<String>) {
        match self {
            Filter::Condition(condition) => {
                tags.insert(condition.tag.clone());
            }
            Filter::Not(filter) => filter.collect_tags(tags),
            Filter::And(filters) | Filter::Or(filters) => {
                for filter in filters {
                    filter.collect_tags(tags);
                }
            }
        }
    }
}

/// An error which may occur when a filter expression is parsed.
#[derive(Debug, PartialEq, Eq)]
pub enum FilterExpressionParseError {
    /// The filter expression is empty.
    EmptyExpression,
    /// A condition is expected at the end of the filter expression.
    MissingField,
    /// A tag is expected, the argument is the text found instead.
    InvalidField(String),
    /// An operator is expected after the tag.
    MissingOperator,
    /// The operator is not supported.
    InvalidOperator(String),
    /// A value is expected after the operator.
    MissingValue,
    /// A quoted value is not terminated.
    UnterminatedQuote,
    /// A parenthesis is not closed or not opened.
    UnbalancedParenthesis,
    /// The regular expression is invalid, the arguments are the value and the error.
    InvalidRegex(String, String),
    /// Unexpected text, e.g. a missing `AND` or `OR`.
    InvalidSyntax(String),
}

impl Display for FilterExpressionParseError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let message = match self {
            FilterExpressionParseError::EmptyExpression => {
                tr!("Filter expression cannot be empty")
            }
            FilterExpressionParseError::MissingField => {
                tr!("Missing condition at the end of the filter expression")
            }
            FilterExpressionParseError::InvalidField(text) => {
                tr!("Tag expected in filter expression at `{}'", text)
            }
            FilterExpressionParseError::MissingOperator => {
                tr!("Missing operator in filter expression")
            }
            FilterExpressionParseError::InvalidOperator(operator) => {
                tr!("Invalid operator in filter expression: `{}'", operator)
            }
            FilterExpressionParseError::MissingValue => tr!("Missing value in filter expression"),
            FilterExpressionParseError::UnterminatedQuote => {
                tr!("Unterminated quoted value in filter expression")
            }
            FilterExpressionParseError::UnbalancedParenthesis => {
                tr!("Unbalanced parenthesis in filter expression")
            }
            FilterExpressionParseError::InvalidRegex(value, err) => {
                tr!("Invalid regex in filter expression `{}': {}", value, err)
            }
            FilterExpressionParseError::InvalidSyntax(text) => {
                tr!("Invalid syntax in filter expression at `{}'", text)
            }
        };
        f.write_str(&message)
    }
}

impl Error for FilterExpressionParseError {}

/// Parses a filter expression, see the module documentation.
///
/// # Errors
///
/// Returns a `FilterExpressionParseError` if the filter expression is not well-formed.
pub fn parse_filter_expression(filter_expr: &str) -> Result<Filter, FilterExpressionParseError> {
    let mut parser = Parser {
        input: filter_expr,
        pos: 0,
    };
    parser.skip_whitespace();
    if parser.at_end() {
        return Err(FilterExpressionParseError::EmptyExpression);
    }
    let filter = parser.parse_or()?;
    parser.skip_whitespace();
    match parser.peek() {
        None => Ok(filter),
        Some(')') => Err(FilterExpressionParseError::UnbalancedParenthesis),
        Some(_) => Err(FilterExpressionParseError::InvalidSyntax(
            parser.rest().to_string(),
        )),
    }
}

/// A recursive descent parser of filter expressions, `pos` is the byte offset of the next
/// character of `input`.
struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl Parser<'_> {
    fn rest(&self) -> &str {
        &self.input[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn at_end(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn skip_whitespace(&mut self) {
        let rest = self.rest();
        self.pos += rest.len() - rest.trim_start().len();
    }

    /// Consumes a keyword, e.g. `AND`, if it is next and followed by whitespace, a
    /// parenthesis or the end of the input.
    fn keyword(&mut self, keyword: &str) -> bool {
        self.skip_whitespace();
        let Some(after) = self.rest().strip_prefix(keyword) else {
            return false;
        };
        if after
            .chars()
            .next()
            .is_some_and(|c| !c.is_whitespace() && c != '(' && c != ')')
        {
            return false;
        }
        self.pos += keyword.len();
        true
    }

    /// Consumes the longest prefix whose characters satisfy the predicate.
    fn take_while(&mut self, predicate: impl Fn(char) -> bool) -> &str {
        let start = self.pos;
        let len = self
            .rest()
            .find(|c: char| !predicate(c))
            .unwrap_or(self.rest().len());
        self.pos += len;
        &self.input[start..self.pos]
    }

    /// Parses `and ( "OR" and )*`.
    fn parse_or(&mut self) -> Result<Filter, FilterExpressionParseError> {
        let mut filters = vec![self.parse_and()?];
        while self.keyword("OR") {
            filters.push(self.parse_and()?);
        }
        Ok(if filters.len() == 1 {
            filters.remove(0)
        } else {
            Filter::Or(filters)
        })
    }

    /// Parses `unary ( "AND" unary )*`.
    fn parse_and(&mut self) -> Result<Filter, FilterExpressionParseError> {
        let mut filters = vec![self.parse_unary()?];
        while self.keyword("AND") {
            filters.push(self.parse_unary()?);
        }
        Ok(if filters.len() == 1 {
            filters.remove(0)
        } else {
            Filter::And(filters)
        })
    }

    /// Parses `"NOT" unary | "(" filter ")" | condition`.
    fn parse_unary(&mut self) -> Result<Filter, FilterExpressionParseError> {
        if self.keyword("NOT") {
            return Ok(Filter::Not(Box::new(self.parse_unary()?)));
        }
        self.skip_whitespace();
        if self.peek() == Some('(') {
            self.pos += 1;
            let filter = self.parse_or()?;
            self.skip_whitespace();
            if self.peek() != Some(')') {
                return Err(FilterExpressionParseError::UnbalancedParenthesis);
            }
            self.pos += 1;
            return Ok(filter);
        }
        self.parse_condition()
    }

    /// Parses `tag operator value`.
    fn parse_condition(&mut self) -> Result<Filter, FilterExpressionParseError> {
        let tag = self
            .take_while(|c| c.is_ascii_alphanumeric() || c == '_')
            .to_string();
        if tag.is_empty() {
            return Err(match self.peek() {
                None => FilterExpressionParseError::MissingField,
                Some(')') => FilterExpressionParseError::UnbalancedParenthesis,
                Some(_) => FilterExpressionParseError::InvalidField(self.rest().to_string()),
            });
        }

        self.skip_whitespace();
        let operator = self.take_while(|c| "=!<>~".contains(c)).to_string();
        if operator.is_empty() {
            return Err(FilterExpressionParseError::MissingOperator);
        }
        let operator = Operator::from_str(&operator)
            .map_err(|()| FilterExpressionParseError::InvalidOperator(operator))?;

        self.skip_whitespace();
        let value = self.parse_value()?;

        if let Some((_, suffix)) = SIDE_VARIABLES.iter().find(|(name, _)| *name == tag) {
            return Ok(Filter::Or(vec![
                Filter::Condition(Condition::new(&format!("White{suffix}"), operator, &value)?),
                Filter::Condition(Condition::new(&format!("Black{suffix}"), operator, &value)?),
            ]));
        }
        Ok(Filter::Condition(Condition::new(&tag, operator, &value)?))
    }

    /// Parses a quoted value with `\"` and `\\` escapes, or an unquoted value up to the next
    /// whitespace whose trailing unbalanced `)` are left to close groups.
    fn parse_value(&mut self) -> Result<String, FilterExpressionParseError> {
        match self.peek() {
            None => Err(FilterExpressionParseError::MissingValue),
            Some('"') => {
                self.pos += 1;
                let mut value = String::new();
                let mut chars = self.rest().char_indices();
                while let Some((index, c)) = chars.next() {
                    match c {
                        '"' => {
                            self.pos += index + 1;
                            return Ok(value);
                        }
                        '\\' => match chars.next() {
                            Some((_, c @ ('"' | '\\'))) => value.push(c),
                            Some((_, c)) => {
                                value.push('\\');
                                value.push(c);
                            }
                            None => break,
                        },
                        c => value.push(c),
                    }
                }
                Err(FilterExpressionParseError::UnterminatedQuote)
            }
            Some(_) => {
                let mut value = self.take_while(|c| !c.is_whitespace()).to_string();
                let open = value.matches('(').count();
                let mut close = value.matches(')').count();
                while close > open && value.ends_with(')') {
                    value.pop();
                    self.pos -= 1;
                    close -= 1;
                }
                if value.is_empty() {
                    return Err(FilterExpressionParseError::MissingValue);
                }
                Ok(value)
            }
        }
    }
}

/// Returns true if a game with the given tags passes the filter.
///
/// `game_tags` maps the names of the tags, see `tag_name`, to their values. It needs to contain
/// only the tags the filter uses, see `Filter::tags`. With a verbosity greater than one, the
/// result of each condition is printed to standard error.
pub fn game_passes_filter(
    filter: &Filter,
    game_tags: &HashMap<String, String>,
    verbose: u8,
) -> bool {
    match filter {
        Filter::Condition(condition) => {
            let tag_value = game_tags.get(&condition.tag).map(String::as_str);
            let result = condition.matches(tag_value);
            if verbose > 1 {
                eprintln!(
                    "{}",
                    tr!(
                        "Filter condition: {}, tag value: {}, result: {}",
                        style(condition).cyan(),
                        style(tag_value.unwrap_or("?")).green(),
                        style(result).bold()
                    )
                );
            }
            result
        }
        Filter::Not(filter) => !game_passes_filter(filter, game_tags, verbose),
        Filter::And(filters) => filters
            .iter()
            .all(|filter| game_passes_filter(filter, game_tags, verbose)),
        Filter::Or(filters) => filters
            .iter()
            .any(|filter| game_passes_filter(filter, game_tags, verbose)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(tag, value)| (tag.to_string(), value.to_string()))
            .collect()
    }

    fn passes(filter_expr: &str, game_tags: &HashMap<String, String>) -> bool {
        game_passes_filter(&parse_filter_expression(filter_expr).unwrap(), game_tags, 0)
    }

    fn condition(tag: &str, operator: Operator, value: &str) -> Filter {
        Filter::Condition(Condition::new(tag, operator, value).unwrap())
    }

    #[test]
    fn test_filter_precedence() {
        // AND binds tighter than OR, NOT tighter than AND.
        assert_eq!(
            parse_filter_expression("Event =~ World AND Result = 1-0 OR NOT ECO = C65").unwrap(),
            Filter::Or(vec![
                Filter::And(vec![
                    condition("Event", Operator::Re, "World"),
                    condition("Result", Operator::Eq, "1-0"),
                ]),
                Filter::Not(Box::new(condition("ECO", Operator::Eq, "C65"))),
            ])
        );
        let game_tags = tags(&[("Event", "Open"), ("Result", "0-1"), ("ECO", "B33")]);
        assert!(passes(
            "Event =~ World AND Result = 1-0 OR ECO = B33",
            &game_tags
        ));
        assert!(!passes(
            "Event =~ World AND (Result = 1-0 OR ECO = B33)",
            &game_tags
        ));
        assert!(!passes("NOT (Result = 0-1 OR ECO = C65)", &game_tags));
        assert!(passes("NOT NOT Result = 0-1", &game_tags));
    }

    #[test]
    fn test_filter_any_tag_and_missing_tags() {
        let classical = tags(&[("EventType", "swiss"), ("Site", "Riga LAT")]);
        let blitz = tags(&[("EventType", "swiss (blitz)")]);
        let online = tags(&[("Site", "chess.com INT")]);
        let filter_expr = "NOT EventType =~ blitz|rapid AND NOT Site =~ \\sINT$";
        assert!(passes(filter_expr, &classical));
        assert!(!passes(filter_expr, &blitz));
        assert!(!passes(filter_expr, &online));
        assert!(passes(filter_expr, &tags(&[])));
        // A condition on a missing tag is false, whatever the operator.
        for filter_expr in [
            "SetUp = 1",
            "SetUp != 1",
            "SetUp =~ .",
            "SetUp !~ .",
            "SetUp < 2",
        ] {
            assert!(!passes(filter_expr, &tags(&[])), "{filter_expr}");
        }
        assert_eq!(
            parse_filter_expression("Event =~ a AND (UTCDate >= 2015 OR Elo > 2500)")
                .unwrap()
                .tags(),
            ["Event", "Date", "WhiteElo", "BlackElo"]
                .into_iter()
                .map(String::from)
                .collect()
        );
    }

    #[test]
    fn test_filter_dates() {
        let full = tags(&[("Date", "2015.06.01")]);
        let year = tags(&[("Date", "2015.??.??")]);
        let unknown = tags(&[("Date", "????.??.??")]);
        assert!(passes("Date >= 2015", &full));
        assert!(passes("Date >= 2015", &year));
        assert!(!passes("Date >= 2015", &unknown));
        assert!(passes("Date = 2015", &full));
        assert!(passes("Date < 2016", &full));
        assert!(!passes("Date > 2015", &full));
        assert!(passes("Date >= 2015.06", &full));
        assert!(!passes("Date >= 2015.07", &full));
        assert!(passes("Date <= 2015.06.01", &full));
        assert!(!passes("Date < 2015.06.01", &full));
        // A comparison which needs an unknown component is false.
        assert!(!passes("Date >= 2015.06", &year));
        assert!(!passes("Date != 2015.06", &year));
        // UTCDate is an alias of Date, other values compare as strings.
        assert!(passes("UTCDate >= 2014.12.31", &full));
        assert!(passes("Date = 2015.??.??", &year));
        assert!(!passes("Date < 2015.??.??", &year));
    }

    #[test]
    fn test_filter_numbers_and_strings() {
        let game_tags = tags(&[("WhiteElo", "2550"), ("BlackElo", "2290"), ("Round", "3.1")]);
        assert!(passes("WhiteElo >= 2500 AND WhiteElo <= 2900", &game_tags));
        assert!(!passes("BlackElo >= 2300", &game_tags));
        assert!(passes("Elo >= 2500", &game_tags));
        assert!(!passes("Elo < 2200", &game_tags));
        assert!(passes("Round = 3.1", &game_tags));
        assert!(!passes("Round > 3", &game_tags));
        assert!(passes("WhiteElo>=2500", &game_tags));
    }

    #[test]
    fn test_filter_side_variables() {
        assert_eq!(
            parse_filter_expression("Player =~ ^M").unwrap(),
            Filter::Or(vec![
                condition("White", Operator::Re, "^M"),
                condition("Black", Operator::Re, "^M"),
            ])
        );
        for (variable, suffix) in [
            ("Elo", "Elo"),
            ("Title", "Title"),
            ("RatingDiff", "RatingDiff"),
        ] {
            assert_eq!(
                parse_filter_expression(&format!("{variable} = 1")).unwrap(),
                Filter::Or(vec![
                    condition(&format!("White{suffix}"), Operator::Eq, "1"),
                    condition(&format!("Black{suffix}"), Operator::Eq, "1"),
                ])
            );
        }
    }

    #[test]
    fn test_filter_values() {
        let game_tags = tags(&[("Event", "World Cup"), ("Annotator", "A \"B\" \\ C")]);
        assert!(passes("Event = \"World Cup\"", &game_tags));
        assert!(passes("Annotator = \"A \\\"B\\\" \\\\ C\"", &game_tags));
        assert!(passes("(Event =~ ^World)", &game_tags));
        // Unquoted values keep their balanced parentheses.
        assert_eq!(
            parse_filter_expression("(Event =~ (Cup|Open))").unwrap(),
            condition("Event", Operator::Re, "(Cup|Open)")
        );
        assert!(passes("(Event =~ (Cup|Open))", &game_tags));
        assert!(passes("Event =~ \"world cup|candidates\"", &game_tags));
        assert!(!passes("Event =~ ^Cup", &game_tags));
    }

    #[test]
    fn test_filter_errors() {
        use FilterExpressionParseError::*;
        for (filter_expr, error) in [
            ("", EmptyExpression),
            ("   ", EmptyExpression),
            ("Event =~ a AND", MissingField),
            ("Event", MissingOperator),
            ("Event ~= a", InvalidOperator("~=".to_string())),
            ("Event =", MissingValue),
            ("Event = \"a", UnterminatedQuote),
            ("(Event = a", UnbalancedParenthesis),
            ("Event = a)", UnbalancedParenthesis),
            ("()", UnbalancedParenthesis),
            ("Event = a Site = b", InvalidSyntax("Site = b".to_string())),
            ("= a", InvalidField("= a".to_string())),
        ] {
            assert_eq!(
                parse_filter_expression(filter_expr),
                Err(error),
                "{filter_expr}"
            );
        }
        assert!(matches!(
            parse_filter_expression("Event =~ ("),
            Err(InvalidRegex(..))
        ));
    }
}
