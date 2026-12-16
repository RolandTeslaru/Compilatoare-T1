use std::thread::AccessError;

use crate::token::TokenKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Start,
    Whitespace,
    Ident,
    Zero,
    Decimal,
    HexPrefix, // 0x , not final, a hex  must follow
    Hex,       // 0x1a
    Fraction,  // 12. , 12.5, .6
    ExpMark,   // 12e, 1.5e
    ExpSign,   // 12e-
    ExpDigits, //12e03

    // Dots
    Dot,
    DotDot,
    Ellipsis,

    // "/" Comments
    Slash,
    LineComment,      // "// ... \n",
    BlockComment,     // "/* ...",
    BlockCommentStar, // "/* ... *"
    BlockCommentEnd,  // /*... */

    // Strings
    StringBody,   // "abc , not final, string not closed yet
    StringEscape, // "abc\ , not final, an escaped char must follow
    StringEnd,    // "abc"

    // Chars
    CharOpen,   // ' , not final
    CharEscape, // '\ , not final, an escaped char must follow
    CharBody,   // 'a , '\n , not final, a ' must follow
    CharEnd,    // 'a'

    // Delimiters and operators
    Delimiter,        // ( ) [ ] { } ; ,
    OperatorDone,     // ++ -> <= ~ , can't continue
    OperatorOrAssign, // * % ^ ! = , only = can follow
    Plus,             // + , can become ++ or +=
    Minus,            // - , can become -- -= ->
    Amp,              // & , can become && or &=
    Pipe,             // | , can become || or |=
    Less,             // < , can become <= or <<
    ShiftLeft,        // << , can become <<=
    Greater,          // > , can become >= or >>
    ShiftRight,       // >> , can become >>=
    Hash,             // # , can become ##
}

use State::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accept {
    Token(TokenKind),
    Skip
}


fn is_whitespace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r')
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}

fn is_ident_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}


// "State" transaction with character "c"
// "None" => The automaton is stuck, there is no transition


pub fn step(state: State, c: u8) -> Option<State> {
    let next = match (state, c) {
        // spații albe
        (Start | Whitespace, c) if is_whitespace(c) => Whitespace,

        // identificatori
        (Start, c) if is_ident_start(c) => Ident,
        (Ident, c) if is_ident_char(c) => Ident,

        // întregi
        (Start, b'0') => Zero,
        (Start, b'1'..=b'9') => Decimal,
        (Zero | Decimal, b'0'..=b'9') => Decimal,
        (Zero, b'x' | b'X') => HexPrefix,
        (HexPrefix | Hex, c) if c.is_ascii_hexdigit() => Hex,

        // flotanți
        (Zero | Decimal, b'.') => Fraction,
        (Dot | Fraction, b'0'..=b'9') => Fraction,
        (Zero | Decimal | Fraction, b'e' | b'E') => ExpMark,
        (ExpMark, b'+' | b'-') => ExpSign,
        (ExpMark | ExpSign | ExpDigits, b'0'..=b'9') => ExpDigits,

        // punct: `.`, `...`
        (Start, b'.') => Dot,
        (Dot, b'.') => DotDot,
        (DotDot, b'.') => Ellipsis,

        // `/`, `/=`, comentarii
        (Start, b'/') => Slash,
        (Slash, b'=') => OperatorDone,
        (Slash, b'/') => LineComment,
        (LineComment, b'\n') => return None,
        (LineComment, _) => LineComment,
        (Slash, b'*') => BlockComment,
        (BlockComment, b'*') => BlockCommentStar,
        (BlockComment, _) => BlockComment,
        (BlockCommentStar, b'*') => BlockCommentStar,
        (BlockCommentStar, b'/') => BlockCommentEnd,
        (BlockCommentStar, _) => BlockComment,

        // stringuri (un `\n` în string e eroare, ca în C)
        (Start, b'"') => StringBody,
        (StringBody, b'"') => StringEnd,
        (StringBody, b'\\') => StringEscape,
        (StringBody, b'\n') => return None,
        (StringBody, _) => StringBody,
        (StringEscape, b'\n') => return None,
        (StringEscape, _) => StringBody,

        // constante caracter: exact un caracter (sau o secvență `\x`) între `'`
        (Start, b'\'') => CharOpen,
        (CharOpen, b'\\') => CharEscape,
        (CharOpen, b'\'' | b'\n') => return None,
        (CharOpen, _) => CharBody,
        (CharEscape, b'\n') => return None,
        (CharEscape, _) => CharBody,
        (CharBody, b'\'') => CharEnd,

        // delimitatori
        (Start, b'(' | b')' | b'[' | b']' | b'{' | b'}' | b';' | b',') => Delimiter,

        // operatori
        (Start, b'~' | b'?' | b':') => OperatorDone,
        (Start, b'*' | b'%' | b'^' | b'!' | b'=') => OperatorOrAssign,
        (OperatorOrAssign, b'=') => OperatorDone,
        (Start, b'+') => Plus,
        (Plus, b'+' | b'=') => OperatorDone,
        (Start, b'-') => Minus,
        (Minus, b'-' | b'=' | b'>') => OperatorDone,
        (Start, b'&') => Amp,
        (Amp, b'&' | b'=') => OperatorDone,
        (Start, b'|') => Pipe,
        (Pipe, b'|' | b'=') => OperatorDone,
        (Start, b'<') => Less,
        (Less, b'=') => OperatorDone,
        (Less, b'<') => ShiftLeft,
        (ShiftLeft, b'=') => OperatorDone,
        (Start, b'>') => Greater,
        (Greater, b'=') => OperatorDone,
        (Greater, b'>') => ShiftRight,
        (ShiftRight, b'=') => OperatorDone,
        (Start, b'#') => Hash,
        (Hash, b'#') => OperatorDone,

        // orice altceva: blocat
        _ => return None,
    };
    Some(next)
}

pub fn accepts(state: State) -> Option<Accept> {
    let accept = match state {
        Whitespace | LineComment | BlockCommentEnd => Accept::Skip,

        Ident => Accept::Token(TokenKind::Identifier),
        Zero | Decimal | Hex => Accept::Token(TokenKind::IntConst),
        Fraction | ExpDigits => Accept::Token(TokenKind::FloatConst),
        StringEnd => Accept::Token(TokenKind::StringConst),
        CharEnd => Accept::Token(TokenKind::CharConst),
        Delimiter => Accept::Token(TokenKind::Delimiter),

        Dot | Ellipsis | Slash | OperatorDone | OperatorOrAssign | Plus | Minus | Amp | Pipe
        | Less | ShiftLeft | Greater | ShiftRight | Hash => Accept::Token(TokenKind::Operator),

        Start | HexPrefix | ExpMark | ExpSign | DotDot | BlockComment | BlockCommentStar
        | StringBody | StringEscape | CharOpen | CharEscape | CharBody => return None,
    };
    Some(accept)
}

pub fn error_kind(state: State) -> TokenKind {
    match state {
        BlockComment | BlockCommentStar => TokenKind::ErrUnterminatedComment,
        StringBody | StringEscape => TokenKind::ErrUnterminatedString,
        CharOpen | CharEscape | CharBody => TokenKind::ErrBadCharConst,
        _ => TokenKind::ErrInvalidChar
    }
}

pub fn is_inside_comment(state: State) -> bool {
    matches!(state, BlockComment | BlockCommentStar)
}