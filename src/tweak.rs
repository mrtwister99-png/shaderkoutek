//! Hledání číselných konstant v GLSL kódu a jejich přepisování (režim "x =").

#[derive(Debug, Clone, PartialEq)]
pub struct Literal {
    /// bajtový rozsah v kódu (u záporných čísel včetně znaménka)
    pub start: usize,
    pub end: usize,
    /// číslo řádku od 1
    pub line: usize,
    pub value: f64,
    pub is_int: bool,
    /// "f", "u" apod.
    pub suffix: String,
    /// smí se zapsat záporná hodnota, aniž by se rozbil kód
    pub can_negate: bool,
}

/// Najde všechna desítková čísla mimo komentáře a identifikátory.
pub fn find_literals(code: &str) -> Vec<Literal> {
    let b = code.as_bytes();
    let n = b.len();
    let is_word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1;
    // poslední významné znaky před aktuální pozicí (pozice v kódu), bez mezer a komentářů
    let mut prev: Option<usize> = None;
    let mut prev2: Option<usize> = None;

    while i < n {
        let c = b[i];
        if c == b'\n' {
            line += 1;
            i += 1;
        } else if c.is_ascii_whitespace() {
            i += 1;
        } else if c == b'/' && i + 1 < n && b[i + 1] == b'/' {
            while i < n && b[i] != b'\n' {
                i += 1;
            }
        } else if c == b'/' && i + 1 < n && b[i + 1] == b'*' {
            i += 2;
            while i < n && !(b[i] == b'*' && i + 1 < n && b[i + 1] == b'/') {
                if b[i] == b'\n' {
                    line += 1;
                }
                i += 1;
            }
            i = (i + 2).min(n);
        } else if c.is_ascii_digit() || (c == b'.' && i + 1 < n && b[i + 1].is_ascii_digit()) {
            let num_start = i;
            if c == b'0' && i + 1 < n && (b[i + 1] | 32) == b'x' {
                // šestnáctkové číslo se neupravuje
                while i < n && is_word(b[i]) {
                    i += 1;
                }
            } else {
                let mut is_int = true;
                while i < n && b[i].is_ascii_digit() {
                    i += 1;
                }
                if i < n && b[i] == b'.' {
                    is_int = false;
                    i += 1;
                    while i < n && b[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                if i < n && (b[i] | 32) == b'e' {
                    let mut j = i + 1;
                    if j < n && (b[j] == b'+' || b[j] == b'-') {
                        j += 1;
                    }
                    if j < n && b[j].is_ascii_digit() {
                        is_int = false;
                        i = j;
                        while i < n && b[i].is_ascii_digit() {
                            i += 1;
                        }
                    }
                }
                let num_end = i;
                while i < n && is_word(b[i]) {
                    i += 1;
                }
                let suffix = &code[num_end..i];
                if matches!(suffix, "" | "f" | "F" | "u" | "U" | "lf" | "LF") {
                    if let Ok(mut value) = code[num_start..num_end].parse::<f64>() {
                        let mut start = num_start;
                        let unsigned = matches!(suffix, "u" | "U");
                        // rozlišení znaménka: "-1.0" (patří k číslu) vs. "a - 1.0" (odčítání)
                        let mut can_negate = !unsigned;
                        if let Some(p) = prev {
                            if b[p] == b'-' {
                                let unary = match prev2 {
                                    None => true,
                                    Some(q) => {
                                        b"(,=+*/?:{};[<>&|!".contains(&b[q]) || code[..=q].ends_with("return")
                                    }
                                };
                                if unary && p + 1 == num_start {
                                    start = p;
                                    value = -value;
                                } else {
                                    can_negate = false;
                                }
                            }
                        }
                        out.push(Literal {
                            start,
                            end: i,
                            line,
                            value,
                            is_int,
                            suffix: suffix.to_string(),
                            can_negate,
                        });
                    }
                }
            }
            prev2 = prev;
            prev = Some(i - 1);
        } else if is_word(c) {
            while i < n && is_word(b[i]) {
                i += 1;
            }
            prev2 = prev;
            prev = Some(i - 1);
        } else {
            prev2 = prev;
            prev = Some(i);
            i += 1;
        }
    }
    out
}

/// Výchozí rozsah posuvníku podle aktuální hodnoty.
pub fn default_range(lit: &Literal) -> (f64, f64) {
    let v = lit.value;
    if lit.is_int {
        if v < 0.0 {
            (v * 2.0, 0.0)
        } else {
            (0.0, (v * 2.0).max(10.0))
        }
    } else if v < 0.0 {
        (v * 2.0, -v * 2.0)
    } else if v == 0.0 {
        (if lit.can_negate { -1.0 } else { 0.0 }, 1.0)
    } else {
        (0.0, v * 2.0)
    }
}

/// Zapíše hodnotu jako GLSL číslo (float vždy s tečkou).
pub fn format_value(value: f64, lit: &Literal, range: (f64, f64)) -> String {
    let value = if lit.can_negate { value } else { value.max(0.0) };
    if lit.is_int {
        return format!("{}{}", value.round() as i64, lit.suffix);
    }
    // přesnost podle šířky rozsahu (cca 1/1000)
    let step = ((range.1 - range.0).abs() / 1000.0).max(1e-9);
    let decimals = (-step.log10()).ceil().clamp(1.0, 8.0) as usize;
    let mut s = format!("{value:.decimals$}");
    while s.ends_with('0') && !s.ends_with(".0") {
        s.pop();
    }
    if s == "-0.0" {
        s = "0.0".into();
    }
    format!("{s}{}", lit.suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(code: &str) -> Vec<&str> {
        find_literals(code).iter().map(|l| &code[l.start..l.end]).collect()
    }

    #[test]
    fn skips_comments_identifiers_and_swizzles() {
        let code = "// 5.0 comment\n/* 7 */ vec3 hash22 = iChannel0.xyz; x1 = v.x * .5 + 2. + 1e-3;";
        assert_eq!(texts(code), vec![".5", "2.", "1e-3"]);
    }

    #[test]
    fn unary_minus_belongs_to_number_binary_does_not() {
        let code = "float a = -0.5; b = a - 0.3; c = vec2(-1.0, x*-2.0); return -4.0;";
        assert_eq!(texts(code), vec!["-0.5", "0.3", "-1.0", "-2.0", "-4.0"]);
        let l = find_literals(code);
        assert!(l[0].can_negate);
        assert!(!l[1].can_negate); // jinak by vzniklo "a - -0.3" / "--"
    }

    #[test]
    fn ints_suffixes_hex_and_lines() {
        let code = "for (int i = 0; i < 5; i++)\n uint k = 3u; int h = 0xFF; float f = 1.0f;";
        let l = find_literals(code);
        assert_eq!(texts(code), vec!["0", "5", "3u", "1.0f"]);
        assert!(l[0].is_int && l[1].is_int && !l[3].is_int);
        assert_eq!((l[0].line, l[2].line), (1, 2));
    }

    #[test]
    fn formatting_keeps_float_syntax() {
        let l = &find_literals("x = 2.0;")[0];
        assert_eq!(format_value(3.0, l, (0.0, 4.0)), "3.0");
        assert_eq!(format_value(1.2345, l, (0.0, 4.0)), "1.234");
        let small = &find_literals("x = 0.004;")[0];
        assert_eq!(format_value(0.0061, small, default_range(small)), "0.0061");
        let sub = &find_literals("a - 0.3")[0];
        assert_eq!(format_value(-1.0, sub, (0.0, 0.6)), "0.0");
    }
}
