use std::{cell::RefCell, iter::Peekable, rc::Rc, str::Chars};

use anyhow::{Result, anyhow};

use crate::charset::{CharSet, enlatdef};

use rstrong_lib::{
    corpus_span::{CodeUnit, CorpusSpan, Extent, Location},
    lexer::{Lexeme, LexemeKind, NumericKind},
};

pub struct Lexer<'s> {
    _charset: Rc<RefCell<dyn CharSet>>,
    input: Peekable<Chars<'s>>,
    curr_code_unit: CodeUnit,
    curr_loc: Location,
    poisoned: bool,
}

impl<'s> Lexer<'s> {
    pub fn new(charset: Rc<RefCell<dyn CharSet>>, corpus: Chars<'s>, code_unit: CodeUnit) -> Self {
        let mut l = Lexer {
            poisoned: false,
            _charset: charset,
            input: "".chars().peekable(),
            curr_code_unit: 0,
            curr_loc: Default::default(),
        };
        l.input = corpus.peekable();
        l.curr_code_unit = code_unit;
        l
    }

    pub fn next_lexeme(&mut self) -> Result<Option<Lexeme>> {
        if self.poisoned {
            return Ok(None);
        }
        match self.lex() {
            Ok(Lexeme {
                content: LexemeKind::Eof,
                ..
            }) => Ok(None),
            Ok(tok) => Ok(Some(tok)),
            Err(e) => Err(e),
        }
    }

    /// Lex a natural number
    fn numeric(&mut self, has_sign: bool) -> Lexeme {
        // Since we peeked at least one numeric char, we should always
        // have a string containing at least 1 single digit, as such
        // it is safe to call unwrap() on str::parse<u32>
        let start = self.curr_loc;
        fn is_numeric_pred(c: char) -> bool {
            char::is_numeric(c)
        }
        let (mut data, mut span) = self.consume_while(is_numeric_pred);
        let mut input_copy = self.input.clone();
        let decimal_ct = if let Some(c) = input_copy.next() {
            if c == enlatdef::VALUE_PROPERTY_DELIM {
                // we have one decimal
                if let Some(c) = input_copy.next() {
                    if c != enlatdef::VALUE_PROPERTY_DELIM {
                        self.consume(); // advance past the decimal
                        // we have a single decimal, want to
                        // try and parse trailing numerics
                        let (trailing_numeric_data, trailing_span) =
                            self.consume_while(is_numeric_pred);
                        span = (start, trailing_span.1);
                        if trailing_numeric_data.is_empty() {
                            return Lexeme::new(
                                LexemeKind::Invalid("got a numeric and a single decimal, but no trailing numeric data".to_string()),
                                CorpusSpan::new(self.curr_code_unit, (start, self.curr_loc)),
                            );
                        }
                        data = format!(
                            "{}{}{}",
                            data,
                            enlatdef::VALUE_PROPERTY_DELIM,
                            trailing_numeric_data
                        );
                        1
                    } else {
                        // grabbed second char ahead, inverse checking
                        // for multiple dots (ie range or splat); we
                        // found it so therefore we only want to return
                        // the original numeric
                        0
                    }
                } else {
                    0
                }
            } else {
                0
            }
        } else {
            0
        };
        if has_sign {
            data = format!("{}{}", "-", data); // :/
            span = (
                Location {
                    abs: span.0.abs - 1,
                    line: span.0.line,
                    col: span.0.col - 1,
                },
                span.1,
            );
            if decimal_ct == 0 {
                Lexeme::new(
                    LexemeKind::NumericLiteral(data, NumericKind::SignedInt),
                    CorpusSpan::new(self.curr_code_unit, span),
                )
            } else if decimal_ct == 1 {
                Lexeme::new(
                    LexemeKind::NumericLiteral(data, NumericKind::SignedDecimal),
                    CorpusSpan::new(self.curr_code_unit, span),
                )
            } else {
                Lexeme::new(
                    LexemeKind::Invalid(data),
                    CorpusSpan::new(self.curr_code_unit, span),
                )
            }
        } else if decimal_ct == 0 {
            Lexeme::new(
                LexemeKind::NumericLiteral(data, NumericKind::UnsignedInt),
                CorpusSpan::new(self.curr_code_unit, span),
            )
        } else if decimal_ct == 1 {
            Lexeme::new(
                LexemeKind::NumericLiteral(data, NumericKind::UnsignedDecimal),
                CorpusSpan::new(self.curr_code_unit, span),
            )
        } else {
            Lexeme::new(
                LexemeKind::Invalid(data),
                CorpusSpan::new(self.curr_code_unit, span),
            )
        }
    }

    fn lex(&mut self) -> Result<Lexeme> {
        self.consume_whitespace();
        let next = match self.peek() {
            Some(ch) => ch,
            None => {
                return Ok(Lexeme {
                    content: LexemeKind::Eof,
                    span: CorpusSpan::new(self.curr_code_unit, (self.curr_loc, self.curr_loc)),
                });
            }
        };
        let charset_b = self._charset.clone();
        let charset = charset_b.borrow();
        match next {
            // if it's whitespace let's just keep it movin'
            x if x.is_whitespace() => {
                self.consume();
                self.lex()
            }
            // numerics
            x if x.is_numeric() => Ok(self.numeric(false)),
            // leading numeric sign (ie '-')
            x if charset.is_numeric_sign(x) => {
                self.consume();
                let next = match self.peek() {
                    Some(ch) => ch,
                    None => return Ok(self.eof()),
                };
                if next.is_numeric() {
                    Ok(self.numeric(true))
                } else {
                    // if we did arrow op it would go here
                    Err(anyhow!("expected numeral value to follow numeric sign"))
                }
            }
            // tags
            x if charset.is_rw_for_tagstyle_tag(&x.to_string()) => self.tag(),
            // keyword idents or a suffixed tag
            x if charset.is_valid_ident_char(x) => self.identifier_or_suffixed_tag(),
            // start of tele or enum joiner
            x if charset.is_rw_for_tagstyle_keyname(&x.to_string()) => self.tele_or_enum_joiner(),
            x if enlatdef::ALLOWED_BLOCK_DELIM_SYMBOLS.contains(&x.to_string().as_str())
                || enlatdef::ALLOWED_PAREN_DELIM_SYMBOLS.contains(&x.to_string().as_str())
                || enlatdef::ALLOWED_STRUCT_DELIM_SYMBOLS.contains(&x.to_string().as_str())
                || charset.is_data_cell_delimter(&x.to_string()) =>
            {
                self.delims()
            }
            x if enlatdef::VALUE_PROPERTY_DELIM == x => self.value_prop_delim_range_or_splat(),
            x if enlatdef::ASSIGNMENT_OP == x => {
                self.simple_token(enlatdef::ASSIGNMENT_OP, LexemeKind::AssignmentOp)
            }
            x if enlatdef::RESULT_UNWRAP_OP == x => self.result_unwrap_or_tyabs(),
            x if enlatdef::STATEMENT_DELIM == x => {
                self.simple_token(enlatdef::STATEMENT_DELIM, LexemeKind::StatementDelim)
            }
            x if enlatdef::DQ_STRING_DELIM == x => self.dq_string_content(),
            x if enlatdef::TICK_STRING_DELIM == x => self.tick_string_content(),
            x if enlatdef::CHAR_DELIM == x => self.char_content(),
            x if enlatdef::TELE_UNION_DELIM == x => {
                self.simple_token(enlatdef::TELE_UNION_DELIM, LexemeKind::TeleUnionDelim)
            }
            x if enlatdef::PULLDOWN_PREFIX == x => self.pulldown_ident(),
            ch => {
                self.poison();
                Ok(self.invalid(format!(
                    "top-level lex() unimplemented handling of character in stream: '{}'",
                    ch
                )))
            }
        }
    }

    fn char_content(&mut self) -> Result<Lexeme> {
        let start_loc = self.curr_loc;
        let opening = self.consume_or_die()?; // advance past opening delim
        if opening != enlatdef::CHAR_DELIM {
            return Err(anyhow!(
                "char_content(): expected a single quote opening delim, but was '{}'",
                opening
            ));
        }
        let char_content = self.consume_or_die()?;
        let closing = self.peek_or_die()?;
        if closing != opening {
            return Err(anyhow!(
                "char_content(): expected closing delim to match opening, but was '{}'",
                closing
            ));
        }
        self.consume();

        Ok(Lexeme {
            content: LexemeKind::CharLiteral(char_content),
            span: CorpusSpan {
                code_unit: self.curr_code_unit,
                extent: self.trimmed_tail_extent(start_loc, true),
            },
        })
    }

    fn tick_string_content(&mut self) -> Result<Lexeme> {
        let start_loc = self.curr_loc;
        let target_delim = self.peek_or_die()?;
        let mut next: char;
        let mut keep_going = true;
        self.consume(); // advance past opening delim
        let mut content = Vec::new();
        while keep_going {
            next = match self.consume() {
                Some(c) => c,
                None => return Err(anyhow!("unexpected EOF while parsing string content")),
            };
            if next == target_delim {
                // we don't care about escapes
                // avoid escapes
                keep_going = false
            } else {
                content.push(next);
            }
        }

        Ok(Lexeme {
            content: LexemeKind::StringLiteral(content.iter().collect::<String>()),
            span: CorpusSpan {
                code_unit: self.curr_code_unit,
                extent: self.trimmed_tail_extent(start_loc, true),
            },
        })
    }
    fn dq_string_content(&mut self) -> Result<Lexeme> {
        let start_loc = self.curr_loc;
        let target_delim = self.peek_or_die()?;
        let mut prev: char;
        let mut next = target_delim;
        let mut keep_going = true;
        self.consume(); // advance past opening delim
        let mut content = Vec::new();
        while keep_going {
            prev = next;
            next = match self.consume() {
                Some(c) => c,
                None => return Err(anyhow!("unexpected EOF while parsing string content")),
            };
            if next == target_delim && prev != '\\' {
                // avoid escapes
                keep_going = false
            } else {
                content.push(next);
            }
        }

        Ok(Lexeme {
            content: LexemeKind::StringLiteral(content.iter().collect::<String>()),
            span: CorpusSpan {
                code_unit: self.curr_code_unit,
                extent: self.trimmed_tail_extent(start_loc, true),
            },
        })
    }

    fn pulldown_ident(&mut self) -> Result<Lexeme> {
        let prefix = enlatdef::PULLDOWN_PREFIX;
        let prefix_label = "pulldown";
        let start = self.curr_loc;
        let charset_b = self._charset.clone();
        let charset = charset_b.borrow();
        let dsign = self.peek_or_die()?;
        if dsign != prefix {
            return Err(anyhow!(
                "expected a {} prefix but got {}",
                prefix_label,
                dsign
            ));
        }
        self.consume(); // move past the dsign
        let next = self.peek_or_die()?;
        if charset.is_valid_ident_char(next) {
            let (ident, id_extent) = self.ident_val()?;
            Ok(Lexeme {
                content: LexemeKind::IdentPulldown(ident),
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, id_extent.1),
                },
            })
        } else {
            Err(anyhow!(
                "expect ident content to come after pulldown prefix, but it was '{}'",
                next
            ))
        }
    }

    fn result_unwrap_or_tyabs(&mut self) -> Result<Lexeme> {
        let start = self.curr_loc;
        let charset_b = self._charset.clone();
        let charset = charset_b.borrow();
        let qmark = self.peek_or_die()?;
        if qmark != enlatdef::RESULT_UNWRAP_OP {
            return Err(anyhow!(
                "expected a result unwrap/tyabs question mark but got {}",
                qmark
            ));
        }
        self.consume(); // move past the qmark
        let next = self.peek_or_die()?;
        if charset.is_valid_ident_char(next) {
            let (ident, id_extent) = self.ident_val()?;
            Ok(Lexeme {
                content: LexemeKind::IdentTyAbs(ident),
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, id_extent.1),
                },
            })
        } else {
            Ok(Lexeme {
                content: LexemeKind::ResultUnwrapOp,
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, start),
                },
            })
        }
    }

    fn value_prop_delim_range_or_splat(&mut self) -> Result<Lexeme> {
        let start = self.curr_loc;
        //let charset_b = self._charset.clone();
        //let charset = charset_b.borrow();
        let next = self.peek_or_die()?;
        if enlatdef::VALUE_PROPERTY_DELIM != next {
            return Err(anyhow!(
                "expected a val.prop delimeter as next, but got '{}'",
                next
            ));
        }
        self.consume();
        if let Some(enlatdef::VALUE_PROPERTY_DELIM) = self.peek() {
            // second char of group is also a dot
            // range/spread/splat
            // .. capture end loc before advancing
            let end_loc = self.curr_loc;
            self.consume(); // advance canonical stream of chars
            Ok(Lexeme {
                content: LexemeKind::RangeSplatSpreadDelim,
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, end_loc),
                },
            })
        } else {
            Ok(Lexeme {
                content: LexemeKind::ValuePropertySeparator,
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, start),
                },
            })
        }
    }

    fn try_keyword_match(
        &mut self,
        identifier: &str,
        extent: &(Location, Location),
    ) -> Result<(bool, Lexeme)> {
        match identifier {
            id if enlatdef::KW_FN == id => Ok((
                true,
                Lexeme {
                    content: LexemeKind::Keyword(rstrong_lib::lexer::KeywordKind::Fn),
                    span: self.span_from_extent(extent),
                },
            )),
            id if enlatdef::KW_DATA == id => Ok((
                true,
                Lexeme {
                    content: LexemeKind::Keyword(rstrong_lib::lexer::KeywordKind::Data),
                    span: self.span_from_extent(extent),
                },
            )),
            id if enlatdef::KW_LET == id => Ok((
                true,
                Lexeme {
                    content: LexemeKind::Keyword(rstrong_lib::lexer::KeywordKind::Let),
                    span: self.span_from_extent(extent),
                },
            )),
            id if enlatdef::KW_LETREC == id => Ok((
                true,
                Lexeme {
                    content: LexemeKind::Keyword(rstrong_lib::lexer::KeywordKind::Letrec),
                    span: self.span_from_extent(extent),
                },
            )),
            id if enlatdef::KW_EFF == id => Ok((
                true,
                Lexeme {
                    content: LexemeKind::Keyword(rstrong_lib::lexer::KeywordKind::Eff),
                    span: self.span_from_extent(extent),
                },
            )),
            id if enlatdef::KW_EFFECT == id => Ok((
                true,
                Lexeme {
                    content: LexemeKind::Keyword(rstrong_lib::lexer::KeywordKind::Eff),
                    span: self.span_from_extent(extent),
                },
            )),
            id if enlatdef::KW_MATCH == id => Ok((
                true,
                Lexeme {
                    content: LexemeKind::Keyword(rstrong_lib::lexer::KeywordKind::Match),
                    span: self.span_from_extent(extent),
                },
            )),
            _ => Ok((
                false,
                Lexeme {
                    content: LexemeKind::Unit,
                    span: self.span_from_extent(extent),
                },
            )),
        }
    }

    fn span_from_extent(&mut self, extent: &(Location, Location)) -> CorpusSpan {
        CorpusSpan {
            code_unit: self.curr_code_unit,
            extent: *extent,
        }
    }

    fn identifier_or_suffixed_tag(&mut self) -> Result<Lexeme> {
        let charset_b = self._charset.clone();
        let charset = charset_b.borrow();
        let start_loc = self.curr_loc;
        let (identifier, ident_extent) = self.ident_val()?;
        let (is_kw, v) = self.try_keyword_match(&identifier, &ident_extent)?;
        if is_kw {
            return Ok(v);
        }
        if identifier == enlatdef::BOOLEAN_FALSE_LITERAL {
            return Ok(Lexeme {
                content: LexemeKind::BooleanLiteral(false),
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: ident_extent,
                },
            });
        } else if identifier == enlatdef::BOOLEAN_TRUE_LITERAL {
            return Ok(Lexeme {
                content: LexemeKind::BooleanLiteral(true),
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: ident_extent,
                },
            });
        }
        let possible_tag_suffix = self.peek();
        if let Some(c) = possible_tag_suffix
            && charset.is_rw_for_tagstyle_keyname(&c.to_string())
        {
            // double-peek check to make sure this isn't, like, a Enum::variant seq
            let mut input_copy = self.input.clone();
            let _ = input_copy.next(); // this would be the first colon
            if let Some(possible_2nd_tag_suffix) = input_copy.next() {
                if charset.is_rw_for_tagstyle_keyname(&possible_2nd_tag_suffix.to_string()) {
                    // ok this is an enum::var set and we should do nothing and return just the first ident
                } else if possible_2nd_tag_suffix.is_whitespace() {
                    self.consume(); // tagstyle keyname
                    // legit suffix'd/keyname tag
                    return Ok(Lexeme {
                        content: LexemeKind::IdentFieldKey(identifier),
                        span: CorpusSpan {
                            code_unit: self.curr_code_unit,
                            extent: self.trimmed_tail_extent(start_loc, true),
                        },
                    });
                } else {
                    // what da tuna
                    // possibly labeled tele?
                    return Err(anyhow!(
                        "enlatdef Lexer error: got non-whitespace char after suffix'd tag"
                    ));
                }
            }
        }
        Ok(Lexeme {
            content: LexemeKind::Ident(identifier),
            span: CorpusSpan {
                code_unit: self.curr_code_unit,
                extent: self.trimmed_tail_extent(start_loc, true),
            },
        })
    }

    fn trimmed_tail_extent(&self, start_loc: Location, captured: bool) -> Extent {
        (
            start_loc,
            Location {
                line: self.curr_loc.line,
                col: if self.curr_loc.col > 0 && captured {
                    self.curr_loc.col - 1
                } else {
                    self.curr_loc.col
                },
                abs: if self.curr_loc.abs > 0 && captured {
                    self.curr_loc.abs - 1
                } else {
                    self.curr_loc.abs
                },
            },
        )
    }

    fn tag(&mut self) -> Result<Lexeme> {
        let start_loc = self.curr_loc;
        let next = self.peek_or_die()?;
        let charset = self._charset.clone();
        if charset.borrow().is_rw_for_tagstyle_tag(&next.to_string()) {
            let _ = self.consume(); // advancing past the prefix
            let (identifier, ..) = self.ident_val()?;
            Ok(Lexeme {
                content: LexemeKind::IdentTag(identifier),
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: self.trimmed_tail_extent(start_loc, true),
                },
            })
        } else {
            Err(anyhow!(
                "expected extent to have a tag prefix, but it didn't"
            ))
        }
    }

    fn ident_val(&mut self) -> Result<(String, (Location, Location))> {
        let charset = self._charset.clone();
        Ok(self.consume_while(|f| charset.borrow().is_valid_ident_char(f)))
    }

    fn eof(&self) -> Lexeme {
        Lexeme {
            content: LexemeKind::Eof,
            span: CorpusSpan::new(self.curr_code_unit, (self.curr_loc, self.curr_loc)),
        }
    }

    fn invalid(&self, msg: String) -> Lexeme {
        Lexeme {
            content: LexemeKind::Invalid(msg),
            span: CorpusSpan::new(self.curr_code_unit, (self.curr_loc, self.curr_loc)),
        }
    }

    // set poisoned flag, stop try to lex and return None in the stream
    fn poison(&mut self) {
        self.poisoned = true;
    }

    /// Peek at the next [`char`] in the input stream
    fn peek(&mut self) -> Option<char> {
        self.input.peek().cloned()
    }

    /// like peak, but you die if there's nothing there
    fn peek_or_die(&mut self) -> Result<char> {
        match self.peek() {
            Some(ch) => Ok(ch),
            None => Err(anyhow!(
                "peek_or_die(): expected a next char in the stream, but it was empty"
            )),
        }
    }

    fn consume_or_die(&mut self) -> Result<char> {
        match self.consume() {
            Some(ch) => Ok(ch),
            None => Err(anyhow!(
                "consume_or_die(): expected a next char in the stream, but it was empty"
            )),
        }
    }

    /// Consume the next [`char`] and advance internal source position
    fn consume(&mut self) -> Option<char> {
        match self.input.next() {
            Some('\n') => {
                self.curr_loc.line += 1;
                self.curr_loc.col = 0;
                self.curr_loc.abs += 1;
                Some('\n')
            }
            Some(ch) => {
                self.curr_loc.col += 1;
                self.curr_loc.abs += 1;
                Some(ch)
            }
            None => None,
        }
    }

    /// Eat whitespace
    fn consume_whitespace(&mut self) {
        let _ = self.consume_while(char::is_whitespace);
    }

    /// Consume characters from the input stream while pred(peek()) is true,
    /// collecting the characters into a string.
    fn consume_while<F: Fn(char) -> bool>(&mut self, pred: F) -> (String, Extent) {
        let mut s = String::new();
        let start_loc = self.curr_loc;
        let mut captured = false;
        while let Some(n) = self.peek() {
            if pred(n) {
                captured = true;
                match self.consume() {
                    Some(ch) => s.push(ch),
                    None => break,
                }
            } else {
                break;
            }
        }
        // subtracing 1 from col and abs because we advanced past the last token,
        // so be sure to run it back
        (s, self.trimmed_tail_extent(start_loc, captured))
    }

    fn delims(&mut self) -> Result<Lexeme> {
        let start = self.curr_loc;
        //let charset_b = self._charset.clone();
        //let charset = charset_b.borrow();
        let matched_delim = match self.peek_or_die()? {
            enlatdef::OPEN_BLOCK_DELIM => Ok(Lexeme {
                content: LexemeKind::BlockDelimOpen,
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, start),
                },
            }),
            enlatdef::CLOSE_BLOCK_DELIM => Ok(Lexeme {
                content: LexemeKind::BlockDelimClose,
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, start),
                },
            }),
            enlatdef::OPEN_TUPLE_DELIM => {
                let mut pi = self.input.clone();
                let _ = pi.next();
                if let Some(n) = pi.peek() {
                    match n {
                        n if *n == enlatdef::CLOSE_TUPLE_DELIM => {
                            self.consume();
                            let end = self.curr_loc;
                            Ok(Lexeme {
                                content: LexemeKind::Unit,
                                span: CorpusSpan {
                                    code_unit: self.curr_code_unit,
                                    extent: (start, end),
                                },
                            })
                        }
                        _ => Ok(Lexeme {
                            content: LexemeKind::TupleDelimOpen,
                            span: CorpusSpan {
                                code_unit: self.curr_code_unit,
                                extent: (start, start),
                            },
                        }),
                    }
                } else {
                    Ok(Lexeme {
                        content: LexemeKind::TupleDelimOpen,
                        span: CorpusSpan {
                            code_unit: self.curr_code_unit,
                            extent: (start, start),
                        },
                    })
                }
            }
            enlatdef::CLOSE_TUPLE_DELIM => Ok(Lexeme {
                content: LexemeKind::TupleDelimClose,
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, start),
                },
            }),
            enlatdef::OPEN_STRUCT_DELIM => Ok(Lexeme {
                content: LexemeKind::StructDelimOpen,
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, start),
                },
            }),
            enlatdef::CLOSE_STRUCT_DELIM => Ok(Lexeme {
                content: LexemeKind::StructDelimClose,
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, start),
                },
            }),
            enlatdef::DATA_CELL_DELIM => Ok(Lexeme {
                content: LexemeKind::DataCellDelim,
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, start),
                },
            }),
            c => {
                return Err(anyhow!(
                    "expected a valid delim character for enlatdef, but got: {}",
                    c
                ));
            }
        };
        self.consume();
        matched_delim
    }

    fn tele_or_enum_joiner(&mut self) -> Result<Lexeme> {
        let start = self.curr_loc;
        let mut copied_input = self.input.clone();
        let charset_b = self._charset.clone();
        let charset = charset_b.borrow();
        let _ = copied_input.next(); // skip the : which was just matched

        match copied_input.peek() {
            Some(c) => {
                let c_str = c.to_string();
                if charset.is_rw_for_tagstyle_keyname(&c_str) {
                    // it's an enum connector
                    self.consume();
                    self.consume();
                    Ok(Lexeme {
                        content: LexemeKind::UnionVariantSeparator,
                        span: CorpusSpan {
                            code_unit: self.curr_code_unit,
                            extent: (start, self.curr_loc),
                        },
                    })
                } else if enlatdef::OPEN_STRUCT_DELIM == *c || enlatdef::OPEN_TUPLE_DELIM == *c {
                    // we have the start of a tele
                    self.consume();
                    Ok(Lexeme {
                        content: LexemeKind::TelePrefix,
                        span: CorpusSpan {
                            code_unit: self.curr_code_unit,
                            extent: (start, start),
                        },
                    })
                } else {
                    Err(anyhow!(
                        "expected either a enum-var separator or the start of tele, wasn't
                            got '{}' char at ({:?})",
                        &c_str,
                        self.curr_loc
                    ))
                }
            }
            None => Err(anyhow!(
                "expected a next character in corpus; but stream ends with tag suffix"
            )),
        }
    }

    fn simple_token(&mut self, target: char, lk: LexemeKind) -> Result<Lexeme> {
        let start = self.curr_loc;
        if self.peek() == Some(target) {
            self.consume();
            Ok(Lexeme {
                content: lk,
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, start),
                },
            })
        } else if let Some(c) = self.peek() {
            Ok(Lexeme {
                content: LexemeKind::Invalid(format!(
                    "simple_token: expected the peeked char to be a result unwrap operation, but was: {}",
                    c
                )),
                span: CorpusSpan {
                    code_unit: self.curr_code_unit,
                    extent: (start, start),
                },
            })
        } else {
            Err(anyhow!("unexpected EOF while trying to parse simple_token"))
        }
    }
}
