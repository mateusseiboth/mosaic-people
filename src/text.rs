//! Texto: comparação sem acento, letra do grupo na lista, números de
//! telefone e codificação de URL.

/// A letra base das latinas acentuadas mais comuns. `None`: fica como está.
fn fold_char(c: char) -> Option<&'static str> {
    let folded = match c {
        // Acentos combinantes (texto decomposto): somem.
        '\u{0300}'..='\u{036f}' => "",
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'ď' | 'đ' => "d",
        'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
        'ĥ' | 'ħ' => "h",
        'í' | 'ì' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => "i",
        'ĵ' => "j",
        'ķ' => "k",
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => "l",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
        'ŕ' | 'ŗ' | 'ř' => "r",
        'ś' | 'ŝ' | 'ş' | 'š' => "s",
        'ţ' | 'ť' | 'ŧ' => "t",
        'ú' | 'ù' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
        'ŵ' => "w",
        'ý' | 'ÿ' | 'ŷ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        'ß' => "ss",
        'æ' => "ae",
        'œ' => "oe",
        _ => return None,
    };
    Some(folded)
}

/// Minúsculas e sem acento ("Ágata" → "agata"), para ordenar e buscar.
pub fn normalize_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        match fold_char(c) {
            Some(folded) => out.push_str(folded),
            None => out.push(c),
        }
    }
    out
}

/// Letra do grupo na lista: "a".."z" ou "#" para o resto.
pub fn letter_of(text: &str) -> String {
    normalize_text(text.trim())
        .chars()
        .next()
        .filter(char::is_ascii_lowercase)
        .map_or_else(|| "#".to_string(), String::from)
}

/// Só os algarismos de um texto.
pub fn only_digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

fn is_dial_char(c: &char) -> bool {
    c.is_ascii_digit() || *c == '*' || *c == '#'
}

/// Número pronto para discar: "+" inicial, algarismos, "*" e "#".
pub fn dialable_number(text: &str) -> String {
    let trimmed = text.trim();
    let plus = trimmed.strip_prefix('+').map_or("", |_| "+");
    let rest: String = trimmed.chars().filter(is_dial_char).collect();
    format!("{plus}{rest}")
}

fn is_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~')
}

/// Codifica para uma URL (RFC 3986): só os caracteres não reservados
/// passam como estão.
pub fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for byte in text.bytes() {
        match is_unreserved(byte) {
            true => out.push(char::from(byte)),
            false => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_text_removes_accents_and_case() {
        assert_eq!(normalize_text("Ágata"), "agata");
        assert_eq!(normalize_text("ÉRICA São João"), "erica sao joao");
        assert_eq!(normalize_text("Conceição Müller"), "conceicao muller");
        assert_eq!(normalize_text("Ñandú"), "nandu");
    }

    #[test]
    fn normalize_text_drops_combining_marks() {
        // "A" + acento agudo combinante, como vem de texto decomposto (NFD).
        assert_eq!(normalize_text("A\u{301}gata"), "agata");
    }

    #[test]
    fn normalize_text_keeps_other_characters() {
        assert_eq!(normalize_text("Loja 24h!"), "loja 24h!");
        assert_eq!(normalize_text(""), "");
    }

    #[test]
    fn letter_of_groups_accented_names_with_their_base_letter() {
        assert_eq!(letter_of("Ágata"), "a");
        assert_eq!(letter_of("álvaro"), "a");
        assert_eq!(letter_of("Érica"), "e");
        assert_eq!(letter_of("Øystein"), "o");
        assert_eq!(letter_of("Çaçula"), "c");
    }

    #[test]
    fn letter_of_sends_the_rest_to_hash() {
        assert_eq!(letter_of("123 Pizzaria"), "#");
        assert_eq!(letter_of("+55 67 9999-0000"), "#");
        assert_eq!(letter_of(""), "#");
        assert_eq!(letter_of("   "), "#");
        assert_eq!(letter_of("Ωmega"), "#");
    }

    #[test]
    fn letter_of_ignores_leading_spaces() {
        assert_eq!(letter_of("  bruno"), "b");
    }

    #[test]
    fn only_digits_keeps_digits() {
        assert_eq!(only_digits("(67) 99988-1234"), "67999881234");
        assert_eq!(only_digits("sem número"), "");
    }

    #[test]
    fn dialable_number_keeps_plus_digits_star_and_hash() {
        assert_eq!(dialable_number("(67) 99988-1234"), "67999881234");
        assert_eq!(dialable_number(" +55 67 9999-0000 "), "+556799990000");
        assert_eq!(dialable_number("*#06#"), "*#06#");
        assert_eq!(dialable_number("12+34"), "1234");
        assert_eq!(dialable_number(""), "");
    }

    #[test]
    fn percent_encode_keeps_unreserved_and_encodes_the_rest() {
        assert_eq!(percent_encode("Ana-Ribeiro_1.~"), "Ana-Ribeiro_1.~");
        assert_eq!(percent_encode("Ana Ribeiro\n"), "Ana%20Ribeiro%0A");
        assert_eq!(percent_encode("é&="), "%C3%A9%26%3D");
    }
}
