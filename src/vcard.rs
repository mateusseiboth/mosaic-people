//! vCard 3.0 (RFC 2426): importar e exportar FN, N, ORG, TEL, EMAIL, BDAY
//! e NOTE. Lê também o essencial do 2.1 (`TEL;CELL:`). Foto não entra.

use crate::contact::{Contact, Email, Phone};
use crate::date::parse_date;
use crate::naming::{NameOrder, display_name};
use crate::text::{normalize_text, only_digits};

/// Tamanho máximo de uma linha física, em bytes (RFC 2425).
const MAX_LINE: usize = 75;

/// Tipo do vCard (minúsculo) → tipo do contato, em ordem de preferência.
const PHONE_TYPES: [(&str, &str); 3] = [("cell", "celular"), ("home", "residencial"), ("work", "comercial")];
const EMAIL_TYPES: [(&str, &str); 2] = [("home", "pessoal"), ("work", "comercial")];

/// Tipo do contato → parâmetro TYPE exportado.
const PHONE_EXPORT: [(&str, &str); 4] = [("celular", "CELL"), ("residencial", "HOME"), ("comercial", "WORK"), ("outro", "VOICE")];
const EMAIL_EXPORT: [(&str, &str); 3] = [("pessoal", "INTERNET,HOME"), ("comercial", "INTERNET,WORK"), ("outro", "INTERNET")];

// ---------------------------------------------------------------------------
// Leitura

/// Uma linha lógica: `grupo.NOME;TYPE=a,b:valor`.
struct Property {
    /// Maiúsculo, sem o grupo.
    name: String,
    /// Valores de TYPE em minúsculas (no 2.1, os parâmetros soltos).
    types: Vec<String>,
    /// Ainda com os escapes.
    value: String,
}

/// Junta as linhas de continuação (começam com espaço ou tab) à anterior.
fn unfold(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let continuation = line.strip_prefix([' ', '\t']);
        if let (Some(rest), Some(previous)) = (continuation, lines.last_mut()) {
            previous.push_str(rest);
            continue;
        }
        lines.push(line.to_string());
    }
    lines
}

/// `TYPE=cell,voice` → ["cell", "voice"]; `CELL` (2.1) → ["cell"]; outros parâmetros → [].
fn param_types(param: &str) -> Vec<String> {
    let (key, value) = param.split_once('=').unwrap_or(("TYPE", param));
    if !key.trim().eq_ignore_ascii_case("TYPE") {
        return Vec::new();
    }
    value
        .trim()
        .trim_matches('"')
        .split(',')
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| !t.is_empty())
        .collect()
}

fn parse_line(line: &str) -> Option<Property> {
    let (head, value) = line.split_once(':')?;
    let mut params = head.split(';');
    let full_name = params.next()?;
    let name = full_name.rsplit('.').next().unwrap_or(full_name).trim().to_ascii_uppercase();
    let types = params.flat_map(param_types).collect();
    Some(Property { name, types, value: value.to_string() })
}

/// Tira os escapes: `\n` vira quebra de linha, `\,` `\;` `\\` viram o caractere.
fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n' | 'N') => out.push('\n'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

/// Separa nos `;` que não estão escapados e tira os escapes de cada parte.
fn split_components(value: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut escaped = false;
    for c in value.chars() {
        if c == ';' && !escaped {
            parts.push(String::new());
            continue;
        }
        escaped = c == '\\' && !escaped;
        if let Some(part) = parts.last_mut() {
            part.push(c);
        }
    }
    parts.iter().map(|p| unescape(p)).collect()
}

fn first_component(value: &str) -> String {
    split_components(value).into_iter().next().unwrap_or_default().trim().to_string()
}

fn find_type(types: &[String], table: &[(&str, &'static str)]) -> &'static str {
    table
        .iter()
        .find(|(vcard_type, _)| types.iter().any(|t| t == vcard_type))
        .map_or("outro", |(_, kind)| *kind)
}

/// Um cartão sendo lido.
#[derive(Default)]
struct Card {
    contact: Contact,
    full_name: String,
}

impl Card {
    fn apply(&mut self, property: &Property) {
        let value = property.value.as_str();
        match property.name.as_str() {
            "FN" => self.full_name = unescape(value).trim().to_string(),
            "N" => self.apply_name(value),
            "ORG" => self.contact.company = first_component(value),
            "TEL" => self.push_phone(property),
            "EMAIL" => self.push_email(property),
            "BDAY" => self.contact.birthday = parse_date(value).unwrap_or_default(),
            "NOTE" => self.contact.notes = unescape(value).trim().to_string(),
            _ => {}
        }
    }

    /// N: sobrenome;nome;nomes do meio;prefixo;sufixo
    fn apply_name(&mut self, value: &str) {
        let parts = split_components(value);
        let part = |i: usize| parts.get(i).map_or("", |p| p.trim());
        self.contact.last_name = part(0).to_string();
        self.contact.first_name = [part(1), part(2)].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    }

    fn push_phone(&mut self, property: &Property) {
        let number = unescape(&property.value).trim().to_string();
        if number.is_empty() {
            return;
        }
        let kind = find_type(&property.types, &PHONE_TYPES).to_string();
        self.contact.phones.push(Phone { kind, number });
    }

    fn push_email(&mut self, property: &Property) {
        let address = unescape(&property.value).trim().to_string();
        if address.is_empty() {
            return;
        }
        let kind = find_type(&property.types, &EMAIL_TYPES).to_string();
        self.contact.emails.push(Email { kind, address });
    }

    /// Sem N: o FN inteiro vira o nome.
    fn finish(mut self) -> Contact {
        let has_name = !self.contact.first_name.is_empty() || !self.contact.last_name.is_empty();
        if !has_name {
            self.contact.first_name = self.full_name;
        }
        self.contact
    }
}

fn is_vcard(property: &Property) -> bool {
    property.value.trim().eq_ignore_ascii_case("VCARD")
}

/// Avança a leitura de uma linha: abre, preenche ou fecha o cartão atual.
fn step(current: Option<Card>, property: Property, cards: &mut Vec<Contact>) -> Option<Card> {
    match (property.name.as_str(), current) {
        ("BEGIN", _) if is_vcard(&property) => Some(Card::default()),
        ("END", Some(card)) if is_vcard(&property) => {
            cards.push(card.finish());
            None
        }
        (_, Some(mut card)) => {
            card.apply(&property);
            Some(card)
        }
        (_, None) => None,
    }
}

/// Contatos de um arquivo .vcf, sem id (quem importa dá um).
pub fn parse_vcards(text: &str) -> Vec<Contact> {
    let mut cards = Vec::new();
    let mut current = None;
    for property in unfold(text).iter().filter_map(|line| parse_line(line)) {
        current = step(current, property, &mut cards);
    }
    cards
}

// ---------------------------------------------------------------------------
// Escrita

fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            ',' => out.push_str("\\,"),
            ';' => out.push_str("\\;"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            other => out.push(other),
        }
    }
    out
}

/// Quebra em linhas de até 75 bytes; a continuação começa com espaço.
fn fold_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len() + line.len() / MAX_LINE * 3);
    let mut width = 0;
    for c in line.chars() {
        let len = c.len_utf8();
        if width + len > MAX_LINE {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += len;
    }
    out
}

fn export_type(table: &[(&str, &'static str)], kind: &str) -> &'static str {
    table.iter().find(|(k, _)| *k == kind).map_or(table[table.len() - 1].1, |(_, t)| *t)
}

/// Um cartão vCard 3.0, linhas terminadas em CRLF e dobradas em 75 bytes.
pub fn build_vcard(contact: &Contact) -> String {
    let mut lines = vec![
        "BEGIN:VCARD".to_string(),
        "VERSION:3.0".to_string(),
        format!("N:{};{};;;", escape(&contact.last_name), escape(&contact.first_name)),
        format!("FN:{}", escape(&display_name(contact, NameOrder::FirstLast))),
    ];
    let optional = |name: &str, value: &str| (!value.is_empty()).then(|| format!("{name}:{}", escape(value)));
    lines.extend(optional("ORG", &contact.company));
    lines.extend(contact.phones.iter().map(|p| format!("TEL;TYPE={}:{}", export_type(&PHONE_EXPORT, &p.kind), p.number)));
    lines.extend(contact.emails.iter().map(|e| format!("EMAIL;TYPE={}:{}", export_type(&EMAIL_EXPORT, &e.kind), e.address)));
    // A data já está em AAAA-MM-DD: não passa pelo escape.
    lines.extend((!contact.birthday.is_empty()).then(|| format!("BDAY:{}", contact.birthday)));
    lines.extend(optional("NOTE", &contact.notes));
    lines.push("END:VCARD".to_string());
    lines.iter().map(|line| fold_line(line) + "\r\n").collect()
}

pub fn build_vcards(contacts: &[Contact]) -> String {
    contacts.iter().map(build_vcard).collect()
}

// ---------------------------------------------------------------------------
// Importação

fn phone_digits(contact: &Contact) -> Vec<String> {
    contact.phones.iter().map(|p| only_digits(&p.number)).filter(|d| !d.is_empty()).collect()
}

/// Mesmo nome e (algum telefone igual ou nenhum dos dois tem telefone).
pub fn is_duplicate(a: &Contact, b: &Contact) -> bool {
    let same_name = normalize_text(&display_name(a, NameOrder::FirstLast)) == normalize_text(&display_name(b, NameOrder::FirstLast));
    let (numbers_a, numbers_b) = (phone_digits(a), phone_digits(b));
    let both_without = numbers_a.is_empty() && numbers_b.is_empty();
    same_name && (both_without || numbers_a.iter().any(|n| numbers_b.contains(n)))
}

/// Acrescenta os importados que ainda não existem, com id novo. Devolve
/// quantos entraram.
pub fn merge_imported(contacts: &mut Vec<Contact>, incoming: Vec<Contact>, mut new_id: impl FnMut() -> String) -> usize {
    let before = contacts.len();
    for contact in incoming {
        if contacts.iter().any(|existing| is_duplicate(existing, &contact)) {
            continue;
        }
        contacts.push(Contact { id: new_id(), ..contact });
    }
    contacts.len() - before
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contact::{Email, Phone};

    fn phone(kind: &str, number: &str) -> Phone {
        Phone { kind: kind.into(), number: number.into() }
    }

    fn email(kind: &str, address: &str) -> Email {
        Email { kind: kind.into(), address: address.into() }
    }

    const AGATA: &str = "BEGIN:VCARD\r\n\
VERSION:3.0\r\n\
N:Moreira;Ágata;;;\r\n\
FN:Ágata Moreira\r\n\
ORG:Ateliê Moreira;Design\r\n\
TEL;TYPE=CELL:+55 67 99988-1234\r\n\
TEL;TYPE=HOME,VOICE:(67) 3321-0000\r\n\
TEL;TYPE=WORK:(67) 3000-1111\r\n\
TEL:123\r\n\
EMAIL;TYPE=INTERNET,HOME:agata@exemplo.com.br\r\n\
EMAIL;TYPE=INTERNET,WORK:agata@atelie.com.br\r\n\
BDAY:1990-03-15\r\n\
NOTE:Prefere mensagens\\, não ligações.\\nDepois das 18h.\r\n\
END:VCARD\r\n";

    #[test]
    fn parse_reads_a_full_card() {
        let expected = Contact {
            first_name: "Ágata".into(),
            last_name: "Moreira".into(),
            company: "Ateliê Moreira".into(),
            phones: vec![
                phone("celular", "+55 67 99988-1234"),
                phone("residencial", "(67) 3321-0000"),
                phone("comercial", "(67) 3000-1111"),
                phone("outro", "123"),
            ],
            emails: vec![email("pessoal", "agata@exemplo.com.br"), email("comercial", "agata@atelie.com.br")],
            birthday: "1990-03-15".into(),
            notes: "Prefere mensagens, não ligações.\nDepois das 18h.".into(),
            ..Contact::default()
        };
        assert_eq!(parse_vcards(AGATA), vec![expected]);
    }

    #[test]
    fn parse_reads_version_2_1_and_lowercase_and_groups() {
        let text = "BEGIN:VCARD\nVERSION:2.1\nN:Tavares;Bruno\nTEL;CELL:999\ntel;type=work:888\n\
item1.EMAIL;type=INTERNET:bruno@exemplo.com\nBDAY:19850704\nEND:VCARD\n";
        let c = &parse_vcards(text)[0];
        assert_eq!((c.first_name.as_str(), c.last_name.as_str()), ("Bruno", "Tavares"));
        assert_eq!(c.phones, vec![phone("celular", "999"), phone("comercial", "888")]);
        assert_eq!(c.emails, vec![email("outro", "bruno@exemplo.com")]);
        assert_eq!(c.birthday, "1985-07-04");
    }

    #[test]
    fn parse_unfolds_continuation_lines() {
        let text = "BEGIN:VCARD\r\nFN:Ana\r\nNOTE:linha que conti\r\n nua aqui\r\n\tsem quebra\r\nEND:VCARD\r\n";
        assert_eq!(parse_vcards(text)[0].notes, "linha que continua aquisem quebra");
    }

    #[test]
    fn parse_uses_fn_when_there_is_no_n() {
        let c = &parse_vcards("BEGIN:VCARD\nFN:Pizzaria Bella\nEND:VCARD")[0];
        assert_eq!(c.first_name, "Pizzaria Bella");
        assert_eq!(c.last_name, "");
    }

    #[test]
    fn parse_joins_given_and_additional_names() {
        let c = &parse_vcards("BEGIN:VCARD\nN:Ribeiro;Ana;Paula;;\nEND:VCARD")[0];
        assert_eq!(c.first_name, "Ana Paula");
        assert_eq!(c.last_name, "Ribeiro");
    }

    #[test]
    fn parse_keeps_escaped_semicolons_inside_a_component() {
        let c = &parse_vcards("BEGIN:VCARD\nN:Silva\\;Souza;João;;;\nEND:VCARD")[0];
        assert_eq!(c.last_name, "Silva;Souza");
        assert_eq!(c.first_name, "João");
    }

    #[test]
    fn parse_reads_several_cards_and_ignores_text_outside_them() {
        let text = "lixo\nBEGIN:VCARD\nFN:Ana\nEND:VCARD\nFN:Fora\nBEGIN:VCARD\nFN:Bruno\nEND:VCARD\n";
        let names: Vec<String> = parse_vcards(text).into_iter().map(|c| c.first_name).collect();
        assert_eq!(names, ["Ana", "Bruno"]);
    }

    #[test]
    fn parse_drops_an_invalid_birthday_and_empty_numbers() {
        let c = &parse_vcards("BEGIN:VCARD\nFN:Ana\nBDAY:--0315\nTEL;TYPE=CELL: \nEND:VCARD")[0];
        assert_eq!(c.birthday, "");
        assert!(c.phones.is_empty());
    }

    #[test]
    fn parse_ignores_an_unfinished_card() {
        assert!(parse_vcards("BEGIN:VCARD\nFN:Ana\n").is_empty());
    }

    fn ana() -> Contact {
        Contact {
            first_name: "Ana".into(),
            last_name: "Ribeiro".into(),
            phones: vec![phone("celular", "+55 67 99988-1234")],
            emails: vec![email("pessoal", "ana@exemplo.com.br")],
            birthday: "1990-03-15".into(),
            notes: "Vizinha; mora no 12, bloco B".into(),
            ..Contact::default()
        }
    }

    #[test]
    fn build_writes_a_vcard_3_card() {
        let expected = "BEGIN:VCARD\r\n\
VERSION:3.0\r\n\
N:Ribeiro;Ana;;;\r\n\
FN:Ana Ribeiro\r\n\
TEL;TYPE=CELL:+55 67 99988-1234\r\n\
EMAIL;TYPE=INTERNET,HOME:ana@exemplo.com.br\r\n\
BDAY:1990-03-15\r\n\
NOTE:Vizinha\\; mora no 12\\, bloco B\r\n\
END:VCARD\r\n";
        assert_eq!(build_vcard(&ana()), expected);
    }

    #[test]
    fn build_maps_every_kind() {
        let c = Contact {
            company: "Ateliê".into(),
            phones: vec![phone("residencial", "1"), phone("comercial", "2"), phone("outro", "3")],
            emails: vec![email("comercial", "a@b.c"), email("outro", "d@e.f")],
            ..ana()
        };
        let card = build_vcard(&c);
        for line in [
            "ORG:Ateliê\r\n",
            "TEL;TYPE=HOME:1\r\n",
            "TEL;TYPE=WORK:2\r\n",
            "TEL;TYPE=VOICE:3\r\n",
            "EMAIL;TYPE=INTERNET,WORK:a@b.c\r\n",
            "EMAIL;TYPE=INTERNET:d@e.f\r\n",
        ] {
            assert!(card.contains(line), "faltou {line:?} em {card:?}");
        }
    }

    #[test]
    fn build_then_parse_round_trips() {
        let c = Contact {
            company: "Ateliê; Design".into(),
            phones: vec![phone("celular", "1"), phone("residencial", "2"), phone("comercial", "3"), phone("outro", "4")],
            emails: vec![email("pessoal", "a@b.c"), email("comercial", "d@e.f"), email("outro", "g@h.i")],
            notes: "duas\nlinhas, com \\ barra".into(),
            ..ana()
        };
        assert_eq!(parse_vcards(&build_vcard(&c)), vec![c]);
    }

    #[test]
    fn build_folds_long_lines_at_75_bytes() {
        let c = Contact { notes: "ação ".repeat(40).trim_end().to_string(), ..ana() };
        let card = build_vcard(&c);
        assert!(card.split("\r\n").all(|line| line.len() <= 75), "{card:?}");
        assert_eq!(parse_vcards(&card)[0].notes, c.notes);
    }

    #[test]
    fn build_vcards_concatenates_cards() {
        let text = build_vcards(&[ana(), Contact { first_name: "Bruno".into(), ..Contact::default() }]);
        assert_eq!(text.matches("BEGIN:VCARD").count(), 2);
        assert_eq!(parse_vcards(&text).len(), 2);
    }

    #[test]
    fn is_duplicate_compares_name_and_numbers() {
        let a = ana();
        let same = Contact { first_name: "ana".into(), phones: vec![phone("outro", "+55 (67) 99988-1234")], ..Contact::default() };
        let same_with_last = Contact { last_name: "Ribeiro".into(), ..same.clone() };
        assert!(is_duplicate(&a, &same_with_last));
        assert!(!is_duplicate(&a, &same));

        let other_number = Contact { phones: vec![phone("celular", "1")], ..a.clone() };
        assert!(!is_duplicate(&a, &other_number));

        let no_phones = Contact { phones: vec![], ..a.clone() };
        assert!(is_duplicate(&no_phones, &no_phones.clone()));
    }

    #[test]
    fn merge_imported_skips_duplicates_and_gives_ids() {
        let mut contacts = vec![Contact { id: "c1".into(), ..ana() }];
        let bruno = Contact { first_name: "Bruno".into(), ..Contact::default() };
        let incoming = vec![ana(), bruno.clone(), bruno.clone()];
        let mut n = 0;
        let added = merge_imported(&mut contacts, incoming, || {
            n += 1;
            format!("novo{n}")
        });
        assert_eq!(added, 1);
        assert_eq!(contacts.len(), 2);
        assert_eq!(contacts[1], Contact { id: "novo1".into(), ..bruno });
    }
}
