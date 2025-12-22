use std::env;
use std::fs;
use std::process;
use std::path::Path;
use wit_parser::Resolve;

/// AST node for S-expressions
#[derive(Debug, Clone, PartialEq)]
pub enum SExpr {
    /// An atom (symbol, number, string, etc.)
    Atom(String),
    /// A string literal
    String(String),
    /// A list of S-expressions (...)
    List(Vec<SExpr>),
}

/// Token types for lexer
#[derive(Debug, Clone, PartialEq)]
enum Token {
    LParen,
    RParen,
    Atom(String),
    String(String),
}

/// Lexer for S-expressions
struct Lexer {
    chars: Vec<char>,
    pos: usize,
}

impl Lexer {
    fn new(input: &str) -> Self {
        Lexer {
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.chars.get(self.pos).copied();
        self.pos += 1;
        ch
    }

    fn skip_whitespace_and_comments(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.advance();
            } else if ch == ';' {
                // Check for ;; comment
                if self.chars.get(self.pos + 1) == Some(&';') {
                    // Skip until end of line
                    while let Some(c) = self.advance() {
                        if c == '\n' {
                            break;
                        }
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }

    fn read_string(&mut self) -> Result<String, String> {
        let mut result = String::new();
        self.advance(); // consume opening quote

        while let Some(ch) = self.advance() {
            match ch {
                '"' => return Ok(result),
                '\\' => {
                    // Handle escape sequences
                    match self.advance() {
                        Some('n') => result.push('\n'),
                        Some('t') => result.push('\t'),
                        Some('r') => result.push('\r'),
                        Some('\\') => result.push('\\'),
                        Some('"') => result.push('"'),
                        Some(c) => {
                            result.push('\\');
                            result.push(c);
                        }
                        None => return Err("Unexpected end of input in string escape".to_string()),
                    }
                }
                _ => result.push(ch),
            }
        }
        Err("Unterminated string literal".to_string())
    }

    fn read_atom(&mut self) -> String {
        let mut result = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() || ch == '(' || ch == ')' || ch == '"' {
                break;
            }
            // Check for comment start
            if ch == ';' && self.chars.get(self.pos + 1) == Some(&';') {
                break;
            }
            result.push(ch);
            self.advance();
        }
        result
    }

    fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        loop {
            self.skip_whitespace_and_comments();

            match self.peek() {
                None => break,
                Some('(') => {
                    self.advance();
                    tokens.push(Token::LParen);
                }
                Some(')') => {
                    self.advance();
                    tokens.push(Token::RParen);
                }
                Some('"') => {
                    let s = self.read_string()?;
                    tokens.push(Token::String(s));
                }
                Some(_) => {
                    let atom = self.read_atom();
                    if !atom.is_empty() {
                        tokens.push(Token::Atom(atom));
                    }
                }
            }
        }

        Ok(tokens)
    }
}

/// Parser for S-expressions
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<&Token> {
        let token = self.tokens.get(self.pos);
        self.pos += 1;
        token
    }

    fn parse_expr(&mut self) -> Result<SExpr, String> {
        match self.advance() {
            Some(Token::LParen) => {
                let mut list = Vec::new();
                loop {
                    match self.peek() {
                        Some(Token::RParen) => {
                            self.advance();
                            break;
                        }
                        None => return Err("Unexpected end of input, expected ')'".to_string()),
                        _ => {
                            list.push(self.parse_expr()?);
                        }
                    }
                }
                Ok(SExpr::List(list))
            }
            Some(Token::RParen) => Err("Unexpected ')'".to_string()),
            Some(Token::Atom(s)) => Ok(SExpr::Atom(s.clone())),
            Some(Token::String(s)) => Ok(SExpr::String(s.clone())),
            None => Err("Unexpected end of input".to_string()),
        }
    }

    fn parse_all(&mut self) -> Result<Vec<SExpr>, String> {
        let mut exprs = Vec::new();
        while self.peek().is_some() {
            exprs.push(self.parse_expr()?);
        }
        Ok(exprs)
    }
}

/// Parse source code into AST
pub fn parse(source: &str) -> Result<Vec<SExpr>, String> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(tokens);
    parser.parse_all()
}

/// Pretty print AST for debugging
fn print_ast(exprs: &[SExpr], indent: usize) {
    let prefix = "  ".repeat(indent);
    for expr in exprs {
        match expr {
            SExpr::Atom(s) => println!("{}Atom: {}", prefix, s),
            SExpr::String(s) => println!("{}String: {:?}", prefix, s),
            SExpr::List(list) => {
                println!("{}List:", prefix);
                print_ast(list, indent + 1);
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <file>", args[0]);
        process::exit(1);
    }

    let file_path = &args[1];

    // Read the source file
    let source = match fs::read_to_string(file_path) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", file_path, e);
            process::exit(1);
        }
    };

    // Parse the source code into AST
    match parse(&source) {
        Ok(ast) => {
            println!("Parsed {} top-level expression(s):\n", ast.len());
            print_ast(&ast, 0);
        }
        Err(e) => {
            eprintln!("Parse error: {}", e);
            process::exit(1);
        }
    }

    let dir_path = Path::new(file_path)
        .parent()
        .unwrap_or(Path::new("."));
    
    let mut resolve = Resolve::new();

    resolve.all_features = true;
    // ディレクトリを指定すると、その中の wit ファイルと
    // deps/ 以下の依存パッケージを自動的に走査してパースします。
    // 依存関係にあるパッケージ (deps/...) が先にロードされ、
    // その後にメインのパッケージが解決されます。
    let (_, _paths) = resolve.push_dir(dir_path.join("wit"))?;

    for (package_id, package) in resolve.packages.iter() {
        println!("Loaded package: {:?} {}", package_id, package.name);
    }
    
    Ok(())
}