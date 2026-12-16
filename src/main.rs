
mod lexer;
mod token;
mod dfa;
mod strings;

#[cfg(test)]
mod tests;

use std::io;
use std::fs;
use std::process::ExitCode;
use std::io::{BufWriter, Write};
use std::env;

use crate::lexer::Lexer;
use crate::token::{Token, TokenKind};


fn main() -> ExitCode {

    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("folosire: {} <fisier_sursa> <fisier_iesire>", args[0]);
        return ExitCode::FAILURE;
    }

    let fisier_sursa = &args[1];
    let fisier_iesire = &args[2];


    let src = match fs::read(fisier_sursa) {
        Ok(src) => src,
        Err(e) => {
            eprintln!("nu pot citi {}: {e}", args[1]);
            return ExitCode::FAILURE;
        }
    };

    let out = match fs::File::create(fisier_iesire) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("nu pot create {}: {e}", args[2]);
            return ExitCode::FAILURE;
        }
    };

    match run(src, BufWriter::new(out)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("eroare la scriere: {e}");
            ExitCode::FAILURE
        }
    }
}


fn run(src: Vec<u8>, mut out: impl Write) -> io::Result<()> {
    let mut lexer = Lexer::new(src);

    loop {
        let token = lexer.get_token();

        if token.kind == TokenKind::Eof {
            break;
        }

        if token.kind.is_error() {
            writeln!(
                out,
                "EROARE LEXICALA: {} la {}",
                token.kind.name(),
                lexer.value_text(&token)
            )?;
            break;
        }
        writeln!(
            out,
            "{:<20} - {}",
            token.kind.name(),
            lexer.value_text(&token)
        )?;
    }

    out.flush()
}