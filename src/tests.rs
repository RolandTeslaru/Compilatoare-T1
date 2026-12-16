//! Cazurile grele din fișierele de test, luate pe rând.
//! Rulează cu `cargo test`.

use crate::lexer::Lexer;
use crate::token::TokenKind;

/// Analizează `src` și întoarce tokenii ca "tip valoare".
/// La o eroare adaugă numele erorii și se oprește.
fn lex(src: &str) -> Vec<String> {
    let mut lexer = Lexer::new(src.as_bytes().to_vec());
    let mut out = Vec::new();

    loop {
        let token = lexer.get_token();
        let short = match token.kind {
            TokenKind::Eof => break,
            TokenKind::Identifier => "id",
            TokenKind::Keyword => "kw",
            TokenKind::IntConst => "int",
            TokenKind::FloatConst => "float",
            TokenKind::CharConst => "char",
            TokenKind::StringConst => "str",
            TokenKind::Operator => "op",
            TokenKind::Delimiter => "delim",
            err => {
                out.push(format!("{err:?}"));
                break;
            }
        };
        out.push(format!("{short} {}", lexer.value_text(&token)));
    }

    out
}

// ---------- de bază ----------

#[test]
fn empty_file() {
    assert_eq!(lex(""), Vec::<String>::new());
    assert_eq!(lex("  \n\t "), Vec::<String>::new());
}

#[test]
fn declaration() {
    assert_eq!(lex("int a;"), ["kw int", "id a", "delim ;"]);
}

#[test]
fn keyword_needs_whole_word() {
    assert_eq!(lex("integer if_ x"), ["id integer", "id if_", "id x"]);
}

#[test]
fn same_value_same_position() {
    let mut lexer = Lexer::new(b"x y x".to_vec());
    let first = lexer.get_token();
    let second = lexer.get_token();
    let third = lexer.get_token();
    assert_eq!(first, third);
    assert_ne!(first, second);
}

// ---------- comentarii ----------

#[test]
fn comments_are_skipped() {
    assert_eq!(lex("a /* x */ b // y\n c"), ["id a", "id b", "id c"]);
}

#[test]
fn tricky_comment_ends() {
    assert_eq!(
        lex("a/**/b/***/c/* ** */d"),
        ["id a", "id b", "id c", "id d"]
    );
}

#[test]
fn space_between_slash_and_star() {
    assert_eq!(lex("a/ *b"), ["id a", "op /", "op *", "id b"]);
}

#[test]
fn line_comment_ends_at_newline() {
    assert_eq!(lex("a //* not a block\nb"), ["id a", "id b"]);
}

#[test]
fn unterminated_comment() {
    // Decizie: un `/*` neînchis e eroare, nu `/` urmat de `*`.
    assert_eq!(lex("a /* abc"), ["id a", "ErrUnterminatedComment"]);
}

// ---------- operatori (cel mai lung token) ----------

#[test]
fn plus_plus_plus_equals() {
    assert_eq!(lex("f+++=g"), ["id f", "op ++", "op +=", "id g"]);
}

#[test]
fn shift_assign() {
    assert_eq!(
        lex("a<<=b>>=c"),
        ["id a", "op <<=", "id b", "op >>=", "id c"]
    );
}

#[test]
fn star_star_equals() {
    assert_eq!(lex("x**=y"), ["id x", "op *", "op *=", "id y"]);
}

#[test]
fn logical_and_arrow() {
    assert_eq!(lex("a&&b->c"), ["id a", "op &&", "id b", "op ->", "id c"]);
}

#[test]
fn member_access() {
    assert_eq!(lex("e12.f"), ["id e12", "op .", "id f"]);
}

// ---------- numere ----------

#[test]
fn float_not_two_tokens() {
    assert_eq!(lex("1.2"), ["float 1.2"]);
}

#[test]
fn floats_with_exponent() {
    assert_eq!(
        lex("12e-3 12.3e-12 .5"),
        ["float 12e-3", "float 12.3e-12", "float .5"]
    );
}

#[test]
fn hex() {
    assert_eq!(lex("0x1a0d"), ["int 0x1a0d"]);
}

#[test]
fn back_to_last_final_state() {
    // `12e` nu e final, deci se întoarce la `12`.
    assert_eq!(lex("12et"), ["int 12", "id et"]);
    assert_eq!(lex("1ep"), ["int 1", "id ep"]);
    assert_eq!(lex("5ef"), ["int 5", "id ef"]);
}

#[test]
fn number_then_identifier() {
    assert_eq!(lex("12te25"), ["int 12", "id te25"]);
}

#[test]
fn float_chain() {
    assert_eq!(
        lex("10.5e+2e12.e5"),
        ["float 10.5e+2", "id e12", "op .", "id e5"]
    );
}

// ---------- caractere și stringuri ----------

#[test]
fn char_consts() {
    assert_eq!(
        lex(r#"'a' '\"' '\n'"#),
        [r"char 'a'", r#"char '\"'"#, r"char '\n'"]
    );
}

#[test]
fn string_with_comment_inside() {
    assert_eq!(lex(r#""a/*b""#), [r#"str "a/*b""#]);
}

#[test]
fn string_with_escaped_quote() {
    assert_eq!(lex(r#""ab\"c" x"#), [r#"str "ab\"c""#, "id x"]);
}

#[test]
fn unterminated_string() {
    assert_eq!(lex(r#"a "abc"#), ["id a", "ErrUnterminatedString"]);
}

// ---------- erori ----------

#[test]
fn invalid_char() {
    assert_eq!(lex("a @ b"), ["id a", "ErrInvalidChar"]);
}

#[test]
fn newline_in_string_is_error() {
    // Decizie: ca în C, un string nu poate trece pe linia următoare.
    assert_eq!(lex("a \"ab\ncd\""), ["id a", "ErrUnterminatedString"]);
}

#[test]
fn windows_line_endings() {
    // 3 din cele 4 fișiere de test au `\r\n`.
    assert_eq!(
        lex("int a;\r\n// x\r\nb\r\n"),
        ["kw int", "id a", "delim ;", "id b"]
    );
}

#[test]
fn preprocessor_line() {
    assert_eq!(
        lex("#include <stdio.h>"),
        [
            "op #",
            "id include",
            "op <",
            "id stdio",
            "op .",
            "id h",
            "op >"
        ]
    );
}

#[test]
fn ellipsis_and_two_dots() {
    assert_eq!(lex("... .."), ["op ...", "op .", "op ."]);
}

#[test]
fn bad_char_const() {
    assert_eq!(lex("'ab'"), ["ErrBadCharConst"]);
    assert_eq!(lex("''"), ["ErrBadCharConst"]);
}

#[test]
fn error_position_is_token_start() {
    let mut lexer = Lexer::new(b"x\n  \"abc".to_vec());
    lexer.get_token();
    let err = lexer.get_token();
    assert_eq!(err.kind, TokenKind::ErrUnterminatedString);
    assert_eq!(lexer.value_text(&err), "linia 2, coloana 3");
    assert_eq!(lexer.get_token().kind, TokenKind::Eof);
}
