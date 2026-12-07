//! Datas de aniversário: o que se digita na tela (dd/mm/aaaa) e o que vem
//! de um vCard (AAAA-MM-DD, AAAAMMDD, com ou sem hora) viram "AAAA-MM-DD".

const SEPARATORS: [char; 3] = ['/', '-', '.'];

fn is_leap(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 => 28 + u32::from(is_leap(year)),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// "AAAA-MM-DD" se a data existe no calendário.
fn build_iso_date(year: u32, month: u32, day: u32) -> Option<String> {
    let valid = (1000..=9999).contains(&year) && (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day);
    valid.then(|| format!("{year:04}-{month:02}-{day:02}"))
}

/// "19900315": ano, mês e dia colados (forma básica do vCard).
fn split_basic(text: &str) -> Option<(u32, u32, u32)> {
    let is_basic = text.len() == 8 && text.bytes().all(|b| b.is_ascii_digit());
    if !is_basic {
        return None;
    }
    Some((text[0..4].parse().ok()?, text[4..6].parse().ok()?, text[6..8].parse().ok()?))
}

/// "15/03/1990" ou "1990-03-15": três números; ano primeiro se tiver 4 dígitos.
fn split_separated(text: &str) -> Option<(u32, u32, u32)> {
    let parts: Vec<&str> = text.split(SEPARATORS).map(str::trim).collect();
    let &[first, second, third] = parts.as_slice() else {
        return None;
    };
    let numbers = (first.parse::<u32>().ok()?, second.parse::<u32>().ok()?, third.parse::<u32>().ok()?);
    let year_first = first.len() == 4;
    let (a, month, c) = numbers;
    match year_first {
        true => Some((a, month, c)),
        false => Some((c, month, a)),
    }
}

/// "AAAA-MM-DD" de uma data válida, ou `None`.
pub fn parse_date(text: &str) -> Option<String> {
    let date = text.trim().split('T').next().unwrap_or_default();
    let (year, month, day) = split_basic(date).or_else(|| split_separated(date))?;
    build_iso_date(year, month, day)
}

/// "AAAA-MM-DD" para "dd/mm/aaaa", como a tela de edição mostra.
pub fn format_date_input(iso: &str) -> String {
    let Some(valid) = parse_date(iso) else {
        return String::new();
    };
    let mut parts = valid.split('-');
    let (year, month, day) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
    format!("{day}/{month}/{year}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_date_reads_the_brazilian_form() {
        assert_eq!(parse_date("15/03/1990").as_deref(), Some("1990-03-15"));
        assert_eq!(parse_date("5/3/1990").as_deref(), Some("1990-03-05"));
        assert_eq!(parse_date(" 01.12.2001 ").as_deref(), Some("2001-12-01"));
    }

    #[test]
    fn parse_date_reads_iso_and_vcard_forms() {
        assert_eq!(parse_date("1990-03-15").as_deref(), Some("1990-03-15"));
        assert_eq!(parse_date("19900315").as_deref(), Some("1990-03-15"));
        assert_eq!(parse_date("1990-03-15T00:00:00Z").as_deref(), Some("1990-03-15"));
    }

    #[test]
    fn parse_date_checks_the_calendar() {
        assert_eq!(parse_date("31/02/1990"), None);
        assert_eq!(parse_date("31/04/1990"), None);
        assert_eq!(parse_date("00/01/1990"), None);
        assert_eq!(parse_date("10/13/1990"), None);
        assert_eq!(parse_date("29/02/2024").as_deref(), Some("2024-02-29"));
        assert_eq!(parse_date("29/02/2023"), None);
        assert_eq!(parse_date("29/02/1900"), None);
        assert_eq!(parse_date("29/02/2000").as_deref(), Some("2000-02-29"));
    }

    #[test]
    fn parse_date_rejects_partial_or_odd_text() {
        assert_eq!(parse_date(""), None);
        assert_eq!(parse_date("15/03"), None);
        assert_eq!(parse_date("--0315"), None);
        assert_eq!(parse_date("15/03/90"), None);
        assert_eq!(parse_date("ontem"), None);
        assert_eq!(parse_date("15/03/1990/1"), None);
    }

    #[test]
    fn format_date_input_turns_iso_into_the_brazilian_form() {
        assert_eq!(format_date_input("1990-03-15"), "15/03/1990");
        assert_eq!(format_date_input(""), "");
        assert_eq!(format_date_input("qualquer"), "");
    }
}
