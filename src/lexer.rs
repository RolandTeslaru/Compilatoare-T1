use crate::dfa::{self, Accept, State};
use crate::strings::StringTable;
use crate::token::{Token, TokenKind};

pub const KEYWORDS: &[&str] = &[
    "auto",
    "break",
    "case",
    "char",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extern",
    "float",
    "for",
    "goto",
    "if",
    "inline",
    "int",
    "long",
    "register",
    "restrict",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "struct",
    "switch",
    "typedef",
    "union",
    "unsigned",
    "void",
    "volatile",
    "while",
    "_Bool",
    "_Complex",
    "_Imaginary"
];

pub struct Lexer {
    src: Vec<u8>,
    pos: usize,
    strings: StringTable
}

impl Lexer {
    pub fn new(src: Vec<u8>) -> Lexer {
        Lexer {
            src,
            pos: 0,
            strings: StringTable::default(),
        }
    }



    pub fn get_token(&mut self) -> Token {
        loop {
            let start = self.pos;
            if start >= self.src.len() {
                return Token {
                    kind: TokenKind::Eof,
                    value: 0
                }
            }

            let mut state = State::Start;
            let mut pos = start;
            let mut last_final: Option<(Accept, usize)> = None;

            while pos <self.src.len() {
                let Some(next) = dfa::step(state, self.src[pos]) else {
                    break;
                };

                state = next;
                pos += 1;
                if let Some(accept) = dfa::accepts(state) {
                    last_final = Some((accept, pos));
                }
            }

            if dfa::is_inside_comment(state) {
                last_final = None;
            }
            let Some((accept, end)) = last_final else {
                return self.error(dfa::error_kind(state), start);
            };

            self.pos = end;

            match accept {
                Accept::Skip => continue,
                Accept::Token(kind) => return self.emit(kind, start, end),
            }
        }
    }

    fn emit(&mut self, kind: TokenKind, start: usize, end: usize) -> Token {
        let text = String::from_utf8_lossy(&self.src[start..end]);

        if kind == TokenKind::Identifier 
            && let Some(pos) = KEYWORDS.iter().position(|k| *k == text )
        {
            return Token {
                kind: TokenKind::Keyword,
                value: pos
            };
        }

        Token { 
            kind, 
            value: self.strings.intern(&text)
        }
    }

    fn error(&mut self, kind: TokenKind, pos: usize) -> Token {
        self.pos = self.src.len();
        Token {kind, value: pos}
    }


    pub fn value_text(&self, token: &Token) -> String {
        match token.kind {
            TokenKind::Keyword => KEYWORDS[token.value].to_string(),
            TokenKind::Eof => String::new(),
            kind if kind.is_error() => {
                let (line, col) = self.line_col(token.value);
                format!("linia {line}, coloana {col}")
            }
            _ => self.strings.get(token.value).to_string(),
        }
    }

    /// Linia și coloana (numărate de la 1) pentru un offset în fișier.
    pub fn line_col(&self, pos: usize) -> (usize, usize) {
        let before = &self.src[..pos.min(self.src.len())];
        let line = before.iter().filter(|&&c| c == b'\n').count() + 1;
        let line_start = before
            .iter()
            .rposition(|&c| c == b'\n')
            .map_or(0, |i| i + 1);
        (line, pos - line_start + 1)
    }
}