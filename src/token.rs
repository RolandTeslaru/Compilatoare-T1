
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Identifier = 0,
    Keyword = 1,
    IntConst = 2,
    FloatConst = 3,
    CharConst = 4,
    StringConst = 5,
    Operator = 6,
    Delimiter = 7,
    Eof = 8,
    ErrInvalidChar = 100, 
    ErrUnterminatedComment = 101,
    ErrUnterminatedString = 102, 
    ErrBadCharConst = 103,
}
impl TokenKind {
    pub fn name(self) -> &'static str {
        match self {
            TokenKind::Identifier => "identifier",
            TokenKind::Keyword => "keyword",
            TokenKind::IntConst => "integer constant",
            TokenKind::FloatConst => "float constant",
            TokenKind::CharConst => "char constant",
            TokenKind::StringConst => "string constant",
            TokenKind::Operator => "operator",
            TokenKind::Delimiter => "delimiter",
            TokenKind::Eof => "end of file",
            TokenKind::ErrInvalidChar => "invalid character",
            TokenKind::ErrUnterminatedComment => "unterminated comment",
            TokenKind::ErrUnterminatedString => "unterminated string",
            TokenKind::ErrBadCharConst => "bad char constant",
        }
    }
    pub fn is_error(self) -> bool {
        self as u8 >= 100
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub value: usize
}